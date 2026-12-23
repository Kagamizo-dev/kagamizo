//! `media-edit` — the CapCut-shaped non-destructive timeline CLI.

use media_edit::{
    add_clip, default_out_dir, default_quality, describe, move_clip, new_project, open_path,
    parse_time_ms, remove_clip, render, speed_clip, split_clip, trim_clip, Clip, Error, Fit, Project,
    Quality, TrackKind,
};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

const HELP: &str = "\
media-edit — CapCut-shaped non-destructive timeline CLI

  media-edit init FILE --width W --height H --fps F --duration T [--background #rrggbb]
  media-edit add-video FILE --track ID --source PATH --at T --duration T
        [--in T] [--speed R] [--volume V] [--fit contain|cover|stretch] [--scale R]
        [--offset-x PX] [--offset-y PX] [--opacity V] [--fade-in T] [--fade-out T]
        [--brightness V] [--contrast V] [--saturation V] [--hue DEG] [--blur SIGMA]
        [--id ID]
  media-edit add-audio FILE --track ID --source PATH --at T --duration T
        [--in T] [--speed R] [--volume V] [--fade-in T] [--fade-out T] [--id ID]
  media-edit add-text FILE --track ID --text STR --at T --duration T
        [--x 0.5] [--y 0.8] [--size 64] [--color #ffffff] [--font PATH] [--box] [--id ID]
  media-edit trim FILE --track ID --clip ID [--start T] [--duration T] [--in T]
  media-edit move FILE --track ID --clip ID --to T
  media-edit speed FILE --track ID --clip ID --rate R
  media-edit split FILE --track ID --clip ID --at T
  media-edit remove FILE --track ID --clip ID
  media-edit inspect FILE [--json]
  media-edit render FILE [--out FILE.mp4] [--quality draft|standard|high]
  media-edit preview FILE [--out FILE.mp4] [--quality draft|standard|high]
        render then open the result with the pinned xdg-open (or MEDIA_EDIT_OPEN)
  media-edit open FILE
        open an already-rendered file or source in the desktop session

Times: 500ms, 5s, 1.5s, 1m, or bare milliseconds. The project JSON is edited
in place; render compiles one ffmpeg filter graph and never mutates it.
";

fn flags(args: &[String]) -> Result<(Vec<String>, BTreeMap<String, String>), Error> {
    let bools = ["json", "box", "help"];
    let mut words = Vec::new();
    let mut map = BTreeMap::new();
    let mut i = 0;
    while i < args.len() {
        let a = &args[i];
        if let Some(k) = a.strip_prefix("--") {
            if bools.contains(&k) {
                map.insert(k.to_string(), "true".into());
            } else {
                i += 1;
                let v = args
                    .get(i)
                    .ok_or_else(|| Error::Spec(format!("--{k} needs a value")))?;
                map.insert(k.to_string(), v.clone());
            }
        } else {
            words.push(a.clone());
        }
        i += 1;
    }
    Ok((words, map))
}

fn need<'a>(m: &'a BTreeMap<String, String>, k: &str) -> Result<&'a String, Error> {
    m.get(k)
        .ok_or_else(|| Error::Spec(format!("--{k} is required")))
}

fn f64_flag(m: &BTreeMap<String, String>, k: &str) -> Result<Option<f64>, Error> {
    match m.get(k) {
        None => Ok(None),
        Some(v) => {
            let x: f64 = v.parse().map_err(|_| Error::Spec(format!("--{k} must be a number")))?;
            if !x.is_finite() {
                return Err(Error::Spec(format!("--{k} must be finite")));
            }
            Ok(Some(x))
        }
    }
}

fn f64_or(v: Option<f64>, default: f64) -> f64 {
    v.unwrap_or(default)
}

fn time_flag(m: &BTreeMap<String, String>, k: &str) -> Result<Option<u64>, Error> {
    m.get(k).map(|v| parse_time_ms(v)).transpose()
}

fn load(path: &str) -> Result<Project, Error> {
    let text = fs::read_to_string(path).map_err(|e| Error::Io(format!("{path}: {e}")))?;
    serde_json::from_str(&text).map_err(|e| Error::Shape(format!("{path}: {e}")))
}

fn save(path: &str, p: &Project) -> Result<(), Error> {
    let json = serde_json::to_string_pretty(p).map_err(|e| Error::Shape(format!("project: {e}")))?;
    fs::write(path, json + "\n").map_err(|e| Error::Io(format!("{path}: {e}")))
}

