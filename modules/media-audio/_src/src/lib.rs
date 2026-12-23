//! `media-audio` — open-source audio analysis, stem separation and edits for
//! the media pool (modules/media-audio).
//!
//! Every tool this crate runs is open source and pinned by Nix: `ffmpeg` and
//! `ffprobe` (probe, loudness, spectrogram, waveform, trim, gain), `aubio`
//! (tempo, onsets, pitch), `keyfinder-cli` (musical key), `chromaprint`'s
//! `fpcalc` (fingerprint), `demucs-rs` (stem separation, HTDemucs v4) and
//! `rubberband` (time-stretch and pitch-shift). Each is invoked as a
//! subprocess with an argument vector, never through a shell, so the crate
//! keeps the same two serde dependencies as its neighbours.
//!
//! The crate reads the `media-pool/v1` manifest `media-yt ingest` writes and
//! holds every run to the entry's rights record: `analyze` needs the
//! `analysis` use, and `stems` and `edit` need `personal-derivative`. A
//! derived file is recorded with the source's uses narrowed to what was
//! asked for, and `../_lean/Rights.lean` proves that narrowing can never
//! add a use the source did not have.
//!
//! The crate tests run no model and no network: they hold the argument
//! builders, the ffmpeg parsers (against a captured summary) and the pool
//! reader to the fixture, and run `analyze` over a synthetic tone with the
//! pinned ffmpeg, the way `../media` indexes a synthetic clip.

use serde::{Deserialize, Serialize};
use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

pub const FFMPEG: &str = env!("FFMPEG");
pub const FFPROBE: &str = env!("FFPROBE");
pub const AUBIOTRACK: &str = env!("AUBIOTRACK");
pub const AUBIOONSET: &str = env!("AUBIOONSET");
pub const KEYFINDER: &str = env!("KEYFINDER");
pub const FPCALC: &str = env!("FPCALC");
pub const DEMUCS: &str = env!("DEMUCS");
pub const RUBBERBAND: &str = env!("RUBBERBAND");
pub const SOX: &str = env!("SOX");

/* ------------------------------------------------------------------ errors */

#[derive(Debug)]
pub enum Error {
    Io(String),
    Shape(String),
    Spec(String),
    Rights(String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Io(m) => write!(f, "{m}"),
            Error::Shape(m) => write!(f, "unexpected tool output: {m}"),
            Error::Spec(m) => write!(f, "{m}"),
            Error::Rights(m) => write!(f, "rights refused: {m}"),
        }
    }
}

impl std::error::Error for Error {}
pub type Result<T> = std::result::Result<T, Error>;

/* ------------------------------------------------------------------ rights */

/// Mirrors `License` in `../media-yt`; the pool document is shared.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum License {
    AllRightsReserved,
    PublicDomain,
    Cc0,
    CcBy,
    CcBySa,
    CcByNc,
    CcByNcSa,
    Unknown,
}

impl License {
    pub fn noncommercial(self) -> bool {
        matches!(self, License::CcByNc | License::CcByNcSa)
    }

    pub fn name(self) -> &'static str {
        match self {
            License::AllRightsReserved => "all-rights-reserved",
            License::PublicDomain => "public-domain",
            License::Cc0 => "cc0",
            License::CcBy => "cc-by",
            License::CcBySa => "cc-by-sa",
            License::CcByNc => "cc-by-nc",
            License::CcByNcSa => "cc-by-nc-sa",
            License::Unknown => "unknown",
        }
    }
}

impl fmt::Display for License {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Use {
    Analysis,
    PersonalDerivative,
    Commercial,
    Redistribution,
}

impl Use {
    pub fn name(self) -> &'static str {
        match self {
            Use::Analysis => "analysis",
            Use::PersonalDerivative => "personal-derivative",
            Use::Commercial => "commercial",
            Use::Redistribution => "redistribution",
        }
    }
}

impl fmt::Display for Use {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Rights {
    pub source: String,
    pub license: License,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rights_holder: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub terms_url: Option<String>,
    pub acquired: String,
    pub allowed_uses: Vec<Use>,
    pub commercial_allowed: bool,
    pub redistribution_allowed: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub attribution: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub notes: Option<String>,
}

impl Rights {
    pub fn permits(&self, u: Use) -> bool {
        self.allowed_uses.contains(&u)
    }

