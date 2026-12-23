//! The MCP server (stdio JSON-RPC 2.0, newline-delimited) that hands the
//! module's tools to an agent. One thread per request: a tool that takes
//! twenty seconds must not block the next one, and a closed stdin must not
//! cancel work already started.

use crate::capture::{self, Capture, Motion, Quality, Resolution, Style};
use crate::{
    animate, concat, generate_audio, generate_image, media_models, mux, poll_video, submit_video,
    Error,
};

/// The capture spec, from a preset plus any field the caller overrides. A bad
/// value fails here, before a frame is bought.
fn capture_from(args: &Value) -> Result<Capture, Error> {
    let mut c = match args["preset"].as_str() {
        Some(name) => *capture::presets().named.get(name).ok_or_else(|| {
            Error::Shape(format!("no preset {name}; call capture_spec for the list"))
        })?,
        None => Capture::default(),
    };
    if let Some(v) = args["resolution"].as_str() {
        c.resolution = v.parse::<Resolution>()?;
    }
    if let Some(v) = args["fps"].as_str() {
        c.fps = v.parse()?;
    }
    if let Some(v) = args["duration"].as_u64() {
        c.duration_seconds = (v as u32).clamp(1, 120);
    }
    if let Some(v) = args["motion"].as_str() {
        c.motion = v.parse::<Motion>()?;
    }
    if let Some(v) = args["quality"].as_str() {
        c.quality = v.parse::<Quality>()?;
    }
    if let Some(v) = args["style"].as_str() {
        c.style = v.parse::<Style>()?;
    }
    Ok(c)
}
use serde_json::{json, Value};
use std::io::{BufRead, Write};
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

const PROTOCOL: &str = "2025-06-18";

fn tools() -> Value {
    json!([
        {
            "name": "generate_image",
            "description": "Generate or edit an image. Returns file paths on disk, never base64. Synchronous (~20 s).",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "prompt": { "type": "string" },
                    "model": { "type": "string", "default": "google/gemini-nano-banana-3" },
                    "n": { "type": "integer", "minimum": 1, "maximum": 4, "default": 1 },
                    "size": { "type": "string", "description": "Provider size hint, e.g. 1024x1024" }
                },
                "required": ["prompt"]
            }
        },
        {
            "name": "generate_audio",
            "description": "Generate a music/sound clip. Audio is stream-only upstream, so this reads an SSE stream and keeps the single delta that carries the file. Returns a path.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "prompt": { "type": "string" },
                    "model": { "type": "string", "default": "google/lyria-3-clip-preview" }
                },
                "required": ["prompt"]
            }
        },
        {
            "name": "animate",
            "description": "Build an MP4 from chained keyframes, with camera-like settings. Frame zero from text, each later frame fed the previous one as a reference so the subject holds, then interpolation to the requested frame rate; the file is exactly duration seconds long (measured). Cost is keyframes x image price, so more keyframes means more movement.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "prompt": { "type": "string" },
                    "preset": { "type": "string", "description": "A declared preset; every other field overrides one part of it" },
                    "resolution": { "type": "string", "enum": ["720p", "1080p", "2.7k", "4k", "vertical", "4k-portrait"] },
                    "fps": { "type": "string", "enum": ["24", "25", "30", "48", "60", "120"] },
                    "duration": { "type": "integer", "minimum": 1, "maximum": 120, "description": "Seconds. Authoritative: the tool trims or holds to hit it." },
                    "motion": { "type": "string", "enum": ["smooth", "blend", "hold"] },
                    "quality": { "type": "string", "enum": ["draft", "standard", "high", "master"] },
                    "style": { "type": "string", "enum": ["stylized", "photoreal"], "description": "The style sets the keyframe budget and with it the price: stylized needs ~4x fewer keyframes than photoreal for the same motion." },
                    "frames": { "type": "integer", "minimum": 2, "maximum": 64, "default": 6, "description": "Keyframes to generate; about 0.3 s of motion each" },
                    "model": { "type": "string", "default": "google/gemini-nano-banana-3" },
                    "size": { "type": "string" }
                },
                "required": ["prompt"]
            }
        },
        {
            "name": "capture_spec",
            "description": "Every capture setting a person can choose, and the presets the module declares. No tokens consumed.",
            "inputSchema": { "type": "object", "properties": {} }
        },
        {
            "name": "concat",
            "description": "Join clips in order into one file by stream copy: instant, lossless, no re-encode. Use it to build a long piece from segments that are each cheap to regenerate.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "files": { "type": "array", "items": { "type": "string" } },
                    "out": { "type": "string" }
                },
                "required": ["files"]
            }
        },
        {
            "name": "generate_video",
            "description": "Submit an ASYNC video job; returns a job id immediately. See the module's Gaps: both video models answer HTTP 400 upstream today.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "prompt": { "type": "string" },
                    "model": { "type": "string", "default": "google/gemini-omni-1.2-flash" }
                },
                "required": ["prompt"]
            }
        },
        {
            "name": "poll_video",
            "description": "Check a video job by id; returns its status object as the API gave it.",
            "inputSchema": {
                "type": "object",
                "properties": { "job_id": { "type": "string" } },
                "required": ["job_id"]
            }
        },
        {
            "name": "player_control",
            "description": "Drive the real player (mpv, over its JSON IPC) so a person can ask in words instead of clicking. Actions: play, pause, seek, volume, status, close. One player at a time; open a file with player_open. This is the device half: it opens a window on the workstation and plays.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "action": { "type": "string", "enum": ["play", "pause", "seek", "volume", "status", "close"] },
                    "value": { "type": "number", "description": "seconds for seek, 0-130 for volume" }
                },
                "required": ["action"]
            }
        },
        {
            "name": "player_open",
            "description": "Open a media file in the player and start playing it. Reuses the running player if there is one. Returns what the player reports: file, position, duration, paused, volume.",
            "inputSchema": {
                "type": "object",
                "properties": { "file": { "type": "string" } },
                "required": ["file"]
            }
        },
        {
            "name": "mux",
            "description": "Combine a video with an audio track into one file (-c:v copy, -c:a aac, -shortest). Returns the output path.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "video": { "type": "string" },
                    "audio": { "type": "string" },
                    "out": { "type": "string", "description": "Defaults to the video's name with -muxed" }
                },
                "required": ["video", "audio"]
            }
        },
        {
            "name": "list_media_models",
            "description": "Media-capable models in the OpenRouter catalog with their prompt price. No tokens consumed.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "kind": { "type": "string", "enum": ["image", "video", "audio", "all"], "default": "all" }
                }
            }
        }
    ])
}

