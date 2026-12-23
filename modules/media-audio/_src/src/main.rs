//! `media-audio` — the module's tool.
//!
//!   media-audio analyze MANIFEST --id ID [--out DIR] [--json]
//!       probe, loudness, tempo, onsets, key, fingerprint, spectrogram and
//!       waveform; writes DIR/<id>/analysis.json and two images
//!   media-audio stems MANIFEST --id ID [--model M] [--stems a,b] [--out DIR]
//!       separate the entry into stems with the pinned demucs-rs
//!   media-audio edit MANIFEST --id ID --out FILE
//!       [--section START-END] [--tempo X] [--pitch N] [--gain DB]
//!       trim, time-stretch, pitch-shift and/or change gain with the pinned
//!       ffmpeg and rubberband
//!   media-audio show MANIFEST --id ID [--json]
//!       the entry, its rights and whether a use is permitted
//!   media-audio models
//!       the declared stem models
//!
//! The manifest is the `media-pool/v1` document `media-yt ingest` writes.
//! Every command is held to the entry's rights: analysis needs `analysis`,
//! stems and edits need `personal-derivative`.

use media_audio::{
    analyze, edit, require, show_entry, stems, Edit, PoolManifest, Use, DEMUCS_MODELS,
};
use std::path::PathBuf;

const HELP: &str = "\
media-audio — open-source analysis, stems and edits over the media pool

  media-audio analyze MANIFEST --id ID [--out DIR] [--json]
  media-audio stems   MANIFEST --id ID [--model htdemucs|htdemucs_6s|htdemucs_ft]
                                        [--stems vocals,drums] [--out DIR] [--json]
  media-audio edit    MANIFEST --id ID --out FILE
                                        [--section START-END] [--tempo X]
                                        [--pitch SEMITONES] [--gain DB] [--json]
  media-audio show    MANIFEST --id ID [--json]
  media-audio models

The manifest is media-pool/v1, written by `media-yt ingest`. Every run is
held to the entry's rights: analyze needs the analysis use, stems and edits
need personal-derivative.
";

struct Args {
    words: Vec<String>,
    id: Option<String>,
    out: Option<PathBuf>,
    section: Option<String>,
    tempo: Option<f64>,
    pitch: Option<f64>,
    gain: Option<f64>,
    model: Option<String>,
    stems: Option<String>,
    json: bool,
}

fn parse(argv: &[String]) -> Args {
    let mut a = Args {
        words: Vec::new(),
        id: None,
        out: None,
        section: None,
        tempo: None,
        pitch: None,
        gain: None,
        model: None,
        stems: None,
        json: false,
    };
    let mut i = 0;
    while i < argv.len() {
        match argv[i].as_str() {
            "--id" => {
                i += 1;
                a.id = argv.get(i).cloned();
            }
            "--out" => {
                i += 1;
                a.out = argv.get(i).cloned().map(PathBuf::from);
            }
            "--section" => {
                i += 1;
                a.section = argv.get(i).cloned();
            }
            "--tempo" => {
                i += 1;
                a.tempo = argv.get(i).and_then(|v| v.parse().ok());
            }
            "--pitch" => {
                i += 1;
                a.pitch = argv.get(i).and_then(|v| v.parse().ok());
            }
            "--gain" => {
                i += 1;
                a.gain = argv.get(i).and_then(|v| v.parse().ok());
            }
            "--model" => {
                i += 1;
                a.model = argv.get(i).cloned();
            }
            "--stems" => {
                i += 1;
                a.stems = argv.get(i).cloned();
            }
            "--json" => a.json = true,
            other => a.words.push(other.to_string()),
        }
        i += 1;
    }
    a
}

/// `START-END` as seconds, accepting `SS`, `MM:SS` or `HH:MM:SS`, and
/// trimming a leading `*` the way yt-dlp sections do.
fn parse_section(s: &str) -> media_audio::Result<(f64, f64)> {
    let s = s.trim().trim_start_matches('*');
    let (a, b) = s
        .split_once('-')
        .ok_or_else(|| media_audio::Error::Spec(format!("section must be START-END, got {s:?}")))?;
    Ok((parse_time(a)?, parse_time(b)?))
}

fn parse_time(t: &str) -> media_audio::Result<f64> {
    let f = |s: &str| s.parse::<f64>().ok();
    let parts: Vec<&str> = t.split(':').collect();
    let secs = match parts.as_slice() {
        [s] => f(s),
        [m, s] => match (f(m), f(s)) {
            (Some(m), Some(s)) => Some(m * 60.0 + s),
            _ => None,
        },
        [h, m, s] => match (f(h), f(m), f(s)) {
            (Some(h), Some(m), Some(s)) => Some(h * 3600.0 + m * 60.0 + s),
            _ => None,
        },
        _ => None,
    };
    secs.ok_or_else(|| media_audio::Error::Spec(format!("bad time {t:?}")))
}

fn manifest_path(a: &Args) -> media_audio::Result<PathBuf> {
    a.words
        .first()
        .map(PathBuf::from)
        .ok_or_else(|| media_audio::Error::Spec("needs MANIFEST".into()))
}

