//! `media-gen` — the module's tool. With no arguments it is the MCP server an
//! agent talks to; with a subcommand it is the same work by hand.
//!
//!   media-gen mcp                       MCP server on stdio
//!   media-gen image  PROMPT [--model M] [--n N] [--size WxH]
//!   media-gen animate PROMPT [--preset P] [--resolution R] [--fps F]
//!                            [--duration S] [--keyframes N] [--motion M]
//!                            [--quality Q]
//!   media-gen presets                    the declared presets and settings
//!   media-gen concat FILE... [--out-file O]
//!   media-gen audio  PROMPT [--model M]
//!   media-gen video  PROMPT [--model M]
//!   media-gen poll   JOB_ID
//!   media-gen mux    VIDEO AUDIO [--out FILE]
//!   media-gen play   FILE                  open the player on it
//!   media-gen player play|pause|status|close
//!   media-gen player seek SECONDS|volume N
//!   media-gen models [image|video|audio|all]
//!
//! Every command writes files under `$MEDIA_OUT_DIR` (default `./out`) and
//! prints paths, never payloads.

use media_gen::{generate_audio, generate_image, media_models, mux, poll_video, submit_video, Error};
use std::path::PathBuf;

fn default_image() -> &'static str { media_gen::default_image() }

const HELP: &str = "\
media-gen — generative media through OpenRouter

  media-gen mcp                          run the MCP server (stdio JSON-RPC)
  media-gen image <prompt> [...]         generate an image      (synchronous)
  media-gen animate <prompt> [...]       keyframes into an MP4   (works today)
  media-gen presets                      presets, resolutions, rates, motions
  media-gen concat <file>...             join clips in order (stream copy)
  media-gen audio <prompt> [...]         generate a clip       (streamed)
  media-gen video <prompt> [...]         submit a video job    (async)
  media-gen poll  <job_id>               check a video job
  media-gen mux   <video> <audio>        combine the two
  media-gen play  <file>                 open the real player on it
  media-gen player <action> [value]      play|pause|seek|volume|status|close
  media-gen models [image|video|audio|all]

Capture flags (animate): --preset <name>  --resolution <720p|1080p|2.7k|4k|vertical>
  --fps <24|25|30|48|60|120>  --duration <seconds>  --frames <2-64>
  --motion <smooth|blend|hold>  --quality <draft|standard|high|master>
  --style <stylized|photoreal>
Other flags: --model <id>  --n <1-4>  --size <WxH>  --out <dir>  --out-file <path>

Auth: $OPENROUTER_API_KEY, else ~/.pi/agent/auth.json (what `pi /login` writes)
";

struct Args {
    words: Vec<String>,
    model: Option<String>,
    n: Option<u32>,
    frames: Option<u32>,
    duration: Option<u32>,
    size: Option<String>,
    preset: Option<String>,
    resolution: Option<String>,
    fps: Option<String>,
    motion: Option<String>,
    quality: Option<String>,
    style: Option<String>,
    out_dir: Option<PathBuf>,
    out_file: Option<PathBuf>,
    path: Vec<PathBuf>,
}

impl Args {
    fn empty() -> Self {
        Args {
            words: Vec::new(),
            model: None,
            n: None,
            frames: None,
            duration: None,
            size: None,
            preset: None,
            resolution: None,
            fps: None,
            motion: None,
            quality: None,
            style: None,
            out_dir: None,
            out_file: None,
            path: Vec::new(),
        }
    }