fn text_result(id: &Value, body: Value, is_error: bool) -> Value {
    json!({
        "jsonrpc": "2.0",
        "id": id,
        "result": {
            "content": [{ "type": "text", "text": body.to_string() }],
            "isError": is_error
        }
    })
}

fn call(name: &str, args: &Value, out_dir: &PathBuf) -> Result<Value, Error> {
    let s = |k: &str| args[k].as_str().unwrap_or_default().to_string();
    match name {
        "generate_image" => {
            let model = args["model"]
                .as_str()
                .unwrap_or("google/gemini-nano-banana-3");
            let n = args["n"].as_u64().unwrap_or(1).clamp(1, 4) as u32;
            let (files, usage) =
                generate_image(&s("prompt"), model, n, args["size"].as_str(), out_dir)?;
            Ok(json!({ "files": files, "usage": usage }))
        }
        "generate_audio" => {
            let model = args["model"]
                .as_str()
                .unwrap_or("google/lyria-3-clip-preview");
            let file = generate_audio(&s("prompt"), model, out_dir)?;
            Ok(json!({ "file": file }))
        }
        "animate" => {
            let model = args["model"].as_str().unwrap_or(crate::default_image());
            let cap = capture_from(args)?;
            let anim = animate(
                &s("prompt"),
                cap,
                args["frames"].as_u64().unwrap_or(6).clamp(2, 64) as u32,
                model,
                args["size"].as_str(),
                out_dir,
            )?;
            Ok(json!({ "animation": anim }))
        }
        "capture_spec" => Ok(json!({ "spec": capture::describe() })),
        "concat" => {
            let files: Vec<std::path::PathBuf> = args["files"]
                .as_array()
                .map(|a| {
                    a.iter()
                        .filter_map(|v| v.as_str())
                        .map(std::path::PathBuf::from)
                        .collect()
                })
                .unwrap_or_default();
            let out = match args["out"].as_str() {
                Some(o) => std::path::PathBuf::from(o),
                None => out_dir.join(format!("joined-{}.mp4", crate::now_stamp())),
            };
            let bytes = concat(&files, &out)?;
            Ok(json!({ "path": out, "bytes": bytes, "parts": files.len() }))
        }
        "generate_video" => {
            let model = args["model"]
                .as_str()
                .unwrap_or("google/gemini-omni-1.2-flash");
            let job = submit_video(&s("prompt"), model)?;
            Ok(json!({ "job": job }))
        }
        "poll_video" => Ok(json!({ "job": poll_video(&s("job_id"))? })),
        "player_open" => Ok(json!({ "player": crate::player::open(&PathBuf::from(s("file")))? })),
        "player_control" => Ok(json!({
            "player": crate::player::control(&s("action"), args["value"].as_f64())?
        })),
        "mux" => {
            let video = PathBuf::from(s("video"));
            let audio = PathBuf::from(s("audio"));
            let out = match args["out"].as_str() {
                Some(o) => PathBuf::from(o),
                None => video.with_file_name(format!(
                    "{}-muxed.mp4",
                    video
                        .file_stem()
                        .map(|s| s.to_string_lossy().to_string())
                        .unwrap_or_else(|| "out".into())
                )),
            };
            let bytes = mux(&video, &audio, &out)?;
            Ok(json!({ "path": out, "bytes": bytes }))
        }
        "list_media_models" => {
            let kind = args["kind"].as_str().unwrap_or("all");
            let models: Vec<Value> = media_models(kind)?
                .into_iter()
                .map(|(id, outs, price)| json!({ "id": id, "outputs": outs, "prompt_usd_per_m": price }))
                .collect();
            Ok(json!({ "count": models.len(), "models": models }))
        }
        other => Err(Error::Shape(format!("unknown tool: {other}"))),
    }
}

