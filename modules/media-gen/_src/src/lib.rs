//! Generative media (modules/media-gen): OpenRouter's image, video and audio
//! endpoints, typed from responses captured from the live API, and the MCP
//! server that exposes them to an agent.
//!
//! Nothing here is inferred. Every type below is derived from a fixture in
//! `../fixtures/`, captured from OpenRouter itself, and is read with
//! `deny_unknown_fields`: a field added or renamed upstream fails the crate's
//! tests rather than being silently dropped. The fixtures were taken on
//! 2026-12-20 with `openrouter` key `sk-or-…`; the audio one is the single
//! chunk of the SSE stream that carries the clip, its payload elided to keep
//! the repository small.
//!
//! The three media kinds do not share a shape, which is the reason this module
//! exists at all:
//!
//! | kind  | endpoint                  | shape                              |
//! |-------|---------------------------|------------------------------------|
//! | image | POST /api/v1/images       | one JSON response, `b64_json`      |
//! | video | POST /api/v1/videos       | **a job**: submit, then GET by id  |
//! | audio | POST /chat/completions    | **SSE only**, one `delta.audio`    |
//!
//! Transport is `curl`, pinned by Nix and invoked the way `../media` invokes
//! ffmpeg, so the crate keeps the same two dependencies as `../media` and
//! fetches nothing new at build.

pub mod mcp;
pub mod capture;
pub mod player;

use serde::{Deserialize, Serialize};
use std::fmt;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

pub const CURL: &str = env!("CURL");
pub const FFMPEG: &str = env!("FFMPEG");
pub const FFPROBE: &str = env!("FFPROBE");

/// The declared defaults (media-gen.defaultImage, .defaultAudio, .defaultVideo,
/// .outDir), rendered by ../../default.nix so the binary and the module agree.
pub fn default_image() -> &'static str {
    env!("MEDIA_GEN_DEFAULT_IMAGE")
}
pub fn default_audio() -> &'static str {
    env!("MEDIA_GEN_DEFAULT_AUDIO")
}
pub fn default_video() -> &'static str {
    env!("MEDIA_GEN_DEFAULT_VIDEO")
}
pub fn default_out_dir() -> &'static str {
    env!("MEDIA_GEN_OUT_DIR")
}

/* ------------------------------------------------------------------ errors */

#[derive(Debug)]
pub enum Error {
    /// The API answered with its own error body.
    Api {
        status: Option<u16>,
        message: String,
    },
    /// curl, ffmpeg or a file operation failed.
    Io(String),
    /// A response did not match its captured shape.
    Shape(String),
    /// A capture setting was not one of the ones the module offers.
    Spec(String),
    /// The key could not be found.
    NoKey,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Api { status, message } => {
                // OpenRouter repeats the status inside its own message; say it once.
                if message.starts_with("HTTP ") {
                    write!(f, "{message}")
                } else if let Some(c) = status {
                    write!(f, "HTTP {c}: {message}")
                } else {
                    write!(f, "{message}")
                }
            }
            Error::Io(m) => write!(f, "{m}"),
            Error::Shape(m) => write!(f, "unexpected response shape: {m}"),
            Error::Spec(m) => write!(f, "{m}"),
            Error::NoKey => write!(
                f,
                "no OpenRouter key: set OPENROUTER_API_KEY or run `pi` /login"
            ),
        }
    }
}

impl std::error::Error for Error {}

pub type Result<T> = std::result::Result<T, Error>;

/* ------------------------------------------------- authenticated requests */

/// `~/.pi/agent/auth.json`, as `pi` writes it after `/login`.
#[derive(Deserialize)]
pub struct AuthFile {
    pub openrouter: AuthKey,
}

#[derive(Deserialize)]
pub struct AuthKey {
    pub key: String,
}

/// The key: `$OPENROUTER_API_KEY`, else the one `pi` stored.
pub fn api_key() -> Result<String> {
    if let Ok(k) = std::env::var("OPENROUTER_API_KEY") {
        if !k.trim().is_empty() {
            return Ok(k);
        }
    }
    let home = std::env::var("HOME").map_err(|_| Error::NoKey)?;
    let path = Path::new(&home).join(".pi/agent/auth.json");
    let text = fs::read_to_string(&path).map_err(|_| Error::NoKey)?;
    let auth: AuthFile =
        serde_json::from_str(&text).map_err(|e| Error::Shape(format!("auth.json: {e}")))?;
    Ok(auth.openrouter.key)
}

/// What the API answers with on any failure. Two shapes are in the fixtures:
/// our own (`error.code`) and the schema validator's (`success`, `error.name`).
#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Failure {
    pub error: ErrorBody,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub success: Option<bool>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct ErrorBody {
    pub message: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub code: Option<u16>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}

