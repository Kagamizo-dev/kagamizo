//! `media-stream` — ingest, package and serve media for review.

use media_stream::{
    default_bind, default_hls_port, default_out_dir, default_player, default_port,
    default_rtmp_port, default_rtsp_port, default_segment_seconds, default_srt_port,
    default_webrtc_port, open_target, package, run_ingest, serve, url_for, Error, IngestPorts,
    InputKind, Player,
};
use std::path::PathBuf;
use std::sync::atomic::AtomicBool;
use std::sync::Arc;

const HELP: &str = "\
media-stream — camera/phone ingest, HLS packaging, HTTP review and player open

  media-stream package INPUT --out DIR [--segment-seconds N] [--camera]
        [--duration SECONDS]
        package a file, camera (/dev/video*, UVC) or network input
        (http(s), hls, rtsp, rtmp(s), srt) into DIR/index.m3u8
  media-stream serve DIR [--bind ADDR] [--port N] [--open] [--player P]
        serve DIR over HTTP/HLS (GET, HEAD, Range) and optionally open it
  media-stream ingest [--bind ADDR] [--config FILE] [--check]
        run the pinned MediaMTX ingest server for phone/DJI publishing over
        RTSP, RTMP, SRT, HLS and WebRTC; --check validates the generated config
  media-stream open TARGET [--player xdg-open|mpv]
        show a file or URL in the desktop session, detached

Defaults: outDir ./out, bind 127.0.0.1, port 8080, 4 s segments,
player xdg-open. No auth, no guest links: bind loopback unless you choose a
LAN address for a phone or camera on your own network.
";

struct Args {
    words: Vec<String>,
    out: Option<PathBuf>,
    bind: Option<String>,
    port: Option<u16>,
    segment_seconds: Option<u32>,
    duration: Option<u32>,
    player: Option<String>,
    camera: bool,
    open: bool,
    check: bool,
    json: bool,
}

fn parse(argv: &[String]) -> media_stream::Result<Args> {
    let mut a = Args {
        words: Vec::new(),
        out: None,
        bind: None,
        port: None,
        segment_seconds: None,
        duration: None,
        player: None,
        camera: false,
        open: false,
        check: false,
        json: false,
    };
    let mut i = 0;
    while i < argv.len() {
        match argv[i].as_str() {
            "--out" => {
                i += 1;
                a.out = argv.get(i).cloned().map(PathBuf::from);
            }
            "--bind" => {
                i += 1;
                a.bind = argv.get(i).cloned();
            }
            "--port" => {
                i += 1;
                a.port = argv
                    .get(i)
                    .map(|v| {
                        v.parse::<u16>()
                            .map_err(|_| Error::Spec("--port must be 0..65535".into()))
                    })
                    .transpose()?;
            }
            "--segment-seconds" => {
                i += 1;
                a.segment_seconds = argv
                    .get(i)
                    .map(|v| {
                        v.parse::<u32>()
                            .map_err(|_| Error::Spec("--segment-seconds must be a number".into()))
                    })
                    .transpose()?;
            }
            "--duration" => {
                i += 1;
                a.duration = argv
                    .get(i)
                    .map(|v| {
                        v.parse::<u32>()
                            .map_err(|_| Error::Spec("--duration must be seconds".into()))
                    })
                    .transpose()?;
            }
            "--player" => {
                i += 1;
                a.player = argv.get(i).cloned();
            }
            "--camera" => a.camera = true,
            "--open" => a.open = true,
            "--check" => a.check = true,
            "--json" => a.json = true,
            other => a.words.push(other.to_string()),
        }
        i += 1;
    }
    Ok(a)
}

fn run() -> media_stream::Result<()> {
    let argv: Vec<String> = std::env::args().skip(1).collect();
    if argv.is_empty() || matches!(argv[0].as_str(), "-h" | "--help" | "help") {
        print!("{HELP}");
        return Ok(());
    }
    let cmd = argv[0].as_str();
    let a = parse(&argv[1..])?;
    let first = a.words.first().cloned();

    match cmd {
        "package" => {
            let input = first.ok_or_else(|| Error::Spec("package needs INPUT".into()))?;
            let out = match &a.out {
                Some(d) => d.clone(),
                None => std::env::var("MEDIA_OUT_DIR")
                    .map(PathBuf::from)
                    .unwrap_or_else(|_| PathBuf::from(default_out_dir())),
            };
            let res = package(
                &input,
                a.camera,
                &out,
                a.segment_seconds.unwrap_or_else(default_segment_seconds),
                a.duration,
            )?;
            if a.json {
                println!(
                    "{}",
                    serde_json::to_string_pretty(&res)
                        .map_err(|e| Error::Shape(format!("package: {e}")))?
                );
            } else {
                println!(
                    "{}\t{} segments of {}s\t{:?}",
                    res.playlist.display(),
                    res.segments,
                    res.segment_seconds,
                    res.kind
                );
            }
        }
        "ingest" => {
            let bind = a.bind.clone().unwrap_or_else(|| default_bind().to_string());
            let ports = IngestPorts {
                bind,
                rtsp: default_rtsp_port(),
                rtmp: default_rtmp_port(),
                hls: default_hls_port(),
                webrtc: default_webrtc_port(),
                srt: default_srt_port(),
            };
            let cfg = a
                .out
                .clone()
                .unwrap_or_else(|| PathBuf::from(default_out_dir()).join("mediamtx.yml"));
            run_ingest(&ports, &cfg, a.check)?;
        }
        "serve" => {
            let dir = PathBuf::from(first.ok_or_else(|| Error::Spec("serve needs DIR".into()))?);
            if !dir.is_dir() {
                return Err(Error::Io(format!("no such directory: {}", dir.display())));
            }
            let bind = a.bind.clone().unwrap_or_else(|| default_bind().to_string());
            let port = a.port.unwrap_or_else(default_port);
            let player = match &a.player {
                Some(p) => p.parse::<Player>()?,
                None => default_player().parse::<Player>()?,
            };
            if a.open {
                let target = url_for(&bind, port, "index.m3u8");
                let _ = open_target(&target, player);
            }
            serve(&dir, &bind, port, Some(Arc::new(AtomicBool::new(false))))?;
        }
        "open" => {
            let target = first.ok_or_else(|| Error::Spec("open needs TARGET".into()))?;
            let player = match &a.player {
                Some(p) => p.parse::<Player>()?,
                None => default_player().parse::<Player>()?,
            };
            open_target(&target, player)?;
            println!("{target}");
        }
        "kind" => {
            let input = first.ok_or_else(|| Error::Spec("kind needs INPUT".into()))?;
            let kind: InputKind = media_stream::classify_input(&input, a.camera)?;
            println!("{kind:?}");
        }
        other => {
            return Err(Error::Spec(format!("unknown command: {other}\n\n{HELP}")));
        }
    }
    Ok(())
}

fn main() {
    if let Err(e) = run() {
        eprintln!("media-stream: {e}");
        std::process::exit(1);
    }
}