    /// The capture spec: the named preset first, then every flag overrides one
    /// field of it. A bad value fails here, before a single frame is bought.
    fn capture(&self) -> media_gen::Result<media_gen::capture::Capture> {
        use media_gen::capture::{Capture, Motion, Quality, Resolution, Style};
        let mut c = match &self.preset {
            Some(name) => *media_gen::capture::presets()
                .named
                .get(name)
                .ok_or_else(|| {
                    media_gen::Error::Shape(format!(
                        "no preset {name}; try `media-gen presets`"
                    ))
                })?,
            None => Capture::default(),
        };
        if let Some(v) = &self.resolution {
            c.resolution = v.parse::<Resolution>()?;
        }
        if let Some(v) = &self.fps {
            c.fps = v.parse()?;
        }
        if let Some(v) = self.duration {
            c.duration_seconds = v.clamp(1, 120);
        }
        if let Some(v) = &self.motion {
            c.motion = v.parse::<Motion>()?;
        }
        if let Some(v) = &self.quality {
            c.quality = v.parse::<Quality>()?;
        }
        if let Some(v) = &self.style {
            c.style = v.parse()?;
        }
        Ok(c)
    }
}

fn parse(argv: &[String]) -> Args {
    let mut a = Args::empty();
    let mut i = 0;
    while i < argv.len() {
        match argv[i].as_str() {
            "--model" => {
                i += 1;
                a.model = argv.get(i).cloned();
            }
            "--n" => {
                i += 1;
                a.n = argv.get(i).and_then(|v| v.parse().ok());
            }
            "--size" => {
                i += 1;
                a.size = argv.get(i).cloned();
            }
            "--frames" => {
                i += 1;
                a.frames = argv.get(i).and_then(|v| v.parse().ok());
            }
            "--duration" => {
                i += 1;
                a.duration = argv.get(i).and_then(|v| v.parse().ok());
            }
            "--preset" => {
                i += 1;
                a.preset = argv.get(i).cloned();
            }
            "--resolution" => {
                i += 1;
                a.resolution = argv.get(i).cloned();
            }
            "--fps" => {
                i += 1;
                a.fps = argv.get(i).cloned();
            }
            "--motion" => {
                i += 1;
                a.motion = argv.get(i).cloned();
            }
            "--quality" => {
                i += 1;
                a.quality = argv.get(i).cloned();
            }
            "--style" => {
                i += 1;
                a.style = argv.get(i).cloned();
            }
            "--out" => {
                i += 1;
                a.out_dir = argv.get(i).cloned().map(PathBuf::from);
            }
            "--out-file" => {
                i += 1;
                a.out_file = argv.get(i).cloned().map(PathBuf::from);
            }
            other => a.words.push(other.to_string()),
        }
        i += 1;
    }
    a
}

fn out_dir(a: &Args) -> PathBuf {
    if let Some(d) = &a.out_dir {
        return d.clone();
    }
    if let Ok(d) = std::env::var("MEDIA_OUT_DIR") {
        return PathBuf::from(d);
    }
    PathBuf::from(media_gen::default_out_dir())
}