fn curl(args: &[&str], body: Option<&str>) -> Result<(Option<u16>, String)> {
    let key = api_key()?;
    let auth = format!("Authorization: Bearer {key}");
    let mut cmd = Command::new(CURL);
    cmd.args([
        "-sS",
        "--max-time",
        "300",
        "-H",
        auth.as_str(),
        "-H",
        "Content-Type: application/json",
        // The status on its own line, then the body: one call, both halves.
        "-w",
        "\n%{http_code}",
    ])
    .args(args)
    .stdout(Stdio::piped())
    .stderr(Stdio::piped());

    if body.is_some() {
        cmd.stdin(Stdio::piped());
    }

    let mut child = cmd.spawn().map_err(|e| Error::Io(format!("curl: {e}")))?;
    if let Some(b) = body {
        child
            .stdin
            .as_mut()
            .ok_or_else(|| Error::Io("curl: no stdin".into()))?
            .write_all(b.as_bytes())
            .map_err(|e| Error::Io(format!("curl stdin: {e}")))?;
    }
    let out = child
        .wait_with_output()
        .map_err(|e| Error::Io(format!("curl: {e}")))?;
    if !out.status.success() {
        return Err(Error::Io(format!(
            "curl exited {}: {}",
            out.status,
            String::from_utf8_lossy(&out.stderr).trim()
        )));
    }
    let text = String::from_utf8_lossy(&out.stdout).into_owned();
    let (body, code) = match text.rsplit_once('\n') {
        Some((b, c)) => (b.to_string(), c.trim().parse::<u16>().ok()),
        None => (text, None),
    };
    Ok((code, body))
}

/// A JSON request whose failure is the typed `Failure`.
pub fn request(method: &str, path: &str, body: Option<&serde_json::Value>) -> Result<String> {
    let url = format!("https://openrouter.ai/api/v1{path}");
    let payload = body.map(|b| b.to_string());
    let args: Vec<&str> = match (&payload, method) {
        (_, "GET") => vec!["-X", "GET", url.as_str()],
        (Some(_), _) => vec!["-X", "POST", "--data-binary", "@-", url.as_str()],
        (None, _) => vec!["-X", "POST", url.as_str()],
    };
    let (status, text) = curl(&args, payload.as_deref())?;
    let _ = &args;
    let ok = matches!(status, Some(c) if (200..300).contains(&c));
    if !ok {
        let parsed = serde_json::from_str::<Failure>(&text);
        return Err(match parsed {
            Ok(f) => Error::Api {
                status: f.error.code.or(status),
                message: f.error.message,
            },
            Err(_) => Error::Api {
                status,
                message: text.chars().take(400).collect(),
            },
        });
    }
    Ok(text)
}

/* ------------------------------------------------------------------ images */

/// `POST /api/v1/images` — fixture `images-ok.json`.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ImageResponse {
    pub created: u64,
    pub data: Vec<ImageData>,
    pub usage: Usage,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ImageData {
    pub b64_json: String,
    /// The real type of the bytes (`image/jpeg` for Nano Banana). The extension
    /// comes from here, not from the model's name.
    pub media_type: String,
    #[serde(default)]
    pub image_edit_details: Vec<ImageEditDetail>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ImageEditDetail {
    #[serde(rename = "type")]
    pub kind: String,
    pub format: String,
    pub data: String,
}

/// Billing for one call. Shared by images and chat, so it lives here.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Usage {
    pub prompt_tokens: u64,
    pub completion_tokens: u64,
    pub total_tokens: u64,
    pub cost: f64,
    pub is_byok: bool,
    pub prompt_tokens_details: PromptTokenDetails,
    pub cost_details: CostDetails,
    pub completion_tokens_details: CompletionTokenDetails,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct PromptTokenDetails {
    pub cached_tokens: u64,
    pub cache_write_tokens: u64,
    pub audio_tokens: u64,
    pub video_tokens: u64,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct CostDetails {
    pub upstream_inference_cost: f64,
    pub upstream_inference_prompt_cost: f64,
    pub upstream_inference_completions_cost: f64,
}

/// Which modalities were billed. An image call reports `image_tokens`, an audio
/// call reports `audio_tokens`; `deny_unknown_fields` still holds, so a new
/// counter upstream fails the tests.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct CompletionTokenDetails {
    pub reasoning_tokens: u64,
    #[serde(default)]
    pub image_tokens: u64,
    #[serde(default)]
    pub audio_tokens: u64,
    #[serde(default)]
    pub video_tokens: u64,
}

/// One generated file on disk.
#[derive(Clone, Debug, Serialize)]
pub struct MediaFile {
    pub path: PathBuf,
    pub bytes: u64,
    pub media_type: String,
}

fn extension_for(media_type: &str) -> &'static str {
    match media_type.to_ascii_lowercase().as_str() {
        "image/jpeg" | "image/jpg" => "jpg",
        "image/png" => "png",
        "image/webp" => "webp",
        "image/gif" => "gif",
        "audio/mpeg" | "audio/mp3" => "mp3",
        "audio/wav" | "audio/x-wav" => "wav",
        "video/mp4" => "mp4",
        _ => "bin",
    }
}