fn slug(s: &str) -> String {
    let mut out = String::new();
    for c in s.chars() {
        let c = c.to_ascii_lowercase();
        if c.is_ascii_alphanumeric() {
            out.push(c);
        } else if !out.ends_with('-') {
            out.push('-');
        }
    }
    let out = out.trim_matches('-').to_owned();
    if out.is_empty() {
        "film".into()
    } else {
        out
    }
}

fn run() -> Result<(), Error> {
    let argv: Vec<String> = std::env::args().skip(1).collect();
    if argv.is_empty() || matches!(argv[0].as_str(), "-h" | "--help" | "help") {
        print!("{HELP}");
        return Ok(());
    }
    let cmd = argv[0].as_str();
    let (words, m) = flags(&argv[1..])?;
    if m.contains_key("help") {
        print!("{HELP}");
        return Ok(());
    }
    let file = words
        .first()
        .ok_or_else(|| Error::Spec(format!("{cmd} needs a project FILE")))?;

    match cmd {
        "init" => {
            let width: u32 = need(&m, "width")?.parse().map_err(|_| Error::Spec("bad width".into()))?;
            let height: u32 = need(&m, "height")?.parse().map_err(|_| Error::Spec("bad height".into()))?;
            let fps: u32 = need(&m, "fps")?.parse().map_err(|_| Error::Spec("bad fps".into()))?;
            let duration = parse_time_ms(need(&m, "duration")?)?;
            let bg = m.get("background").map(String::as_str).unwrap_or("#000000");
            let p = new_project(width, height, fps, duration, bg);
            media_edit::validate(&p)?;
            save(file, &p)?;
            println!("created {file}");
        }
        "add-video" => {
            let mut p = load(file)?;
            let mut c = Clip {
                source: Some(need(&m, "source")?.clone()),
                start_ms: time_flag(&m, "at")?.unwrap_or(0),
                duration_ms: time_flag(&m, "duration")?.unwrap_or(1000),
                source_start_ms: time_flag(&m, "in")?.unwrap_or(0),
                speed: f64_or(f64_flag(&m, "speed")?, 1.0),
                volume: f64_or(f64_flag(&m, "volume")?, 1.0),
                opacity: f64_or(f64_flag(&m, "opacity")?, 1.0),
                scale: f64_or(f64_flag(&m, "scale")?, 1.0),
                offset_x: m.get("offset-x").and_then(|v| v.parse().ok()).unwrap_or(0),
                offset_y: m.get("offset-y").and_then(|v| v.parse().ok()).unwrap_or(0),
                fade_in_ms: time_flag(&m, "fade-in")?.unwrap_or(0),
                fade_out_ms: time_flag(&m, "fade-out")?.unwrap_or(0),
                brightness: f64_or(f64_flag(&m, "brightness")?, 0.0),
                contrast: f64_or(f64_flag(&m, "contrast")?, 1.0),
                saturation: f64_or(f64_flag(&m, "saturation")?, 1.0),
                hue_deg: f64_or(f64_flag(&m, "hue")?, 0.0),
                blur: f64_or(f64_flag(&m, "blur")?, 0.0),
                ..Default::default()
            };
            c.id = m.get("id").cloned().unwrap_or_default();
            c.fit = match m.get("fit").map(String::as_str).unwrap_or("cover") {
                "contain" => Fit::Contain,
                "cover" => Fit::Cover,
                "stretch" => Fit::Stretch,
                other => return Err(Error::Spec(format!("unknown fit {other}"))),
            };
            let id = add_clip(&mut p, need(&m, "track")?, TrackKind::Video, c)?;
            save(file, &p)?;
            println!("{file}\t{id}");
        }
        "add-audio" => {
            let mut p = load(file)?;
            let mut c = Clip {
                source: Some(need(&m, "source")?.clone()),
                start_ms: time_flag(&m, "at")?.unwrap_or(0),
                duration_ms: time_flag(&m, "duration")?.unwrap_or(1000),
                source_start_ms: time_flag(&m, "in")?.unwrap_or(0),
                speed: f64_or(f64_flag(&m, "speed")?, 1.0),
                volume: f64_or(f64_flag(&m, "volume")?, 1.0),
                fade_in_ms: time_flag(&m, "fade-in")?.unwrap_or(0),
                fade_out_ms: time_flag(&m, "fade-out")?.unwrap_or(0),
                ..Default::default()
            };
            c.id = m.get("id").cloned().unwrap_or_default();
            let id = add_clip(&mut p, need(&m, "track")?, TrackKind::Audio, c)?;
            save(file, &p)?;
            println!("{file}\t{id}");
        }
        "add-text" => {
            let mut p = load(file)?;
            let mut c = Clip {
                text: Some(need(&m, "text")?.clone()),
                start_ms: time_flag(&m, "at")?.unwrap_or(0),
                duration_ms: time_flag(&m, "duration")?.unwrap_or(1000),
                text_x: f64_or(f64_flag(&m, "x")?, 0.5),
                text_y: f64_or(f64_flag(&m, "y")?, 0.8),
                font_size: m.get("size").and_then(|v| v.parse().ok()).unwrap_or(64),
                color: m.get("color").cloned().unwrap_or_else(|| "#ffffff".into()),
                font: m.get("font").cloned(),
                boxed: m.contains_key("box"),
                ..Default::default()
            };
            c.id = m.get("id").cloned().unwrap_or_default();
            let id = add_clip(&mut p, need(&m, "track")?, TrackKind::Text, c)?;
            save(file, &p)?;
            println!("{file}\t{id}");
        }
        "trim" => {
            let mut p = load(file)?;
            trim_clip(
                &mut p,
                need(&m, "track")?,
                need(&m, "clip")?,
                time_flag(&m, "start")?,
                time_flag(&m, "duration")?,
                time_flag(&m, "in")?,
            )?;
            save(file, &p)?;
            println!("{file}");
        }
        "move" => {
            let mut p = load(file)?;
            let to = time_flag(&m, "to")?.ok_or_else(|| Error::Spec("--to is required".into()))?;
            move_clip(&mut p, need(&m, "track")?, need(&m, "clip")?, to)?;
            save(file, &p)?;
            println!("{file}");
        }
        "speed" => {
            let mut p = load(file)?;
            let rate: f64 = need(&m, "rate")?
                .parse()
                .map_err(|_| Error::Spec("--rate must be a number".into()))?;
            speed_clip(&mut p, need(&m, "track")?, need(&m, "clip")?, rate)?;
            save(file, &p)?;
            println!("{file}");
        }
        "split" => {
            let mut p = load(file)?;
            let at = time_flag(&m, "at")?.ok_or_else(|| Error::Spec("--at is required".into()))?;
            let id = split_clip(&mut p, need(&m, "track")?, need(&m, "clip")?, at)?;
            save(file, &p)?;
            println!("{file}\t{id}");
        }
        "remove" => {
            let mut p = load(file)?;
            remove_clip(&mut p, need(&m, "track")?, need(&m, "clip")?)?;
            save(file, &p)?;
            println!("{file}");
        }
        "inspect" => {
            let p = load(file)?;
            media_edit::validate(&p)?;
            if m.contains_key("json") {
                println!(
                    "{}",
                    serde_json::to_string_pretty(&p).map_err(|e| Error::Shape(format!("project: {e}")))?
                );
            } else {
                print!("{}", describe(&p));
            }
        }
        "render" | "preview" => {
            let p = load(file)?;
            let out = match m.get("out") {
                Some(o) => PathBuf::from(o),
                None => {
                    let stem = Path::new(file)
                        .file_stem()
                        .and_then(|s| s.to_str())
                        .unwrap_or("film");
                    let dir = std::env::var("MEDIA_OUT_DIR")
                        .unwrap_or_else(|_| default_out_dir().to_string());
                    PathBuf::from(dir).join(format!("{}.mp4", slug(stem)))
                }
            };
            let default_q = if cmd == "preview" {
                "draft"
            } else {
                default_quality()
            };
            let quality = Quality::parse(
                m.get("quality").map(String::as_str).unwrap_or(default_q),
            )?;
            let summary = render(&p, &out, quality)?;
            println!(
                "{}\t{}ms measured\t{} video, {} audio, {} text clips",
                summary.file.display(),
                summary.duration_ms,
                summary.video_clips,
                summary.audio_clips,
                summary.text_clips
            );
            if cmd == "preview" {
                open_path(&summary.file)?;
                println!("opened {}", summary.file.display());
            }
        }
        "open" => {
            let target = PathBuf::from(file);
            open_path(&target)?;
            println!("opened {}", target.display());
        }
        other => return Err(Error::Spec(format!("unknown command: {other}\n\n{HELP}"))),
    }
    Ok(())
}

fn main() {
    if let Err(e) = run() {
        eprintln!("media-edit: {e}");
        std::process::exit(1);
    }
}