fn main() {
    let argv: Vec<String> = std::env::args().skip(1).collect();
    if argv.is_empty() {
        media_gen::mcp::serve(out_dir(&Args::empty()));
        return;
    }
    if matches!(argv[0].as_str(), "-h" | "--help" | "help") {
        print!("{HELP}");
        return;
    }

    let a = parse(&argv);
    let cmd = argv[0].as_str();
    // parse() consumes a flag's value, so `words` holds the command followed by
    // positionals only: the prompt, or the paths a subcommand takes.
    let rest: Vec<String> = a.words.iter().skip(1).cloned().collect();
    let prompt = rest.join(" ");

    let result = match cmd {
        "mcp" => {
            media_gen::mcp::serve(out_dir(&a));
            Ok(())
        }
        "image" => generate_image(
            &prompt,
            a.model.as_deref().unwrap_or(default_image()),
            a.n.unwrap_or(1).clamp(1, 4),
            a.size.as_deref(),
            &out_dir(&a),
        )
        .map(|(files, usage)| {
            for f in &files {
                println!("{}\t{} bytes\t{}", f.path.display(), f.bytes, f.media_type);
            }
            println!("cost: ${:.4}", usage.cost);
        }),
        "animate" => a.capture().and_then(|cap| {
            media_gen::animate(
                &prompt,
                cap,
                a.frames.unwrap_or(6).clamp(2, 64),
                a.model.as_deref().unwrap_or(default_image()),
                a.size.as_deref(),
                &out_dir(&a),
            )
        })
        .map(|anim| {
            let cap = anim.capture;
            println!("{}", anim.file.display());
            println!(
                "  {} {} @ {}fps \u{b7} {:.2}s measured (asked {}s){} \u{b7} {} \u{b7} ${:.3}",
                cap.resolution,
                cap.quality_description(),
                cap.fps,
                anim.duration_seconds,
                anim.requested_seconds,
                anim.output_frames
                    .map(|n| format!(", {n} frames"))
                    .unwrap_or_default(),
                format!(
                    "{} keyframes, ~{:.1}s of motion",
                    anim.keyframes, anim.motion_seconds
                ),
                anim.cost
            );
            if anim.duration_seconds + 0.05 < f64::from(anim.requested_seconds) {
                println!(
                    "  note: the vendor's own video models are blocked, so this is keyframes; \
                     more --frames means more movement"
                );
            }
            println!("  frames kept: {}", anim.frames_dir.display());
        }),
        "presets" => {
            print!("{}", media_gen::capture::describe());
            Ok(())
        }
        "concat" => {
            if rest.is_empty() {
                Err(Error::Io("concat needs at least one file".into()))
            } else {
                let inputs: Vec<PathBuf> = rest.iter().map(PathBuf::from).collect();
                let out = a.out_file.clone().unwrap_or_else(|| {
                    out_dir(&a).join(format!("joined-{}.mp4", media_gen::now_stamp()))
                });
                media_gen::concat(&inputs, &out).map(|bytes| {
                    println!("{}\t{bytes} bytes", out.display());
                })
            }
        }
        "audio" => generate_audio(
            &prompt,
            a.model.as_deref().unwrap_or(media_gen::default_audio()),
            &out_dir(&a),
        )
        .map(|f| {
            println!("{}\t{} bytes\t{}", f.path.display(), f.bytes, f.media_type);
        }),
        "video" => submit_video(&prompt, a.model.as_deref().unwrap_or(media_gen::default_video())).map(|job| {
            println!("{}", serde_json::to_string_pretty(&job).unwrap_or_default());
        }),
        "poll" => poll_video(&rest[0]).map(|v| {
            println!("{}", serde_json::to_string_pretty(&v).unwrap_or_default());
        }),
        "mux" => {
            if rest.len() < 2 {
                Err(Error::Io("mux needs a video and an audio path".into()))
            } else {
                let video = PathBuf::from(&rest[0]);
                let audio = PathBuf::from(&rest[1]);
                let out = a.out_file.clone().unwrap_or_else(|| {
                    video.with_file_name(format!(
                        "{}-muxed.mp4",
                        video
                            .file_stem()
                            .map(|s| s.to_string_lossy().to_string())
                            .unwrap_or_else(|| "out".into())
                    ))
                });
                mux(&video, &audio, &out).map(|bytes| println!("{}\t{bytes} bytes", out.display()))
            }
        }
        "play" => {
            match rest.first().map(PathBuf::from) {
                Some(file) => media_gen::player::open(&file).map(|st| {
                    println!("{}", serde_json::to_string_pretty(&st).unwrap_or_default());
                }),
                None => Err(Error::Io("play needs a file: media-gen play <file>".into())),
            }
        }
        "player" => {
            let action = rest.first().cloned().unwrap_or_else(|| "status".into());
            let value = rest.get(1).and_then(|v| v.parse::<f64>().ok());
            media_gen::player::control(&action, value).map(|st| {
                println!("{}", serde_json::to_string_pretty(&st).unwrap_or_default());
            })
        }
        "models" => media_models(rest.first().map(String::as_str).unwrap_or("all")).map(|rows| {
            for (id, outs, price) in rows {
                println!("{id}\t{}\t${price:.2}/M", outs.join(","));
            }
        }),
        other => Err(Error::Io(format!("unknown command: {other}\n\n{HELP}"))),
    };

    if let Err(e) = result {
        eprintln!("media-gen: {e}");
        std::process::exit(1);
    }
}