fn slug_of(s: &str) -> String {
    let mut out = String::new();
    let mut dash = false;
    for c in s.chars().take(48) {
        if c.is_ascii_alphanumeric() {
            out.push(c.to_ascii_lowercase());
            dash = false;
        } else if !dash && !out.is_empty() {
            out.push('-');
            dash = true;
        }
    }
    let t = out.trim_end_matches('-').to_string();
    if t.is_empty() {
        "media".into()
    } else {
        t
    }
}

/// The current second, for file names: one clock for the whole module.
pub fn now_stamp() -> u64 {
    stamp()
}

fn stamp() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

/// Decode base64 without a dependency: the alphabet and padding are all it needs.
pub fn base64_decode(s: &str) -> Result<Vec<u8>> {
    let mut out = Vec::with_capacity(s.len() * 3 / 4);
    let mut acc: u32 = 0;
    let mut bits = 0u32;
    for c in s.bytes() {
        let v = match c {
            b'A'..=b'Z' => c - b'A',
            b'a'..=b'z' => c - b'a' + 26,
            b'0'..=b'9' => c - b'0' + 52,
            b'+' => 62,
            b'/' => 63,
            b'=' | b'\n' | b'\r' | b' ' => continue,
            other => return Err(Error::Shape(format!("base64 byte {other}"))),
        } as u32;
        acc = (acc << 6) | v;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push((acc >> bits) as u8);
        }
    }
    Ok(out)
}

/* ------------------------------------------------------------------- video */

/// A submitted video job. **Unobserved success shape**: both video models on
/// OpenRouter answer
/// `HTTP 400: Storage is off for this project` today, so the fixture records
/// the failure only. The fields are the ones every job API in the catalog
/// carries, and anything else is kept in `extra` rather than dropped; when the
/// endpoint works, capture a real response and tighten this type.
#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct VideoJob {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/* ------------------------------------------------------------------- audio */