fn id_of(a: &Args) -> media_audio::Result<&str> {
    a.id.as_deref()
        .ok_or_else(|| media_audio::Error::Spec("needs --id ID".into()))
}

fn run() -> media_audio::Result<()> {
    let argv: Vec<String> = std::env::args().skip(1).collect();
    if argv.is_empty() || matches!(argv[0].as_str(), "-h" | "--help" | "help") {
        print!("{HELP}");
        return Ok(());
    }
    let cmd = argv[0].as_str();
    let a = parse(&argv[1..]);

    match cmd {
        "models" => {
            for m in DEMUCS_MODELS {
                println!("{m}");
            }
        }
        "show" => {
            let manifest = PoolManifest::load(&manifest_path(&a)?)?;
            let id = id_of(&a)?;
            let entry = manifest
                .get(id)
                .ok_or_else(|| media_audio::Error::Spec(format!("no pool entry {id}")))?;
            if a.json {
                println!("{}", show_entry(entry)?);
            } else {
                println!("{} — {}", entry.id, entry.title);
                println!(
                    "  source {} · provider {} · {:.1}s",
                    entry.source,
                    entry.provider,
                    entry.duration_seconds.unwrap_or(0.0)
                );
                println!(
                    "  license {} ({})",
                    entry.rights.license, entry.rights.allowed_uses.iter().map(|u| u.name()).collect::<Vec<_>>().join(", ")
                );
                for u in [Use::Analysis, Use::PersonalDerivative, Use::Commercial, Use::Redistribution] {
                    println!(
                        "  {}: {}",
                        u.name(),
                        if require(&entry.rights, u).is_ok() { "permitted" } else { "refused" }
                    );
                }
            }
        }
        "analyze" => {
            let manifest = PoolManifest::load(&manifest_path(&a)?)?;
            let id = id_of(&a)?;
            let out = a
                .out
                .clone()
                .or_else(|| std::env::var("MEDIA_OUT_DIR").ok().map(PathBuf::from))
                .unwrap_or_else(|| PathBuf::from("out"));
            let analysis = analyze(&manifest, id, &out)?;
            if a.json {
                println!(
                    "{}",
                    serde_json::to_string_pretty(&analysis)
                        .map_err(|e| media_audio::Error::Shape(format!("analysis: {e}")))?
                );
            } else {
                println!("{} — {}", analysis.source_id, analysis.title);
                println!(
                    "  {:.2}s · {} Hz · {} ch · {}",
                    analysis.technical.duration_seconds,
                    analysis.technical.sample_rate,
                    analysis.technical.channels,
                    analysis.technical.codec.as_deref().unwrap_or("?")
                );
                println!(
                    "  loudness {} LUFS · LRA {} LU · peak {} dBFS",
                    fmt(analysis.loudness.integrated_lufs),
                    fmt(analysis.loudness.range_lu),
                    fmt(analysis.loudness.true_peak_dbfs)
                );
                println!(
                    "  tempo {} bpm ({} beats) · key {} · {} onsets",
                    fmt(analysis.tempo.bpm),
                    analysis.tempo.beat_count,
                    analysis.key.as_deref().unwrap_or("?"),
                    analysis.onsets_seconds.len()
                );
                if let Some(s) = &analysis.spectrogram {
                    println!("  spectrogram {s}");
                }
                if let Some(w) = &analysis.waveform {
                    println!("  waveform {w}");
                }
            }
        }
        "stems" => {
            let manifest = PoolManifest::load(&manifest_path(&a)?)?;
            let id = id_of(&a)?;
            let out = a
                .out
                .clone()
                .or_else(|| std::env::var("MEDIA_OUT_DIR").ok().map(PathBuf::from))
                .unwrap_or_else(|| PathBuf::from("out"));
            let model = a.model.as_deref().unwrap_or("htdemucs");
            let result = stems(&manifest, id, model, a.stems.as_deref(), &out)?;
            if a.json {
                println!(
                    "{}",
                    serde_json::to_string_pretty(&result)
                        .map_err(|e| media_audio::Error::Shape(format!("stems: {e}")))?
                );
            } else {
                println!("{} stems into {}", result.model, result.out_dir);
                for f in &result.files {
                    println!("  {f}");
                }
            }
        }
        "edit" => {
            let manifest = PoolManifest::load(&manifest_path(&a)?)?;
            let id = id_of(&a)?;
            let out = a
                .out
                .clone()
                .ok_or_else(|| media_audio::Error::Spec("edit needs --out FILE".into()))?;
            let e = Edit {
                section: match &a.section {
                    Some(s) => Some(parse_section(s)?),
                    None => None,
                },
                tempo: a.tempo,
                pitch: a.pitch,
                gain_db: a.gain,
            };
            let path = edit(&manifest, id, &e, &out)?;
            println!("{}", path.display());
        }
        other => {
            return Err(media_audio::Error::Spec(format!(
                "unknown command: {other}\n\n{HELP}"
            )))
        }
    }
    Ok(())
}

fn fmt(x: Option<f64>) -> String {
    x.map(|v| format!("{v:.1}")).unwrap_or_else(|| "-".into())
}

fn main() {
    if let Err(e) = run() {
        eprintln!("media-audio: {e}");
        std::process::exit(1);
    }
}