fn handle(msg: &Value, out_dir: &PathBuf) -> Option<Value> {
    let id = &msg["id"];
    let method = msg["method"].as_str().unwrap_or_default();
    match method {
        "initialize" => Some(json!({
            "jsonrpc": "2.0",
            "id": id,
            "result": {
                "protocolVersion": msg["params"]["protocolVersion"].as_str().unwrap_or(PROTOCOL),
                "capabilities": { "tools": { "listChanged": false } },
                "serverInfo": { "name": "media-gen", "version": env!("CARGO_PKG_VERSION") },
                "instructions": "Images and audio return paths on disk. Video is a job: generate_video, then poll_video. mux combines a video with an audio track. Files land in $MEDIA_OUT_DIR (default ./out)."
            }
        })),
        "tools/list" => Some(json!({ "jsonrpc": "2.0", "id": id, "result": { "tools": tools() } })),
        "ping" => Some(json!({ "jsonrpc": "2.0", "id": id, "result": {} })),
        "tools/call" => {
            let name = msg["params"]["name"].as_str().unwrap_or_default().to_string();
            let args = msg["params"]["arguments"].clone();
            Some(match call(&name, &args, out_dir) {
                Ok(v) => text_result(id, v, false),
                Err(e) => text_result(id, json!({ "error": e.to_string() }), true),
            })
        }
        m if m.starts_with("notifications/") => None,
        other if id.is_null() => {
            let _ = other;
            None
        }
        other => Some(json!({
            "jsonrpc": "2.0",
            "id": id,
            "error": { "code": -32601, "message": format!("unknown method: {other}") }
        })),
    }
}

/// Run the server on stdin/stdout until stdin closes and every request is done.
pub fn serve(out_dir: PathBuf) {
    let out_dir = Arc::new(out_dir);
    let in_flight = Arc::new(AtomicUsize::new(0));
    let closed = Arc::new(AtomicUsize::new(0));
    let stdout = Arc::new(std::sync::Mutex::new(std::io::stdout()));

    let stdin = std::io::stdin();
    for line in stdin.lock().lines() {
        let Ok(line) = line else { break };
        let line = line.trim().to_string();
        if line.is_empty() {
            continue;
        }
        let Ok(msg) = serde_json::from_str::<Value>(&line) else {
            eprintln!("[media-gen] skipping a line that is not JSON");
            continue;
        };
        let out_dir = out_dir.clone();
        let in_flight = in_flight.clone();
        let closed = closed.clone();
        let stdout = stdout.clone();
        in_flight.fetch_add(1, Ordering::SeqCst);
        std::thread::spawn(move || {
            if let Some(reply) = handle(&msg, &out_dir) {
                if let Ok(mut w) = stdout.lock() {
                    let _ = writeln!(w, "{reply}");
                    let _ = w.flush();
                }
            }
            in_flight.fetch_sub(1, Ordering::SeqCst);
            // Exit only when stdin is closed and nothing is left running.
            if closed.load(Ordering::SeqCst) == 1 && in_flight.load(Ordering::SeqCst) == 0 {
                std::process::exit(0);
            }
        });
    }
    closed.store(1, Ordering::SeqCst);
    if in_flight.load(Ordering::SeqCst) == 0 {
        std::process::exit(0);
    }
    // Let the workers finish, then exit.
    loop {
        if in_flight.load(Ordering::SeqCst) == 0 {
            std::process::exit(0);
        }
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
}