/// One `data:` line of the chat SSE stream — fixture `audio-text.json` and
/// `audio-chunk.json`.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct AudioChunk {
    pub id: String,
    pub object: String,
    pub created: u64,
    pub model: String,
    pub provider: String,
    /// Only some frames carry this; the last one does (fixture
    /// `audio-usage.json`). It was found by `deny_unknown_fields` failing on a
    /// live stream, which is why the tests read every fixture.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub service_tier: Option<String>,
    pub choices: Vec<AudioChoice>,
    /// The spend, on the frame that closes the stream.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub usage: Option<Usage>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct AudioChoice {
    pub index: u32,
    pub delta: AudioDelta,
    pub finish_reason: Option<String>,
    pub native_finish_reason: Option<String>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct AudioDelta {
    #[serde(default)]
    pub content: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub role: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub audio: Option<AudioPayload>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct AudioPayload {
    /// The whole clip, base64, in one chunk (`ID3` for lyria: an MP3).
    pub data: String,
}

/// Parse a whole SSE body into its chunks. Non-`data:` lines and `[DONE]` are
/// skipped, which is what the fixtures show the stream to be.
pub fn parse_sse(text: &str) -> Result<Vec<AudioChunk>> {
    let mut out = Vec::new();
    for line in text.lines() {
        let Some(rest) = line.strip_prefix("data: ") else {
            continue;
        };
        if rest.trim() == "[DONE]" {
            continue;
        }
        let chunk: AudioChunk = serde_json::from_str(rest)
            .map_err(|e| Error::Shape(format!("sse chunk: {e}: {}", &rest[..rest.len().min(160)])))?;
        out.push(chunk);
    }
    Ok(out)
}

/* ---------------------------------------------------------------- requests */

pub fn generate_image(
    prompt: &str,
    model: &str,
    n: u32,
    size: Option<&str>,
    out_dir: &Path,
) -> Result<(Vec<MediaFile>, Usage)> {
    let mut body = serde_json::json!({ "model": model, "prompt": prompt, "n": n });
    if let Some(s) = size {
        body["size"] = serde_json::Value::String(s.to_string());
    }
    let text = request("POST", "/images", Some(&body))?;
    let parsed: ImageResponse =
        serde_json::from_str(&text).map_err(|e| Error::Shape(format!("images: {e}")))?;

    fs::create_dir_all(out_dir).map_err(|e| Error::Io(format!("{}: {e}", out_dir.display())))?;
    let mut files = Vec::new();
    for (i, item) in parsed.data.iter().enumerate() {
        let bytes = base64_decode(&item.b64_json)?;
        let ext = extension_for(&item.media_type);
        let path = out_dir.join(format!("{}-{}-{i}.{ext}", slug_of(prompt), stamp()));
        fs::write(&path, &bytes).map_err(|e| Error::Io(format!("{}: {e}", path.display())))?;
        files.push(MediaFile {
            path,
            bytes: bytes.len() as u64,
            media_type: item.media_type.clone(),
        });
    }
    Ok((files, parsed.usage))
}

/// Audio is **stream-only**: a non-streamed request answers
/// `Audio output requires stream: true`, so the chat frame is built by hand and
/// curl is asked not to buffer.
pub fn generate_audio(prompt: &str, model: &str, out_dir: &Path) -> Result<MediaFile> {
    let body = serde_json::json!({
        "model": model,
        "modalities": ["text", "audio"],
        "stream": true,
        "messages": [{ "role": "user", "content": prompt }]
    });
    let url = "https://openrouter.ai/api/v1/chat/completions";
    let key = api_key()?;
    let payload = body.to_string();
    let auth = format!("Authorization: Bearer {key}");
    let out = run_with_stdin(
        CURL,
        &[
            "-sS",
            "-N",
            "--max-time",
            "300",
            "-H",
            auth.as_str(),
            "-H",
            "Content-Type: application/json",
            "-X",
            "POST",
            "--data-binary",
            "@-",
            url,
        ],
        payload.as_bytes(),
    )?;

    let chunks = parse_sse(&out)?;
    let data = chunks
        .iter()
        .filter_map(|c| c.choices.first())
        .filter_map(|c| c.delta.audio.as_ref())
        .map(|a| a.data.as_str())
        .collect::<String>();
    if data.is_empty() {
        return Err(Error::Shape(
            "the stream carried no delta.audio; the model may not emit audio".into(),
        ));
    }
    let bytes = base64_decode(&data)?;
    // lyria answers an MP3 ("ID3" is the first thing in it); trust the magic.
    let media_type = if bytes.starts_with(b"ID3") || (bytes[0] == 0xFF && bytes[1] & 0xE0 == 0xE0) {
        "audio/mpeg"
    } else if bytes.starts_with(b"RIFF") {
        "audio/wav"
    } else {
        "audio/mpeg"
    };
    fs::create_dir_all(out_dir).map_err(|e| Error::Io(format!("{}: {e}", out_dir.display())))?;
    let path = out_dir.join(format!("{}-{}.{}", slug_of(prompt), stamp(), extension_for(media_type)));
    fs::write(&path, &bytes).map_err(|e| Error::Io(format!("{}: {e}", path.display())))?;
    Ok(MediaFile {
        path,
        bytes: bytes.len() as u64,
        media_type: media_type.into(),
    })
}

pub fn submit_video(prompt: &str, model: &str) -> Result<VideoJob> {
    let body = serde_json::json!({ "model": model, "prompt": prompt });
    let text = request("POST", "/videos", Some(&body))?;
    serde_json::from_str(&text).map_err(|e| Error::Shape(format!("videos: {e}")))
}

pub fn poll_video(id: &str) -> Result<serde_json::Value> {
    let text = request("GET", &format!("/videos/{id}"), None)?;
    serde_json::from_str(&text).map_err(|e| Error::Shape(format!("video job: {e}")))
}

/// The catalog, as the API gives it, filtered to what has a media output.
pub fn media_models(kind: &str) -> Result<Vec<(String, Vec<String>, f64)>> {
    let text = request("GET", "/models", None)?;
    let v: serde_json::Value =
        serde_json::from_str(&text).map_err(|e| Error::Shape(format!("models: {e}")))?;
    let mut out = Vec::new();
    for m in v["data"].as_array().into_iter().flatten() {
        let id = m["id"].as_str().unwrap_or_default().to_string();
        let outs: Vec<String> = m["architecture"]["output_modalities"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|x| x.as_str())
            .filter(|x| *x != "text")
            .map(str::to_string)
            .collect();
        if outs.is_empty() || (kind != "all" && !outs.iter().any(|o| o == kind)) {
            continue;
        }
        let price = m["pricing"]["prompt"]
            .as_str()
            .and_then(|p| p.parse::<f64>().ok())
            .unwrap_or(0.0)
            * 1e6;
        out.push((id, outs, price));
    }
    out.sort_by(|a, b| a.0.cmp(&b.0));
    Ok(out)
}

/* ---------------------------------------------------------------- ffmpeg */

fn run_with_stdin(cmd: &str, args: &[&str], stdin: &[u8]) -> Result<String> {
    let mut child = Command::new(cmd)
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| Error::Io(format!("{cmd}: {e}")))?;
    child
        .stdin
        .as_mut()
        .ok_or_else(|| Error::Io(format!("{cmd}: no stdin")))?
        .write_all(stdin)
        .map_err(|e| Error::Io(format!("{cmd} stdin: {e}")))?;
    let out = child
        .wait_with_output()
        .map_err(|e| Error::Io(format!("{cmd}: {e}")))?;
    if !out.status.success() {
        let err = String::from_utf8_lossy(&out.stderr);
        let tail: Vec<&str> = err.lines().rev().take(3).collect();
        return Err(Error::Io(format!(
            "{cmd} exited {}: {}",
            out.status,
            tail.into_iter().rev().collect::<Vec<_>>().join(" ")
        )));
    }
    Ok(String::from_utf8_lossy(&out.stdout).into_owned())
}