    pub fn validate(&self) -> Result<()> {
        if self.license.noncommercial() && self.commercial_allowed {
            return Err(Error::Spec(format!(
                "{} licenses no commercial use, so commercialAllowed cannot be true",
                self.license
            )));
        }
        if self.allowed_uses.contains(&Use::Commercial) != self.commercial_allowed {
            return Err(Error::Spec(
                "commercialAllowed must match whether allowedUses contains commercial".into(),
            ));
        }
        if self.allowed_uses.contains(&Use::Redistribution) != self.redistribution_allowed {
            return Err(Error::Spec(
                "redistributionAllowed must match whether allowedUses contains redistribution"
                    .into(),
            ));
        }
        Ok(())
    }
}

/// The rights of a derived work: the source's uses narrowed to `wanted`.
/// This is the Rust mirror of `Navigation.derive` on the Lean side, and the
/// monotonicity theorem applies to it: a derived work never gains a use.
pub fn derive_rights(source: &Rights, wanted: &[Use]) -> Rights {
    let mut allowed: Vec<Use> = source
        .allowed_uses
        .iter()
        .copied()
        .filter(|u| wanted.contains(u))
        .collect();
    allowed.sort_by_key(|u| u.name());
    allowed.dedup();
    Rights {
        source: source.source.clone(),
        license: source.license,
        rights_holder: source.rights_holder.clone(),
        terms_url: source.terms_url.clone(),
        acquired: source.acquired.clone(),
        commercial_allowed: allowed.contains(&Use::Commercial),
        redistribution_allowed: allowed.contains(&Use::Redistribution),
        allowed_uses: allowed,
        attribution: source.attribution.clone(),
        notes: source.notes.clone(),
    }
}

/// Refuse an operation the entry's rights do not permit.
pub fn require(rights: &Rights, u: Use) -> Result<()> {
    if rights.permits(u) {
        Ok(())
    } else {
        Err(Error::Rights(format!(
            "the source is {} and permits {}; it does not permit {}",
            rights.license,
            rights
                .allowed_uses
                .iter()
                .map(|x| x.name())
                .collect::<Vec<_>>()
                .join(", "),
            u
        )))
    }
}

/* -------------------------------------------------------------------- pool */

pub const POOL_SCHEMA: &str = "media-pool/v1";

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct MediaFile {
    pub path: String,
    pub ext: String,
    pub bytes: u64,
    pub sha256: String,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Sidecars {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub info_json: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub thumbnail: Option<String>,
    #[serde(default)]
    pub subtitles: Vec<String>,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Chapter {
    pub start_seconds: f64,
    pub end_seconds: f64,
    pub title: String,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct PoolEntry {
    pub id: String,
    pub source: String,
    pub provider: String,
    pub title: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub uploader: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub duration_seconds: Option<f64>,
    pub rights: Rights,
    pub media: MediaFile,
    pub sidecars: Sidecars,
    #[serde(default)]
    pub chapters: Vec<Chapter>,
    pub created: String,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct PoolManifest {
    pub schema: String,
    pub entries: Vec<PoolEntry>,
}

impl PoolManifest {
    pub fn parse(json: &str) -> Result<Self> {
        let m: PoolManifest =
            serde_json::from_str(json).map_err(|e| Error::Shape(format!("pool: {e}")))?;
        if m.schema != POOL_SCHEMA {
            return Err(Error::Shape(format!(
                "pool schema is {} not {POOL_SCHEMA}",
                m.schema
            )));
        }
        Ok(m)
    }

    pub fn load(path: &Path) -> Result<Self> {
        let text = fs::read_to_string(path)
            .map_err(|e| Error::Io(format!("{}: {e}", path.display())))?;
        Self::parse(&text)
    }

    pub fn get(&self, id: &str) -> Option<&PoolEntry> {
        self.entries.iter().find(|e| e.id == id)
    }
}

/// One pool entry as pretty JSON, for `media-audio show --json`.
pub fn show_entry(entry: &PoolEntry) -> Result<String> {
    serde_json::to_string_pretty(entry).map_err(|e| Error::Shape(format!("entry: {e}")))
}

/* ---------------------------------------------------------------- analysis */

#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Technical {
    pub duration_seconds: f64,
    pub sample_rate: u32,
    pub channels: u32,
    pub codec: Option<String>,
    pub bit_rate: Option<u64>,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Loudness {
    pub integrated_lufs: Option<f64>,
    pub range_lu: Option<f64>,
    pub true_peak_dbfs: Option<f64>,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Tempo {
    pub bpm: Option<f64>,
    pub beat_count: u32,
    #[serde(default)]
    pub beats_seconds: Vec<f64>,
}

/// The `media-audio/v1` document `analyze` writes: the source's identity and
/// rights plus the facts derived from it. The facts are not the recording,
/// so this document is safe to keep; the media it points at is not.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct AudioAnalysis {
    pub schema: String,
    pub source_id: String,
    pub source_path: String,
    pub source_sha256: String,
    pub title: String,
    pub created: String,
    pub technical: Technical,
    pub loudness: Loudness,
    pub tempo: Tempo,
    #[serde(default)]
    pub onsets_seconds: Vec<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub key: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fingerprint: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub spectrogram: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub waveform: Option<String>,
    pub rights: Rights,
}

pub const ANALYSIS_SCHEMA: &str = "media-audio/v1";

/* -------------------------------------------------------------- run helpers */

fn run(program: &str, args: &[String]) -> Result<String> {
    let out = Command::new(program)
        .args(args)
        .output()
        .map_err(|e| Error::Io(format!("{program}: {e}")))?;
    if !out.status.success() {
        return Err(Error::Io(format!(
            "{program} exited {}: {}",
            out.status,
            String::from_utf8_lossy(&out.stderr).trim()
        )));
    }
    Ok(String::from_utf8_lossy(&out.stdout).into_owned())
}

/// Like `run`, but returns stderr too: ffmpeg prints its filters' reports
/// there.
fn run_verbose(program: &str, args: &[String]) -> Result<(String, String)> {
    let out = Command::new(program)
        .args(args)
        .output()
        .map_err(|e| Error::Io(format!("{program}: {e}")))?;
    if !out.status.success() {
        return Err(Error::Io(format!(
            "{program} exited {}: {}",
            out.status,
            String::from_utf8_lossy(&out.stderr).trim()
        )));
    }
    Ok((
        String::from_utf8_lossy(&out.stdout).into_owned(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    ))
}

/// Run a program and ignore its failure: an optional analyzer a platform may
/// not support should leave a field empty, not fail the analysis.
fn run_opt(program: &str, args: &[String]) -> Option<String> {
    run(program, args).ok()
}

/// Parse a list of seconds, one per line, tolerating comments and blanks.
pub fn parse_seconds(text: &str) -> Vec<f64> {
    text.lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .filter_map(|l| l.split_whitespace().next()?.parse::<f64>().ok())
        .collect()
}

/// The median of a list of numbers, or None when empty.
pub fn median(mut xs: Vec<f64>) -> Option<f64> {
    if xs.is_empty() {
        return None;
    }
    xs.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let n = xs.len();
    Some(if n % 2 == 1 {
        xs[n / 2]
    } else {
        (xs[n / 2 - 1] + xs[n / 2]) / 2.0
    })
}

/// Beats to a tempo: the median inter-beat interval inverted. A click track
/// yields one bpm; a rubato performance yields a rough one, which the raw
/// beat list beside it makes honest.
pub fn bpm_from_beats(beats: &[f64]) -> Option<f64> {
    let mut ibis: Vec<f64> = beats.windows(2).map(|w| w[1] - w[0]).filter(|d| *d > 0.0).collect();
    if ibis.is_empty() {
        // A single beat gives no interval; fall back to the beat count over
        // the last time, which is still a number the caller can question.
        return None;
    }
    ibis.retain(|d| *d < 5.0);
    let m = median(ibis)?;
    if m <= 0.0 {
        None
    } else {
        Some(60.0 / m)
    }
}

/// The ebur128 summary ffmpeg prints, parsed. Per-frame lines (they start
/// with `[`) are skipped; the summary lines are the ones with the labels.
pub fn parse_ebur128(stderr: &str) -> Loudness {
    let mut l = Loudness::default();
    for line in stderr.lines() {
        let t = line.trim();
        if t.starts_with('[') {
            continue;
        }
        if let Some(rest) = t.strip_prefix("I:") {
            l.integrated_lufs = first_float(rest);
        } else if let Some(rest) = t.strip_prefix("LRA:") {
            l.range_lu = first_float(rest);
        } else if let Some(rest) = t.strip_prefix("Peak:") {
            l.true_peak_dbfs = first_float(rest);
        }
    }
    l
}

fn first_float(s: &str) -> Option<f64> {
    for token in s.split_whitespace() {
        let cleaned = token.trim_end_matches(|c: char| c.is_ascii_alphabetic());
        if let Ok(v) = cleaned.parse::<f64>() {
            return Some(v);
        }
    }
    None
}

/* --------------------------------------------------------------------- args */

pub fn probe_args(path: &str) -> Vec<String> {
    vec![
        "-v".into(),
        "error".into(),
        "-print_format".into(),
        "json".into(),
        "-show_format".into(),
        "-show_streams".into(),
        path.into(),
    ]
}

pub fn loudness_args(path: &str) -> Vec<String> {
    vec![
        "-hide_banner".into(),
        "-nostats".into(),
        "-i".into(),
        path.into(),
        "-filter:a".into(),
        "ebur128=peak=true".into(),
        "-f".into(),
        "null".into(),
        "-".into(),
    ]
}

pub fn beat_args(path: &str) -> Vec<String> {
    vec!["-i".into(), path.into(), "-T".into(), "seconds".into()]
}

pub fn onset_args(path: &str) -> Vec<String> {
    vec!["-i".into(), path.into(), "-T".into(), "seconds".into()]
}

pub fn key_args(path: &str, notation: &str) -> Vec<String> {
    vec!["-n".into(), notation.into(), path.into()]
}

pub fn fpcalc_args(path: &str) -> Vec<String> {
    vec!["-json".into(), "-length".into(), "120".into(), path.into()]
}

pub fn spectrogram_args(path: &str, out: &str) -> Vec<String> {
    vec![
        "-y".into(),
        "-hide_banner".into(),
        "-loglevel".into(),
        "error".into(),
        "-i".into(),
        path.into(),
        "-lavfi".into(),
        "showspectrumpic=s=1024x512:legend=1".into(),
        out.into(),
    ]
}

pub fn waveform_args(path: &str, out: &str) -> Vec<String> {
    vec![
        "-y".into(),
        "-hide_banner".into(),
        "-loglevel".into(),
        "error".into(),
        "-i".into(),
        path.into(),
        "-lavfi".into(),
        "showwavespic=s=1024x256:colors=white".into(),
        out.into(),
    ]
}

pub fn demucs_args(input: &str, out_dir: &str, model: &str, stems: Option<&str>) -> Vec<String> {
    let mut args: Vec<String> = vec![input.into(), "-m".into(), model.into(), "-o".into(), out_dir.into()];
    if let Some(s) = stems {
        args.push("-s".into());
        args.push(s.into());
    }
    args
}

/// Rubber Band needs a WAV file; `edit` decodes to one first. `--tempo`
/// takes a multiple (2 is twice as fast) and `--pitch` semitones.
pub fn rubberband_args(input: &str, out: &str, tempo: Option<f64>, pitch: Option<f64>) -> Vec<String> {
    let mut args: Vec<String> = Vec::new();
    if let Some(t) = tempo {
        args.push(format!("--tempo={t}"));
    }
    if let Some(p) = pitch {
        args.push(format!("--pitch={p}"));
    }
    args.push(input.into());
    args.push(out.into());
    args
}

/// Decode (and optionally trim and gain) to WAV, the input Rubber Band wants.
pub fn decode_args(path: &str, out: &str, section: Option<(f64, f64)>, gain_db: Option<f64>) -> Vec<String> {
    let mut args: Vec<String> = vec!["-y".into(), "-hide_banner".into(), "-loglevel".into(), "error".into()];
    if let Some((s, _)) = section {
        args.push("-ss".into());
        args.push(format!("{s}"));
    }
    args.push("-i".into());
    args.push(path.into());
    if let Some((s, e)) = section {
        args.push("-to".into());
        args.push(format!("{}", e - s));
    }
    if let Some(g) = gain_db {
        args.push("-filter:a".into());
        args.push(format!("volume={g}dB"));
    }
    args.push("-ar".into());
    args.push("48000".into());
    args.push("-ac".into());
    args.push("2".into());
    args.push(out.into());
    args
}

pub fn encode_args(wav: &str, out: &str) -> Vec<String> {
    vec![
        "-y".into(),
        "-hide_banner".into(),
        "-loglevel".into(),
        "error".into(),
        "-i".into(),
        wav.into(),
        out.into(),
    ]
}

/* ------------------------------------------------------------------- steps */

pub fn probe(path: &Path) -> Result<Technical> {
    let (stdout, _) = run_verbose(FFPROBE, &probe_args(&path.display().to_string()))?;
    let v: serde_json::Value =
        serde_json::from_str(&stdout).map_err(|e| Error::Shape(format!("ffprobe: {e}")))?;
    let streams = v["streams"].as_array().cloned().unwrap_or_default();
    let audio = streams
        .iter()
        .find(|s| s["codec_type"].as_str() == Some("audio"))
        .ok_or_else(|| Error::Shape("no audio stream".into()))?;
    let fmt = &v["format"];
    let duration = fmt["duration"]
        .as_str()
        .and_then(|d| d.parse::<f64>().ok())
        .or_else(|| audio["duration"].as_str().and_then(|d| d.parse::<f64>().ok()))
        .unwrap_or(0.0);
    Ok(Technical {
        duration_seconds: duration,
        sample_rate: audio["sample_rate"]
            .as_str()
            .and_then(|s| s.parse().ok())
            .unwrap_or(0),
        channels: audio["channels"].as_u64().unwrap_or(0) as u32,
        codec: audio["codec_name"].as_str().map(str::to_string),
        bit_rate: fmt["bit_rate"].as_str().and_then(|s| s.parse().ok()),
    })
}

pub fn loudness(path: &Path) -> Result<Loudness> {
    let (_, stderr) = run_verbose(FFMPEG, &loudness_args(&path.display().to_string()))?;
    Ok(parse_ebur128(&stderr))
}

pub fn tempo(path: &Path) -> Option<Tempo> {
    let text = run_opt(AUBIOTRACK, &beat_args(&path.display().to_string()))?;
    let beats = parse_seconds(&text);
    Some(Tempo {
        bpm: bpm_from_beats(&beats),
        beat_count: beats.len() as u32,
        beats_seconds: beats,
    })
}

pub fn onsets(path: &Path) -> Vec<f64> {
    run_opt(AUBIOONSET, &onset_args(&path.display().to_string()))
        .map(|t| parse_seconds(&t))
        .unwrap_or_default()
}

pub fn key(path: &Path) -> Option<String> {
    let text = run_opt(KEYFINDER, &key_args(&path.display().to_string(), "standard"))?;
    let k = text.trim().lines().next_back()?.trim();
    if k.is_empty() {
        None
    } else {
        Some(k.to_string())
    }
}

pub fn fingerprint(path: &Path) -> Option<String> {
    let text = run_opt(FPCALC, &fpcalc_args(&path.display().to_string()))?;
    let v: serde_json::Value = serde_json::from_str(&text).ok()?;
    v["fingerprint"].as_str().map(str::to_string)
}

pub fn spectrogram(path: &Path, out: &Path) -> Result<()> {
    run_verbose(FFMPEG, &spectrogram_args(&path.display().to_string(), &out.display().to_string()))?;
    Ok(())
}

pub fn waveform(path: &Path, out: &Path) -> Result<()> {
    run_verbose(FFMPEG, &waveform_args(&path.display().to_string(), &out.display().to_string()))?;
    Ok(())
}

/* ----------------------------------------------------------------- analyze */

/// Analyze one pool entry. Needs the `analysis` use; writes
/// `<out>/<id>/analysis.json` and the spectrogram and waveform images beside
/// it, and returns the typed document.
pub fn analyze(manifest: &PoolManifest, id: &str, out_dir: &Path) -> Result<AudioAnalysis> {
    let entry = manifest
        .get(id)
        .ok_or_else(|| Error::Spec(format!("no pool entry {id}")))?;
    require(&entry.rights, Use::Analysis)?;
    let media = PathBuf::from(&entry.media.path);
    if !media.exists() {
        return Err(Error::Io(format!("{}: missing", media.display())));
    }
    let technical = probe(&media)?;
    let loudness = loudness(&media)?;

    let dir = out_dir.join(&entry.id);
    fs::create_dir_all(&dir).map_err(|e| Error::Io(format!("{}: {e}", dir.display())))?;
    // aubio reads WAV/FLAC/OGG through libsndfile and refuses a compressed
    // container, so decode one stereo WAV and run the analyzers over it.
    let wav = dir.join(format!("{}-analysis.wav", entry.id));
    let decoded = run(
        FFMPEG,
        &decode_args(
            &media.display().to_string(),
            &wav.display().to_string(),
            None,
            None,
        ),
    )
    .is_ok();
    let source = if decoded { wav.as_path() } else { media.as_path() };
    let tempo = tempo(source).unwrap_or_default();
    let onsets_seconds = onsets(source);
    let key = key(source);
    let fingerprint = fingerprint(source);

    let spectrogram_path = dir.join("spectrogram.png");
    let waveform_path = dir.join("waveform.png");
    let spectrogram = spectrogram(&media, &spectrogram_path)
        .ok()
        .map(|_| spectrogram_path.display().to_string());
    let waveform = waveform(&media, &waveform_path)
        .ok()
        .map(|_| waveform_path.display().to_string());
    if decoded {
        let _ = fs::remove_file(&wav);
    }

    let analysis = AudioAnalysis {
        schema: ANALYSIS_SCHEMA.to_string(),
        source_id: entry.id.clone(),
        source_path: entry.media.path.clone(),
        source_sha256: entry.media.sha256.clone(),
        title: entry.title.clone(),
        created: today_iso(),
        technical,
        loudness,
        tempo,
        onsets_seconds,
        key,
        fingerprint,
        spectrogram,
        waveform,
        rights: entry.rights.clone(),
    };
    let json = serde_json::to_string_pretty(&analysis)
        .map_err(|e| Error::Shape(format!("analysis: {e}")))?;
    fs::write(dir.join("analysis.json"), format!("{json}\n"))
        .map_err(|e| Error::Io(format!("{}: {e}", dir.display())))?;
    Ok(analysis)
}

/* ------------------------------------------------------------------- stems */

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct StemsResult {
    pub source_id: String,
    pub model: String,
    pub out_dir: String,
    pub files: Vec<String>,
    pub rights: Rights,
}

pub const DEMUCS_MODELS: &[&str] = &["htdemucs", "htdemucs_6s", "htdemucs_ft"];

/// Separate one pool entry into stems with the pinned `demucs-rs` and the
/// open HTDemucs v4 weights. Needs the `personal-derivative` use; the stems
/// are a derivative and are recorded as one.
pub fn stems(
    manifest: &PoolManifest,
    id: &str,
    model: &str,
    stems_list: Option<&str>,
    out_dir: &Path,
) -> Result<StemsResult> {
    let entry = manifest
        .get(id)
        .ok_or_else(|| Error::Spec(format!("no pool entry {id}")))?;
    require(&entry.rights, Use::PersonalDerivative)?;
    if !DEMUCS_MODELS.contains(&model) {
        return Err(Error::Spec(format!(
            "unknown model {model}: {}",
            DEMUCS_MODELS.join(", ")
        )));
    }
    let media = PathBuf::from(&entry.media.path);
    if !media.exists() {
        return Err(Error::Io(format!("{}: missing", media.display())));
    }
    let dir = out_dir.join(&entry.id).join("stems");
    fs::create_dir_all(&dir).map_err(|e| Error::Io(format!("{}: {e}", dir.display())))?;
    run(
        DEMUCS,
        &demucs_args(
            &media.display().to_string(),
            &dir.display().to_string(),
            model,
            stems_list,
        ),
    )?;
    let mut files: Vec<String> = fs::read_dir(&dir)
        .map_err(|e| Error::Io(format!("{}: {e}", dir.display())))?
        .flatten()
        .map(|e| e.path().display().to_string())
        .filter(|p| p.ends_with(".wav") || p.ends_with(".flac") || p.ends_with(".mp3"))
        .collect();
    files.sort();
    Ok(StemsResult {
        source_id: entry.id.clone(),
        model: model.to_string(),
        out_dir: dir.display().to_string(),
        files,
        rights: derive_rights(&entry.rights, &[Use::PersonalDerivative]),
    })
}

/* -------------------------------------------------------------------- edit */

/// One edit: a section, a tempo multiple, a pitch in semitones, and a gain
/// in dB. At least one must be named.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Edit {
    pub section: Option<(f64, f64)>,
    pub tempo: Option<f64>,
    pub pitch: Option<f64>,
    pub gain_db: Option<f64>,
}

impl Edit {
    pub fn is_empty(&self) -> bool {
        self.section.is_none() && self.tempo.is_none() && self.pitch.is_none() && self.gain_db.is_none()
    }
}

/// Apply an edit to one pool entry, decoding through ffmpeg, time/pitch
/// shifting with Rubber Band, and re-encoding to `out`. Needs the
/// `personal-derivative` use.
pub fn edit(manifest: &PoolManifest, id: &str, edit: &Edit, out: &Path) -> Result<PathBuf> {
    let entry = manifest
        .get(id)
        .ok_or_else(|| Error::Spec(format!("no pool entry {id}")))?;
    require(&entry.rights, Use::PersonalDerivative)?;
    if edit.is_empty() {
        return Err(Error::Spec("edit needs --section, --tempo, --pitch or --gain".into()));
    }
    let media = PathBuf::from(&entry.media.path);
    if !media.exists() {
        return Err(Error::Io(format!("{}: missing", media.display())));
    }
    let work = out
        .parent()
        .map(Path::to_path_buf)
        .unwrap_or_else(|| PathBuf::from("."));
    fs::create_dir_all(&work).map_err(|e| Error::Io(format!("{}: {e}", work.display())))?;
    let decoded = work.join(format!("{}-decoded.wav", entry.id));
    run(
        FFMPEG,
        &decode_args(
            &media.display().to_string(),
            &decoded.display().to_string(),
            edit.section,
            edit.gain_db,
        ),
    )?;
    let shifted = if edit.tempo.is_some() || edit.pitch.is_some() {
        let shifted_path = work.join(format!("{}-shifted.wav", entry.id));
        run(
            RUBBERBAND,
            &rubberband_args(
                &decoded.display().to_string(),
                &shifted_path.display().to_string(),
                edit.tempo,
                edit.pitch,
            ),
        )?;
        Some(shifted_path)
    } else {
        None
    };
    let source = shifted.as_deref().unwrap_or(&decoded);
    run(FFMPEG, &encode_args(&source.display().to_string(), &out.display().to_string()))?;
    let _ = fs::remove_file(&decoded);
    if let Some(s) = &shifted {
        let _ = fs::remove_file(s);
    }
    Ok(out.to_path_buf())
}

/* -------------------------------------------------------------------- date */

pub fn today_iso() -> String {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0);
    let (y, m, d) = civil_from_days(secs.div_euclid(86_400));
    format!("{y:04}-{m:02}-{d:02}")
}

fn civil_from_days(days: i64) -> (i64, u32, u32) {
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (if m <= 2 { y + 1 } else { y }, m, d)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn manifest_json() -> String {
        r#"{
          "schema": "media-pool/v1",
          "entries": [{
            "id": "unethical",
            "source": "https://www.youtube.com/watch?v=UNETHICAL",
            "provider": "youtube",
            "title": "Fouzia - UNETHICAL",
            "uploader": "Fouzia",
            "durationSeconds": 180.0,
            "rights": {
              "source": "https://www.youtube.com/watch?v=UNETHICAL",
              "license": "all-rights-reserved",
              "rightsHolder": "Fouzia",
              "acquired": "2026-12-23",
              "allowedUses": ["analysis", "personal-derivative"],
              "commercialAllowed": false,
              "redistributionAllowed": false
            },
            "media": { "path": "out/pool/fouzia-unethical.m4a", "ext": "m4a", "bytes": 5000000, "sha256": "aa" },
            "sidecars": { "infoJson": null, "thumbnail": null, "subtitles": [] },
            "chapters": [],
            "created": "2026-12-23"
          }]
        }"#
        .to_string()
    }

    #[test]
    fn pool_fixture_parses_and_gates_rights() {
        let m = PoolManifest::parse(&manifest_json()).unwrap();
        let e = m.get("unethical").unwrap();
        assert_eq!(e.rights.license, License::AllRightsReserved);
        assert!(require(&e.rights, Use::Analysis).is_ok());
        assert!(require(&e.rights, Use::PersonalDerivative).is_ok());
        assert!(require(&e.rights, Use::Commercial).is_err());
        assert!(require(&e.rights, Use::Redistribution).is_err());
        assert!(PoolManifest::parse("{\"schema\":\"other\"}").is_err());
    }

    #[test]
    fn derived_rights_never_add_a_use() {
        let m = PoolManifest::parse(&manifest_json()).unwrap();
        let source = &m.get("unethical").unwrap().rights;
        // Asking for commercial cannot grant it: the source does not have it.
        let d = derive_rights(source, &[Use::PersonalDerivative, Use::Commercial]);
        assert_eq!(d.allowed_uses, vec![Use::PersonalDerivative]);
        assert!(!d.commercial_allowed);
        assert!(!d.redistribution_allowed);
        assert!(d.validate().is_ok());
        // The narrowed rights are always a subset of the source's.
        for u in &d.allowed_uses {
            assert!(source.allowed_uses.contains(u));
        }
    }

    #[test]
    fn ebur128_summary_is_parsed_and_frame_lines_ignored() {
        let stderr = "\
[Parsed_ebur128_0 @ 0x1] t: 0.1 M: -20.0 S:-20.0 I: -99.9 LUFS LRA: 0.0 LU
[Parsed_ebur128_0 @ 0x1] t: 0.2 M: -18.0 S:-18.0 I: -88.8 LUFS LRA: 0.0 LU

  Integrated loudness:
    I:         -14.3 LUFS
    Threshold: -24.6 LUFS

  Loudness range:
    LRA:         5.2 LU
    Threshold: -35.1 LUFS

  True peak:
    Peak:       -1.0 dBFS
";
        let l = parse_ebur128(stderr);
        assert_eq!(l.integrated_lufs, Some(-14.3));
        assert_eq!(l.range_lu, Some(5.2));
        assert_eq!(l.true_peak_dbfs, Some(-1.0));
    }

    #[test]
    fn beats_become_a_tempo() {
        // 0.5 s between beats is 120 bpm.
        let beats: Vec<f64> = (0..9).map(|i| i as f64 * 0.5).collect();
        assert_eq!(bpm_from_beats(&beats).map(|b| (b * 10.0).round() / 10.0), Some(120.0));
        assert_eq!(bpm_from_beats(&[]), None);
        assert_eq!(bpm_from_beats(&[1.0]), None);
        assert_eq!(median(vec![3.0, 1.0, 2.0]), Some(2.0));
        assert_eq!(median(vec![4.0, 1.0, 3.0, 2.0]), Some(2.5));
    }

    #[test]
    fn arguments_are_typed_and_never_shell() {
        let d = demucs_args("in.m4a", "out/stems", "htdemucs", Some("vocals,drums"));
        assert_eq!(d[0], "in.m4a");
        assert!(d.contains(&"-m".to_string()));
        assert!(d.contains(&"htdemucs".to_string()));
        assert!(d.contains(&"vocals,drums".to_string()));
        let rb = rubberband_args("a.wav", "b.wav", Some(2.0), Some(-3.0));
        assert!(rb.contains(&"--tempo=2".to_string()));
        assert!(rb.contains(&"--pitch=-3".to_string()));
        assert_eq!(rb.last().unwrap(), "b.wav");
        let dec = decode_args("in.m4a", "x.wav", Some((10.0, 40.0)), Some(-2.0));
        assert!(dec.contains(&"-ss".to_string()));
        assert!(dec.contains(&"10".to_string()));
        assert!(dec.contains(&"30".to_string()));
        assert!(dec.contains(&"volume=-2dB".to_string()));
        let sp = spectrogram_args("in.m4a", "s.png");
        assert!(sp.iter().any(|a| a.starts_with("showspectrumpic")));
    }

    #[test]
    fn parse_seconds_tolerates_aubio_output() {
        assert_eq!(parse_seconds("0.500\n1.000\n\n# c\n1.500\n"), vec![0.5, 1.0, 1.5]);
    }

    #[test]
    fn analyze_runs_the_pinned_ffmpeg_on_a_synthetic_tone() {
        let dir = std::env::temp_dir().join(format!("media-audio-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let tone = dir.join("tone.wav");
        // A 3 s 440 Hz stereo tone at 48 kHz, generated by the pinned ffmpeg.
        run_verbose(
            FFMPEG,
            &[
                "-y".into(),
                "-hide_banner".into(),
                "-loglevel".into(),
                "error".into(),
                "-f".into(),
                "lavfi".into(),
                "-i".into(),
                "sine=frequency=440:sample_rate=48000:duration=3".into(),
                "-ac".into(),
                "2".into(),
                tone.display().to_string(),
            ],
        )
        .unwrap();

        let entry = PoolEntry {
            id: "tone".into(),
            source: "file://tone".into(),
            provider: "local".into(),
            title: "synthetic tone".into(),
            uploader: None,
            duration_seconds: Some(3.0),
            rights: Rights {
                source: "file://tone".into(),
                license: License::Cc0,
                rights_holder: None,
                terms_url: None,
                acquired: "2026-12-23".into(),
                allowed_uses: vec![Use::Analysis],
                commercial_allowed: false,
                redistribution_allowed: false,
                attribution: None,
                notes: None,
            },
            media: MediaFile {
                path: tone.display().to_string(),
                ext: "wav".into(),
                bytes: fs::metadata(&tone).unwrap().len(),
                sha256: "test".into(),
            },
            sidecars: Sidecars::default(),
            chapters: vec![],
            created: "2026-12-23".into(),
        };
        let manifest = PoolManifest {
            schema: POOL_SCHEMA.to_string(),
            entries: vec![entry],
        };
        let a = analyze(&manifest, "tone", &dir).unwrap();
        assert_eq!(a.schema, ANALYSIS_SCHEMA);
        assert!((a.technical.duration_seconds - 3.0).abs() < 0.2, "{:?}", a.technical);
        assert_eq!(a.technical.sample_rate, 48000);
        assert_eq!(a.technical.channels, 2);
        assert!(a.loudness.integrated_lufs.is_some(), "{:?}", a.loudness);
        assert!(dir.join("tone").join("analysis.json").exists());
        assert!(dir.join("tone").join("spectrogram.png").exists());
        assert!(dir.join("tone").join("waveform.png").exists());

        // A rights-less entry is refused before any tool runs.
        let mut denied = manifest.clone();
        denied.entries[0].rights.allowed_uses = vec![Use::Commercial];
        denied.entries[0].rights.commercial_allowed = true;
        assert!(analyze(&denied, "tone", &dir).is_err());

        let _ = fs::remove_dir_all(&dir);
    }
}