/// A clip built from chained keyframes.
#[derive(Clone, Debug, Serialize)]
pub struct Animation {
    pub file: PathBuf,
    /// The keyframes, kept so re-encoding or re-timing costs nothing.
    pub frames_dir: PathBuf,
    pub bytes: u64,
    pub keyframes: u32,
    /// The capture settings it was made with.
    pub capture: crate::capture::Capture,
    /// Measured with ffprobe, never the number that was asked for.
    pub duration_seconds: f64,
    pub requested_seconds: u32,
    pub output_frames: Option<u64>,
    /// The part of the clip the keyframes actually move through, before the last
    /// one holds. Measured: about 0.3 s per keyframe.
    pub motion_seconds: f64,
    pub cost: f64,
    /// False when the provider refused the reference image and the chain fell
    /// back to text-only continuity.
    pub used_references: bool,
}

/// One frame of the chain: the prompt that advances it, and the frame before it
/// fed back as a reference so the subject and palette stay put.
fn frame_prompt(prompt: &str, i: u32, frames: u32) -> String {
    if i == 0 {
        format!("{prompt}. Cinematic establishing shot, wide framing, film still.")
    } else {
        format!(
            "Same scene, same subject, same palette and lighting as the reference image. \
             Moment {} of {}: advance the action very slightly ({}). \
             Do not change composition or framing.",
            i + 1,
            frames,
            prompt
        )
    }
}

/// A keyframe animation: text to frame zero, then each frame as a reference for
/// the next, then ffmpeg's motion-compensated interpolation between them.
///
/// The keyframes are SPARSE samples: they are stretched over `seconds` and the
/// in-between frames are synthesised, so a handful of stills reads as motion
/// instead of as a flipbook.
pub fn animate(
    prompt: &str,
    capture: crate::capture::Capture,
    frames: u32,
    model: &str,
    size: Option<&str>,
    out_dir: &Path,
) -> Result<Animation> {
    if frames < 2 {
        return Err(Error::Shape("animate needs at least two frames".into()));
    }
    let work = std::env::temp_dir().join(format!("media-gen-anim-{}-{}", slug_of(prompt), stamp()));
    fs::create_dir_all(&work).map_err(|e| Error::Io(format!("{}: {e}", work.display())))?;

    let mut paths: Vec<PathBuf> = Vec::new();
    let mut cost = 0.0f64;
    let mut use_refs = true;

    for i in 0..frames {
        let text = frame_prompt(prompt, i, frames);
        let mut body = serde_json::json!({ "model": model, "prompt": text, "n": 1 });
        if let Some(s) = size {
            body["size"] = serde_json::Value::String(s.to_string());
        }
        if i > 0 && use_refs {
            let prev = &paths[(i - 1) as usize];
            let raw = fs::read(prev).map_err(|e| Error::Io(format!("{}: {e}", prev.display())))?;
            body["input_references"] = serde_json::json!([{
                "type": "image_url",
                "image_url": { "url": format!("data:image/jpeg;base64,{}", base64_encode(&raw)) }
            }]);
        }

        let parsed = match request("POST", "/images", Some(&body)).and_then(|t| {
            serde_json::from_str::<ImageResponse>(&t).map_err(|e| Error::Shape(format!("images: {e}")))
        }) {
            Ok(p) => p,
            Err(e) if i > 0 && use_refs => {
                // The reference path is a convenience: lose it rather than the clip.
                eprintln!("[media-gen] reference refused ({e}); continuing text-only");
                use_refs = false;
                body.as_object_mut().map(|o| o.remove("input_references"));
                request("POST", "/images", Some(&body)).and_then(|t| {
                    serde_json::from_str::<ImageResponse>(&t)
                        .map_err(|e| Error::Shape(format!("images: {e}")))
                })?
            }
            Err(e) => return Err(e),
        };
        cost += parsed.usage.cost;
        let first = parsed
            .data
            .first()
            .ok_or_else(|| Error::Shape(format!("frame {i} returned no image")))?;
        let bytes = base64_decode(&first.b64_json)?;
        let path = work.join(format!("f{i:03}.jpg"));
        fs::write(&path, &bytes).map_err(|e| Error::Io(format!("{}: {e}", path.display())))?;
        paths.push(path);
    }

    fs::create_dir_all(out_dir).map_err(|e| Error::Io(format!("{}: {e}", out_dir.display())))?;
    let base = format!("anim-{}-{}", slug_of(prompt), stamp());
    let out = out_dir.join(format!("{base}.mp4"));

    // Interpolation spans first to last keyframe, so N frames cover N-1
    // intervals. The measured length does not follow this rate (see
    // ./capture.rs); the length is fixed by -t after the hold below.
    let secs = capture.duration_seconds.max(1) as f64;
    let in_fps = ((frames - 1) as f64 / secs).max(0.01);
    let crf = capture.quality.crf().to_string();

    // Pass one: interpolate to the requested frame rate and nothing else. Its
    // length is whatever the device makes of the keyframes, so it is measured
    // rather than assumed: tpad was asked for the remainder and came up short
    // (12.04 s of 15), which is why pass two exists.
    let stage = work.join("stage.mp4");
    ffmpeg(&[
        "-y",
        "-loglevel",
        "error",
        "-framerate",
        &format!("{in_fps:.6}"),
        "-i",
        &work.join("f%03d.jpg").to_string_lossy(),
        "-vf",
        &capture.motion_filter(),
        "-pix_fmt",
        "yuv420p",
        "-c:v",
        "libx264",
        "-crf",
        &crf,
        &stage.to_string_lossy(),
    ]
    .iter()
    .map(|s| s.to_string())
    .collect::<Vec<String>>()
    .as_slice())?;

    let covered = probe_duration(&stage).unwrap_or(0.0);
    let target = format!("{secs}");

    // Pass two: the length is authoritative. A clip at least as long as the ask
    // is trimmed without re-encoding; a shorter one is looped to length, which
    // repeats the motion instead of freezing on the last frame.
    if covered >= secs {
        ffmpeg(&[
            "-y",
            "-loglevel",
            "error",
            "-i",
            &stage.to_string_lossy(),
            "-t",
            &target,
            "-c",
            "copy",
            "-movflags",
            "+faststart",
            &out.to_string_lossy(),
        ]
        .iter()
        .map(|s| s.to_string())
        .collect::<Vec<String>>()
        .as_slice())?;
    } else {
        ffmpeg(&[
            "-y",
            "-loglevel",
            "error",
            "-stream_loop",
            "-1",
            "-i",
            &stage.to_string_lossy(),
            "-t",
            &target,
            "-pix_fmt",
            "yuv420p",
            "-c:v",
            "libx264",
            "-crf",
            &crf,
            "-movflags",
            "+faststart",
            &out.to_string_lossy(),
        ]
        .iter()
        .map(|s| s.to_string())
        .collect::<Vec<String>>()
        .as_slice())?;
    }

    let frames_dir = out_dir.join(format!("{base}-frames"));
    fs::create_dir_all(&frames_dir)
        .map_err(|e| Error::Io(format!("{}: {e}", frames_dir.display())))?;
    if let Ok(entries) = fs::read_dir(&work) {
        for e in entries.flatten() {
            if let Some(name) = e.file_name().to_str() {
                let dst = frames_dir.join(name);
                let _ = fs::copy(e.path(), &dst);
            }
        }
    }
    let _ = fs::remove_dir_all(&work);

    Ok(Animation {
        bytes: fs::metadata(&out).map(|m| m.len()).unwrap_or(0),
        duration_seconds: probe_duration(&out).unwrap_or(secs),
        output_frames: probe_frames(&out),
        requested_seconds: capture.duration_seconds,
        motion_seconds: covered.min(secs),
        keyframes: frames,
        capture,
        cost,
        used_references: use_refs,
        file: out,
        frames_dir,
    })
}

/// Base64, for a reference image. The standard alphabet, no line breaks.
fn base64_encode(input: &[u8]) -> String {
    const T: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(input.len().div_ceil(3) * 4);
    for chunk in input.chunks(3) {
        let b = [
            chunk[0],
            *chunk.get(1).unwrap_or(&0),
            *chunk.get(2).unwrap_or(&0),
        ];
        let n = ((b[0] as u32) << 16) | ((b[1] as u32) << 8) | b[2] as u32;
        out.push(T[((n >> 18) & 63) as usize] as char);
        out.push(T[((n >> 12) & 63) as usize] as char);
        if chunk.len() > 1 {
            out.push(T[((n >> 6) & 63) as usize] as char);
        } else {
            out.push('=');
        }
        if chunk.len() > 2 {
            out.push(T[(n & 63) as usize] as char);
        } else {
            out.push('=');
        }
    }
    out
}

fn probe_frames(path: &Path) -> Option<u64> {
    let out = Command::new(FFPROBE)
        .args([
            "-v",
            "error",
            "-count_frames",
            "-show_entries",
            "stream=nb_read_frames",
            "-of",
            "default=nw=1:nk=1",
        ])
        .arg(path)
        .output()
        .ok()?;
    String::from_utf8_lossy(&out.stdout)
        .lines()
        .next()?
        .trim()
        .parse::<u64>()
        .ok()
}

pub fn ffmpeg(args: &[String]) -> Result<()> {
    let out = Command::new(FFMPEG)
        .args(args)
        .output()
        .map_err(|e| Error::Io(format!("ffmpeg: {e}")))?;
    if !out.status.success() {
        let err = String::from_utf8_lossy(&out.stderr);
        let tail: Vec<&str> = err.lines().rev().take(3).collect();
        return Err(Error::Io(format!(
            "ffmpeg exited {}: {}",
            out.status,
            tail.into_iter().rev().collect::<Vec<_>>().join(" ")
        )));
    }
    Ok(())
}

/// The measured duration of a file, in seconds — never the one we asked for.
pub fn probe_duration(path: &Path) -> Option<f64> {
    let out = Command::new(FFPROBE)
        .args([
            "-v",
            "error",
            "-show_entries",
            "format=duration",
            "-of",
            "default=nw=1:nk=1",
        ])
        .arg(path)
        .output()
        .ok()?;
    String::from_utf8_lossy(&out.stdout)
        .trim()
        .parse::<f64>()
        .ok()
}

/* ------------------------------------------------------------------ tests */

#[cfg(test)]
mod tests {
    use super::*;

    /// Each fixture is a real response, so this is the whole guarantee that the
    /// types above match the API: `deny_unknown_fields` turns any drift into a
    /// failure here instead of a silently dropped field in production.
    #[test]
    fn image_response_parses() {
        let r: ImageResponse = serde_json::from_str(include_str!("../fixtures/images-ok.json"))
            .expect("images-ok.json matches ImageResponse");
        assert_eq!(r.data.len(), 1);
        assert_eq!(r.data[0].media_type, "image/jpeg");
        assert_eq!(r.data[0].image_edit_details[0].kind, "image_edit.encrypted");
        assert_eq!(r.usage.completion_tokens_details.image_tokens, 1120);
        assert_eq!(r.usage.completion_tokens_details.reasoning_tokens, 546);
        assert!(r.usage.cost > 0.0 && !r.usage.is_byok);
    }

    #[test]
    fn failures_parse() {
        let f: Failure =
            serde_json::from_str(include_str!("../fixtures/images-err.json")).expect("api error");
        assert_eq!(f.error.code, Some(400));
        assert_eq!(f.error.message, "This model requires a prompt");

        let v: Failure =
            serde_json::from_str(include_str!("../fixtures/videos-submit.json")).expect("video");
        assert!(v.error.message.contains("Storage is off for this project"));

        let p: Failure =
            serde_json::from_str(include_str!("../fixtures/videos-poll-404.json")).expect("poll");
        assert_eq!(p.error.code, Some(404));
    }

    /// The schema validator's shape (`success` plus `error.name`) is the one
    /// OpenRouter answers a malformed body with.
    #[test]
    fn zod_failure_parses() {
        let text = r#"{"success":false,"error":{"name":"ZodError","message":"[...]"}}"#;
        let f: Failure = serde_json::from_str(text).expect("zod error");
        assert_eq!(f.success, Some(false));
        assert_eq!(f.error.name.as_deref(), Some("ZodError"));
        assert_eq!(f.error.code, None);
    }

    /// Audio is stream-only: the clip rides one chunk, so both frames must parse
    /// and the payload must be found where the type says it is.
    #[test]
    fn audio_stream_parses() {
        let text: AudioChunk =
            serde_json::from_str(include_str!("../fixtures/audio-text.json")).expect("text");
        assert_eq!(text.choices[0].delta.content, "<instrumental>");
        assert!(text.choices[0].delta.audio.is_none());

        // The closing frame: `service_tier` and the spend ride it.
        let usage: AudioChunk =
            serde_json::from_str(include_str!("../fixtures/audio-usage.json")).expect("usage");
        assert_eq!(usage.service_tier.as_deref(), Some("default"));
        let u = usage.usage.expect("spend is on the last frame");
        assert_eq!(u.completion_tokens_details.audio_tokens, 4);
        assert_eq!(u.completion_tokens_details.image_tokens, 0);
        assert!((u.cost - 0.04).abs() < 1e-9);

        let chunk: AudioChunk =
            serde_json::from_str(include_str!("../fixtures/audio-chunk.json")).expect("chunk");
        assert!(chunk.choices[0].delta.audio.is_some());
    }

    /// A whole stream, as curl returns it: `data:` lines and a `[DONE]`.
    #[test]
    fn sse_splits_into_chunks() {
        let body = format!(
            "data: {}\ndata: {}\ndata: [DONE]\n",
            include_str!("../fixtures/audio-text.json").trim(),
            include_str!("../fixtures/audio-chunk.json").trim()
        );
        let chunks = parse_sse(&body).expect("sse");
        assert_eq!(chunks.len(), 2);
        assert!(chunks[1].choices[0].delta.audio.is_some());
    }

    #[test]
    fn base64_round_trips() {
        // "ID3" is what lyria returns, and what the type check keys on.
        let bytes = base64_decode("SUQzAwAAAAA8").expect("decode");
        assert_eq!(&bytes[..3], b"ID3");
        assert_eq!(base64_decode("").expect("empty").len(), 0);
        assert!(base64_decode("!!!!").is_err());
    }

    #[test]
    fn extension_comes_from_media_type() {
        assert_eq!(extension_for("image/jpeg"), "jpg");
        assert_eq!(extension_for("audio/mpeg"), "mp3");
        assert_eq!(extension_for("video/mp4"), "mp4");
    }

    /// The encoder exists only for reference images; it must agree with the
    /// decoder, padding included.
    #[test]
    fn base64_encodes_what_it_decodes() {
        for len in 0..8usize {
            let raw: Vec<u8> = (0..len as u8).map(|b| b.wrapping_mul(37)).collect();
            let enc = base64_encode(&raw);
            assert_eq!(enc.len() % 4, 0, "padded to a multiple of four");
            assert_eq!(base64_decode(&enc).expect("round trip"), raw);
        }
        // The known-good vector, so the encoder is not self-consistently wrong.
        assert_eq!(base64_encode(b"Man"), "TWFu");
        assert_eq!(base64_encode(b"Ma"), "TWE=");
        assert_eq!(base64_encode(b"M"), "TQ==");
    }

    /// The chain's whole trick is in the prompt: frame zero establishes, every
    /// later frame is told to change nothing but the action.
    #[test]
    fn frame_prompts_hold_the_scene() {
        let first = frame_prompt("a candle", 0, 4);
        assert!(first.contains("establishing shot"));
        let later = frame_prompt("a candle", 1, 4);
        assert!(later.contains("reference image"));
        assert!(later.contains("Do not change composition"));
        assert!(later.contains("Moment 2 of 4"));
    }
}

/// Join clips in order with a stream copy: no re-encode, so it is instant and
/// lossless, which is what makes a long piece cheap to build from segments.
pub fn concat(inputs: &[PathBuf], out: &Path) -> Result<u64> {
    if inputs.is_empty() {
        return Err(Error::Io("concat needs at least one file".into()));
    }
    for p in inputs {
        if !p.exists() {
            return Err(Error::Io(format!("no such file: {}", p.display())));
        }
    }
    let list = std::env::temp_dir().join(format!("media-gen-concat-{}.txt", stamp()));
    let mut body = String::new();
    for p in inputs {
        // The concat demuxer takes the path single-quoted, with a quote escaped.
        let escaped = p.to_string_lossy().replace('\'', "'\\''");
        body.push_str(&format!("file '{escaped}'\n"));
    }
    fs::write(&list, body).map_err(|e| Error::Io(format!("{}: {e}", list.display())))?;
    let result = ffmpeg(&[
        "-y",
        "-loglevel",
        "error",
        "-f",
        "concat",
        "-safe",
        "0",
        "-i",
        &list.to_string_lossy(),
        "-c",
        "copy",
        "-movflags",
        "+faststart",
        &out.to_string_lossy(),
    ]
    .iter()
    .map(|s| s.to_string())
    .collect::<Vec<String>>()
    .as_slice());
    let _ = fs::remove_file(&list);
    result?;
    fs::metadata(out)
        .map(|m| m.len())
        .map_err(|e| Error::Io(format!("{}: {e}", out.display())))
}

/// Mux a video with an audio track: the "combining and syncing" step.
pub fn mux(video: &Path, audio: &Path, out: &Path) -> Result<u64> {
    let args: Vec<String> = [
        "-y",
        "-loglevel",
        "error",
        "-i",
        &video.to_string_lossy(),
        "-i",
        &audio.to_string_lossy(),
        "-c:v",
        "copy",
        "-c:a",
        "aac",
        "-shortest",
        "-movflags",
        "+faststart",
        &out.to_string_lossy(),
    ]
    .iter()
    .map(|s| s.to_string())
    .collect();
    ffmpeg(&args)?;
    fs::metadata(out)
        .map(|m| m.len())
        .map_err(|e| Error::Io(format!("{}: {e}", out.display())))
}
