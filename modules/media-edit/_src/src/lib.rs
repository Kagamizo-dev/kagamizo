//! A CapCut-shaped, non-destructive timeline editor (modules/media-edit).
//!
//! The project JSON is the source of truth: tracks in declared order, clips
//! with source in/out, speed, volume, opacity, fit, offset, fade, colour,
//! text and timing. Editing commands mutate a clone, validate it and save it
//! atomically. Rendering compiles the document into one ffmpeg
//! filter_complex_script: video tracks are composited in order over a colour
//! canvas, text is drawn with the pinned DejaVu font, every video/audio clip's
//! audio is mixed, and the output is H.264/AAC.
//!
//! Times are whole milliseconds everywhere, matching media's catalog and
//! media-pipeline's plans. The crate's tests render a synthetic multi-track
//! project with ffmpeg and probe the result; no model or network is touched.

use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

pub const FFMPEG: &str = env!("FFMPEG");
pub const FFPROBE: &str = env!("FFPROBE");
pub const DEJAVU: &str = env!("DEJAVU");
pub const XDG_OPEN: &str = env!("XDG_OPEN");
pub const SCHEMA: &str = "media-edit/v1";

pub fn default_out_dir() -> &'static str {
    env!("MEDIA_EDIT_OUT_DIR")
}
pub fn default_quality() -> &'static str {
    env!("MEDIA_EDIT_DEFAULT_QUALITY")
}

/// Show a finished render or source in the desktop session, detached. The
/// opener is the pinned xdg-open unless MEDIA_EDIT_OPEN names another
/// executable, so a headless host can override it deliberately.
pub fn open_path(path: &Path) -> Result<()> {
    if !path.exists() {
        return Err(Error::Io(format!("no such file: {}", path.display())));
    }
    let program = std::env::var("MEDIA_EDIT_OPEN").unwrap_or_else(|_| XDG_OPEN.to_string());
    let child = Command::new(&program)
        .arg(path)
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .map_err(|e| Error::Io(format!("{program}: {e}")))?;
    std::mem::forget(child);
    Ok(())
}

/* ------------------------------------------------------------------ errors */

#[derive(Debug)]
pub enum Error {
    Io(String),
    Shape(String),
    Spec(String),
    Project(String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Io(m) => write!(f, "{m}"),
            Error::Shape(m) => write!(f, "unexpected JSON shape: {m}"),
            Error::Spec(m) => write!(f, "{m}"),
            Error::Project(m) => write!(f, "invalid project: {m}"),
        }
    }
}

impl std::error::Error for Error {}

pub type Result<T> = std::result::Result<T, Error>;

/* ------------------------------------------------------------------- time */

/// Parse a duration: `500ms`, `5s`, `1.5s`, `1m`, or a bare number in
/// milliseconds. Rejects negatives and non-finite values.
pub fn parse_time_ms(s: &str) -> Result<u64> {
    let s = s.trim();
    if s.is_empty() {
        return Err(Error::Spec("empty time".into()));
    }
    let parsed = if let Some(v) = s.strip_suffix("ms") {
        v.trim().parse::<u64>().map_err(|_| Error::Spec(format!("bad time: {s}")))?
    } else if let Some(v) = s.strip_suffix('s') {
        let secs: f64 = v.trim().parse().map_err(|_| Error::Spec(format!("bad time: {s}")))?;
        if !secs.is_finite() || secs < 0.0 {
            return Err(Error::Spec(format!("bad time: {s}")));
        }
        (secs * 1000.0).round() as u64
    } else if let Some(v) = s.strip_suffix('m') {
        let mins: f64 = v.trim().parse().map_err(|_| Error::Spec(format!("bad time: {s}")))?;
        if !mins.is_finite() || mins < 0.0 {
            return Err(Error::Spec(format!("bad time: {s}")));
        }
        (mins * 60_000.0).round() as u64
    } else {
        s.parse::<u64>().map_err(|_| Error::Spec(format!("bad time (use ms/s/m): {s}")))?
    };
    Ok(parsed)
}

pub fn format_time(ms: u64) -> String {
    if ms % 1000 == 0 {
        format!("{}s", ms / 1000)
    } else {
        format!("{:.3}s", ms as f64 / 1000.0)
    }
}

fn sec(ms: u64) -> String {
    format!("{:.6}", ms as f64 / 1000.0)
}

/* ------------------------------------------------------------------ model */

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct Project {
    pub schema: String,
    pub width: u32,
    pub height: u32,
    pub fps: u32,
    pub duration_ms: u64,
    #[serde(default = "default_background")]
    pub background: String,
    #[serde(default)]
    pub tracks: Vec<Track>,
}

fn default_background() -> String {
    "#000000".into()
}

fn one() -> f64 {
    1.0
}

fn default_font_size() -> u32 {
    64
}

fn default_color() -> String {
    "#ffffff".into()
}

fn default_text_x() -> f64 {
    0.5
}

fn default_text_y() -> f64 {
    0.8
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TrackKind {
    Video,
    Audio,
    Text,
}

impl fmt::Display for TrackKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TrackKind::Video => write!(f, "video"),
            TrackKind::Audio => write!(f, "audio"),
            TrackKind::Text => write!(f, "text"),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct Track {
    pub id: String,
    pub kind: TrackKind,
    #[serde(default)]
    pub clips: Vec<Clip>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Fit {
    Contain,
    Cover,
    Stretch,
}

impl Default for Fit {
    fn default() -> Self {
        Fit::Cover
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct Clip {
    pub id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    pub start_ms: u64,
    pub duration_ms: u64,
    #[serde(default)]
    pub source_start_ms: u64,
    #[serde(default = "one")]
    pub speed: f64,
    #[serde(default = "one")]
    pub volume: f64,
    #[serde(default = "one")]
    pub opacity: f64,
    #[serde(default)]
    pub fit: Fit,
    #[serde(default = "one")]
    pub scale: f64,
    #[serde(default)]
    pub offset_x: i32,
    #[serde(default)]
    pub offset_y: i32,
    #[serde(default)]
    pub fade_in_ms: u64,
    #[serde(default)]
    pub fade_out_ms: u64,
    #[serde(default)]
    pub brightness: f64,
    #[serde(default = "one")]
    pub contrast: f64,
    #[serde(default = "one")]
    pub saturation: f64,
    #[serde(default)]
    pub hue_deg: f64,
    #[serde(default)]
    pub blur: f64,
    #[serde(default = "default_font_size")]
    pub font_size: u32,
    #[serde(default = "default_color")]
    pub color: String,
    #[serde(default)]
    pub boxed: bool,
    #[serde(default = "default_text_x")]
    pub text_x: f64,
    #[serde(default = "default_text_y")]
    pub text_y: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub font: Option<String>,
}

impl Default for Clip {
    fn default() -> Self {
        Clip {
            id: String::new(),
            source: None,
            text: None,
            start_ms: 0,
            duration_ms: 1000,
            source_start_ms: 0,
            speed: 1.0,
            volume: 1.0,
            opacity: 1.0,
            fit: Fit::Cover,
            scale: 1.0,
            offset_x: 0,
            offset_y: 0,
            fade_in_ms: 0,
            fade_out_ms: 0,
            brightness: 0.0,
            contrast: 1.0,
            saturation: 1.0,
            hue_deg: 0.0,
            blur: 0.0,
            font_size: 64,
            color: "#ffffff".into(),
            boxed: false,
            text_x: 0.5,
            text_y: 0.8,
            font: None,
        }
    }
}

impl Clip {
    pub fn end_ms(&self) -> u64 {
        self.start_ms.saturating_add(self.duration_ms)
    }
    /// How many milliseconds of source this clip consumes after speed.
    pub fn consumed_ms(&self) -> u64 {
        (self.duration_ms as f64 * self.speed).round() as u64
    }
}

pub fn new_project(width: u32, height: u32, fps: u32, duration_ms: u64, background: &str) -> Project {
    Project {
        schema: SCHEMA.into(),
        width,
        height,
        fps,
        duration_ms,
        background: background.into(),
        tracks: Vec::new(),
    }
}

fn is_hex_color(s: &str) -> bool {
    s.len() == 7 && s.starts_with('#') && s[1..].chars().all(|c| c.is_ascii_hexdigit())
}

fn finite_between(v: f64, lo: f64, hi: f64) -> bool {
    v.is_finite() && v >= lo && v <= hi
}

/// The non-destructive document's invariant: every track and clip is within
/// the canvas/time contract, kinds match their media, and a track never has
/// overlapping clips.
pub fn validate(p: &Project) -> Result<()> {
    let bad = |m: String| Error::Project(m);
    if p.schema != SCHEMA {
        return Err(bad(format!("schema {} is not {SCHEMA}", p.schema)));
    }
    if p.width == 0 || p.height == 0 || p.width % 2 != 0 || p.height % 2 != 0 {
        return Err(bad("width and height must be positive and even".into()));
    }
    if !(1..=120).contains(&p.fps) {
        return Err(bad("fps must be between 1 and 120".into()));
    }
    if p.duration_ms == 0 {
        return Err(bad("durationMs must be positive".into()));
    }
    if !is_hex_color(&p.background) {
        return Err(bad(format!("background {} is not #rrggbb", p.background)));
    }
    let mut track_ids = BTreeSet::new();
    let mut clip_ids = BTreeSet::new();
    for t in &p.tracks {
        if t.id.trim().is_empty() {
            return Err(bad("track id is empty".into()));
        }
        if !track_ids.insert(t.id.clone()) {
            return Err(bad(format!("duplicate track id {}", t.id)));
        }
        let mut ordered: Vec<&Clip> = t.clips.iter().collect();
        ordered.sort_by_key(|c| c.start_ms);
        let mut prev_end = 0u64;
        for c in ordered {
            if c.id.trim().is_empty() {
                return Err(bad(format!("track {} has a clip with empty id", t.id)));
            }
            if !clip_ids.insert(c.id.clone()) {
                return Err(bad(format!("duplicate clip id {}", c.id)));
            }
            if c.duration_ms == 0 {
                return Err(bad(format!("clip {} has zero duration", c.id)));
            }
            if c.end_ms() > p.duration_ms {
                return Err(bad(format!(
                    "clip {} ends at {}ms, past project duration {}ms",
                    c.id,
                    c.end_ms(),
                    p.duration_ms
                )));
            }
            if c.start_ms < prev_end {
                return Err(bad(format!(
                    "clip {} starts at {}ms, overlapping the previous clip ending at {}ms on track {}",
                    c.id, c.start_ms, prev_end, t.id
                )));
            }
            prev_end = c.end_ms();
            match t.kind {
                TrackKind::Video | TrackKind::Audio => {
                    if c.source.as_deref().map(str::trim).unwrap_or("").is_empty() {
                        return Err(bad(format!(
                            "clip {} on {} track {} needs a source",
                            c.id, t.kind, t.id
                        )));
                    }
                }
                TrackKind::Text => {
                    if c.text.as_deref().map(str::trim).unwrap_or("").is_empty() {
                        return Err(bad(format!(
                            "clip {} on text track {} needs text",
                            c.id, t.id
                        )));
                    }
                }
            }
            if !finite_between(c.speed, 0.1, 8.0) {
                return Err(bad(format!("clip {} speed must be 0.1..8", c.id)));
            }
            if !finite_between(c.volume, 0.0, 2.0) {
                return Err(bad(format!("clip {} volume must be 0..2", c.id)));
            }
            if !finite_between(c.opacity, 0.0, 1.0) {
                return Err(bad(format!("clip {} opacity must be 0..1", c.id)));
            }
            if !finite_between(c.scale, 0.05, 8.0) {
                return Err(bad(format!("clip {} scale must be 0.05..8", c.id)));
            }
            if c.fade_in_ms > c.duration_ms || c.fade_out_ms > c.duration_ms {
                return Err(bad(format!(
                    "clip {} fades cannot exceed its duration",
                    c.id
                )));
            }
            if c.fade_in_ms + c.fade_out_ms > c.duration_ms {
                return Err(bad(format!(
                    "clip {} fade in + fade out exceed its duration",
                    c.id
                )));
            }
            if !finite_between(c.brightness, -1.0, 1.0) {
                return Err(bad(format!("clip {} brightness must be -1..1", c.id)));
            }
            if !finite_between(c.contrast, 0.0, 3.0) {
                return Err(bad(format!("clip {} contrast must be 0..3", c.id)));
            }
            if !finite_between(c.saturation, 0.0, 3.0) {
                return Err(bad(format!("clip {} saturation must be 0..3", c.id)));
            }
            if !c.hue_deg.is_finite() || !(hue_deg_norm(c.hue_deg) >= 0.0) {
                return Err(bad(format!("clip {} hue must be finite", c.id)));
            }
            if !finite_between(c.blur, 0.0, 50.0) {
                return Err(bad(format!("clip {} blur must be 0..50", c.id)));
            }
            if !finite_between(c.text_x, 0.0, 1.0) || !finite_between(c.text_y, 0.0, 1.0) {
                return Err(bad(format!("clip {} text x/y must be 0..1", c.id)));
            }
            if c.font_size == 0 || c.font_size > 500 {
                return Err(bad(format!("clip {} fontSize must be 1..500", c.id)));
            }
            if !is_hex_color(&c.color) {
                return Err(bad(format!("clip {} color {} is not #rrggbb", c.id, c.color)));
            }
        }
    }
    Ok(())
}

fn hue_deg_norm(deg: f64) -> f64 {
    let mut h = deg % 360.0;
    if h < 0.0 {
        h += 360.0;
    }
    h
}

fn next_clip_id(p: &Project, base: &str) -> String {
    let existing: BTreeSet<&str> = p
        .tracks
        .iter()
        .flat_map(|t| t.clips.iter().map(|c| c.id.as_str()))
        .collect();
    if !existing.contains(base) {
        return base.to_string();
    }
    for n in 2..100_000 {
        let id = format!("{base}-{n}");
        if !existing.contains(id.as_str()) {
            return id;
        }
    }
    format!("{base}-{}", std::process::id())
}

fn ensure_track(p: &mut Project, id: &str, kind: TrackKind) -> Result<usize> {
    if let Some(i) = p.tracks.iter().position(|t| t.id == id) {
        if p.tracks[i].kind != kind {
            return Err(Error::Spec(format!(
                "track {id} is {}, not {kind}",
                p.tracks[i].kind
            )));
        }
        return Ok(i);
    }
    p.tracks.push(Track {
        id: id.to_string(),
        kind,
        clips: Vec::new(),
    });
    Ok(p.tracks.len() - 1)
}

fn sort_clips(t: &mut Track) {
    t.clips.sort_by_key(|c| c.start_ms);
}

fn commit(project: &mut Project, next: Project) -> Result<()> {
    validate(&next)?;
    *project = next;
    Ok(())
}

pub fn add_clip(project: &mut Project, track_id: &str, kind: TrackKind, mut clip: Clip) -> Result<String> {
    let mut next = project.clone();
    if clip.id.trim().is_empty() {
        clip.id = next_clip_id(&next, "clip-1");
    }
    if clip.end_ms() > next.duration_ms {
        next.duration_ms = clip.end_ms();
    }
    let ti = ensure_track(&mut next, track_id, kind)?;
    next.tracks[ti].clips.push(clip.clone());
    sort_clips(&mut next.tracks[ti]);
    commit(project, next)?;
    Ok(clip.id)
}

fn find_clip_mut<'a>(project: &'a mut Project, track_id: &str, clip_id: &str) -> Result<(&'a mut Project, usize, usize)> {
    let ti = project
        .tracks
        .iter()
        .position(|t| t.id == track_id)
        .ok_or_else(|| Error::Spec(format!("no track {track_id}")))?;
    let ci = project.tracks[ti]
        .clips
        .iter()
        .position(|c| c.id == clip_id)
        .ok_or_else(|| Error::Spec(format!("no clip {clip_id} on track {track_id}")))?;
    Ok((project, ti, ci))
}

pub fn remove_clip(project: &mut Project, track_id: &str, clip_id: &str) -> Result<()> {
    let mut next = project.clone();
    let (p, ti, ci) = find_clip_mut(&mut next, track_id, clip_id)?;
    p.tracks[ti].clips.remove(ci);
    commit(project, next)
}

pub fn move_clip(project: &mut Project, track_id: &str, clip_id: &str, to_ms: u64) -> Result<()> {
    let mut next = project.clone();
    let (p, ti, ci) = find_clip_mut(&mut next, track_id, clip_id)?;
    let end = to_ms.saturating_add(p.tracks[ti].clips[ci].duration_ms);
    if end > p.duration_ms {
        p.duration_ms = end;
    }
    p.tracks[ti].clips[ci].start_ms = to_ms;
    sort_clips(&mut p.tracks[ti]);
    commit(project, next)
}

pub fn trim_clip(
    project: &mut Project,
    track_id: &str,
    clip_id: &str,
    start_ms: Option<u64>,
    duration_ms: Option<u64>,
    source_in_ms: Option<u64>,
) -> Result<()> {
    let mut next = project.clone();
    let (p, ti, ci) = find_clip_mut(&mut next, track_id, clip_id)?;
    if let Some(v) = start_ms {
        p.tracks[ti].clips[ci].start_ms = v;
    }
    if let Some(v) = duration_ms {
        p.tracks[ti].clips[ci].duration_ms = v;
    }
    if let Some(v) = source_in_ms {
        p.tracks[ti].clips[ci].source_start_ms = v;
    }
    let end = p.tracks[ti].clips[ci].end_ms();
    if end > p.duration_ms {
        p.duration_ms = end;
    }
    sort_clips(&mut p.tracks[ti]);
    commit(project, next)
}

pub fn speed_clip(project: &mut Project, track_id: &str, clip_id: &str, rate: f64) -> Result<()> {
    if !finite_between(rate, 0.1, 8.0) {
        return Err(Error::Spec("rate must be finite and 0.1..8".into()));
    }
    let mut next = project.clone();
    let (p, ti, ci) = find_clip_mut(&mut next, track_id, clip_id)?;
    let c = &mut p.tracks[ti].clips[ci];
    let consumed = c.duration_ms as f64 * c.speed;
    let new_duration = (consumed / rate).round().max(1.0) as u64;
    let new_end = c.start_ms + new_duration;
    c.speed = rate;
    c.duration_ms = new_duration;
    if new_end > p.duration_ms {
        p.duration_ms = new_end;
    }
    commit(project, next)
}

pub fn split_clip(project: &mut Project, track_id: &str, clip_id: &str, at_ms: u64) -> Result<String> {
    let mut next = project.clone();
    let ti = next
        .tracks
        .iter()
        .position(|t| t.id == track_id)
        .ok_or_else(|| Error::Spec(format!("no track {track_id}")))?;
    let ci = next.tracks[ti]
        .clips
        .iter()
        .position(|c| c.id == clip_id)
        .ok_or_else(|| Error::Spec(format!("no clip {clip_id} on track {track_id}")))?;
    let original = next.tracks[ti].clips[ci].clone();
    if at_ms <= original.start_ms || at_ms >= original.end_ms() {
        return Err(Error::Spec(format!(
            "split point {at_ms}ms is not inside clip {} ({}..{}ms)",
            original.id,
            original.start_ms,
            original.end_ms()
        )));
    }
    let offset = at_ms - original.start_ms;
    let first_dur = offset;
    let second_dur = original.end_ms() - at_ms;
    let second_start_source = original.source_start_ms
        + (offset as f64 * original.speed).round() as u64;
    let second_id = next_clip_id(&next, &format!("{}-b", original.id));
    let mut first = original.clone();
    first.duration_ms = first_dur;
    let mut second = original;
    second.id = second_id.clone();
    second.start_ms = at_ms;
    second.duration_ms = second_dur;
    second.source_start_ms = second_start_source;
    if second.end_ms() > next.duration_ms {
        next.duration_ms = second.end_ms();
    }
    next.tracks[ti].clips[ci] = first;
    next.tracks[ti].clips.push(second);
    sort_clips(&mut next.tracks[ti]);
    commit(project, next)?;
    Ok(second_id)
}

pub fn describe(project: &Project) -> String {
    let mut out = format!(
        "{}  {}x{} @ {}fps  duration {}  background {}\n",
        project.schema,
        project.width,
        project.height,
        project.fps,
        format_time(project.duration_ms),
        project.background
    );
    for t in &project.tracks {
        if t.clips.is_empty() {
            out.push_str(&format!("  track {:<10} {:<5} (empty)\n", t.id, t.kind));
            continue;
        }
        for c in &t.clips {
            let label = if t.kind == TrackKind::Text {
                c.text.clone().unwrap_or_default()
            } else {
                c.source.clone().unwrap_or_default()
            };
            out.push_str(&format!(
                "  track {:<10} {:<5} clip {:<20} {}..{}",
                t.id,
                t.kind,
                c.id,
                format_time(c.start_ms),
                format_time(c.end_ms())
            ));
            if t.kind == TrackKind::Text {
                out.push_str(&format!("  text={:?} size={} at=({:.2},{:.2})", label, c.font_size, c.text_x, c.text_y));
            } else {
                out.push_str(&format!(
                    "  src={} in={} speed={:.2} vol={:.2}",
                    label,
                    format_time(c.source_start_ms),
                    c.speed,
                    c.volume
                ));
            }
            if c.fade_in_ms > 0 || c.fade_out_ms > 0 {
                out.push_str(&format!(" fade={}/{}", format_time(c.fade_in_ms), format_time(c.fade_out_ms)));
            }
            if t.kind == TrackKind::Video {
                out.push_str(&format!(" fit={:?} scale={:.2} off=({},{})", c.fit, c.scale, c.offset_x, c.offset_y));
            }
            out.push('\n');
        }
    }
    out
}

/* ------------------------------------------------------------------ probe */

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MediaInfo {
    pub duration_ms: u64,
    pub has_video: bool,
    pub has_audio: bool,
}

pub fn probe_media(path: &str) -> Result<MediaInfo> {
    let out = Command::new(FFPROBE)
        .args([
            "-v",
            "error",
            "-print_format",
            "json",
            "-show_format",
            "-show_streams",
            path,
        ])
        .output()
        .map_err(|e| Error::Io(format!("ffprobe: {e}")))?;
    if !out.status.success() {
        return Err(Error::Io(format!(
            "ffprobe {path}: {}",
            String::from_utf8_lossy(&out.stderr).trim()
        )));
    }
    let v: serde_json::Value = serde_json::from_slice(&out.stdout)
        .map_err(|e| Error::Shape(format!("ffprobe json: {e}")))?;
    let duration_s = v["format"]["duration"]
        .as_str()
        .and_then(|s| s.parse::<f64>().ok())
        .ok_or_else(|| Error::Shape(format!("{path}: no duration in ffprobe")))?;
    let mut has_video = false;
    let mut has_audio = false;
    for s in v["streams"].as_array().into_iter().flatten() {
        match s["codec_type"].as_str() {
            Some("video") => has_video = true,
            Some("audio") => has_audio = true,
            _ => {}
        }
    }
    Ok(MediaInfo {
        duration_ms: (duration_s * 1000.0).round() as u64,
        has_video,
        has_audio,
    })
}

/* ----------------------------------------------------------------- render */

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Quality {
    Draft,
    Standard,
    High,
}

impl Quality {
    pub fn parse(s: &str) -> Result<Quality> {
        match s {
            "draft" => Ok(Quality::Draft),
            "standard" => Ok(Quality::Standard),
            "high" => Ok(Quality::High),
            other => Err(Error::Spec(format!(
                "unknown quality {other}; expected draft|standard|high"
            ))),
        }
    }
    fn crf(self) -> &'static str {
        match self {
            Quality::Draft => "28",
            Quality::Standard => "23",
            Quality::High => "18",
        }
    }
    fn preset(self) -> &'static str {
        match self {
            Quality::Draft => "veryfast",
            Quality::Standard => "medium",
            Quality::High => "slow",
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct RenderSummary {
    pub file: PathBuf,
    pub duration_ms: u64,
    pub video_clips: usize,
    pub audio_clips: usize,
    pub text_clips: usize,
}

struct InputSpec {
    path: String,
    start_ms: u64,
    duration_ms: u64,
}

#[derive(Clone)]
struct InputUse {
    index: usize,
    has_audio: bool,
}

fn escape_filter(s: &str) -> String {
    let mut out = String::new();
    for c in s.chars() {
        match c {
            '\\' | ':' | '\'' => {
                out.push('\\');
                out.push(c);
            }
            _ => out.push(c),
        }
    }
    out
}

fn hex_to_ffmpeg(color: &str) -> String {
    format!("0x{}", color.trim_start_matches('#'))
}

fn atempo_chain(speed: f64) -> String {
    if (speed - 1.0).abs() < 1e-9 {
        return String::new();
    }
    let mut parts = Vec::new();
    let mut remaining = speed;
    while remaining < 0.5 {
        parts.push("0.5".to_string());
        remaining /= 0.5;
    }
    while remaining > 2.0 {
        parts.push("2.0".to_string());
        remaining /= 2.0;
    }
    parts.push(format!("{remaining:.6}"));
    parts
        .iter()
        .map(|p| format!("atempo={p}"))
        .collect::<Vec<_>>()
        .join(",")
        + ","
}

pub fn render(project: &Project, out: &Path, quality: Quality) -> Result<RenderSummary> {
    validate(project)?;
    let out = if out.is_absolute() {
        out.to_path_buf()
    } else {
        std::env::current_dir()
            .map_err(|e| Error::Io(format!("current directory: {e}")))?
            .join(out)
    };
    if let Some(parent) = out.parent() {
        fs::create_dir_all(parent).map_err(|e| Error::Io(format!("{}: {e}", parent.display())))?;
    }
    let mut info_cache: BTreeMap<String, MediaInfo> = BTreeMap::new();
    let mut uses: BTreeMap<String, InputUse> = BTreeMap::new();
    let mut inputs: Vec<InputSpec> = Vec::new();
    let mut video_clips: Vec<(usize, &Clip)> = Vec::new();
    let mut audio_clips: Vec<(usize, &Clip)> = Vec::new();
    let mut text_clips: Vec<(usize, &Clip)> = Vec::new();

    for (ti, track) in project.tracks.iter().enumerate() {
        let mut clips: Vec<&Clip> = track.clips.iter().collect();
        clips.sort_by_key(|c| c.start_ms);
        for c in clips {
            match track.kind {
                TrackKind::Video => {
                    let path = c.source.clone().unwrap_or_default();
                    let info = if let Some(i) = info_cache.get(&path) {
                        i.clone()
                    } else {
                        let i = probe_media(&path)?;
                        info_cache.insert(path.clone(), i.clone());
                        i
                    };
                    if !info.has_video {
                        return Err(Error::Project(format!("clip {} source {path} has no video stream", c.id)));
                    }
                    let consumed = c.consumed_ms();
                    if c.source_start_ms + consumed > info.duration_ms + 50 {
                        return Err(Error::Project(format!(
                            "clip {} asks for {}..{}ms of {path}, but the source is {}ms",
                            c.id,
                            c.source_start_ms,
                            c.source_start_ms + consumed,
                            info.duration_ms
                        )));
                    }
                    let index = inputs.len();
                    inputs.push(InputSpec {
                        path,
                        start_ms: c.source_start_ms,
                        duration_ms: consumed,
                    });
                    uses.insert(c.id.clone(), InputUse { index, has_audio: info.has_audio });
                    video_clips.push((ti, c));
                }
                TrackKind::Audio => {
                    let path = c.source.clone().unwrap_or_default();
                    let info = if let Some(i) = info_cache.get(&path) {
                        i.clone()
                    } else {
                        let i = probe_media(&path)?;
                        info_cache.insert(path.clone(), i.clone());
                        i
                    };
                    if !info.has_audio {
                        return Err(Error::Project(format!("clip {} source {path} has no audio stream", c.id)));
                    }
                    let consumed = c.consumed_ms();
                    if c.source_start_ms + consumed > info.duration_ms + 50 {
                        return Err(Error::Project(format!(
                            "clip {} asks for {}..{}ms of {path}, but the source is {}ms",
                            c.id,
                            c.source_start_ms,
                            c.source_start_ms + consumed,
                            info.duration_ms
                        )));
                    }
                    let index = inputs.len();
                    inputs.push(InputSpec {
                        path,
                        start_ms: c.source_start_ms,
                        duration_ms: consumed,
                    });
                    uses.insert(c.id.clone(), InputUse { index, has_audio: true });
                    audio_clips.push((ti, c));
                }
                TrackKind::Text => text_clips.push((ti, c)),
            }
        }
    }

    let work = std::env::temp_dir().join(format!(
        "media-edit-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0)
    ));
    fs::create_dir_all(&work).map_err(|e| Error::Io(format!("{}: {e}", work.display())))?;

    let result = render_inner(project, &out, quality, &inputs, &uses, &video_clips, &audio_clips, &text_clips, &work);
    let _ = fs::remove_dir_all(&work);
    result
}

#[allow(clippy::too_many_arguments)]
fn render_inner(
    project: &Project,
    out: &Path,
    quality: Quality,
    inputs: &[InputSpec],
    uses: &BTreeMap<String, InputUse>,
    video_clips: &[(usize, &Clip)],
    audio_clips: &[(usize, &Clip)],
    text_clips: &[(usize, &Clip)],
    work: &Path,
) -> Result<RenderSummary> {
    let w = project.width;
    let h = project.height;
    let fps = project.fps;
    let dur_s = sec(project.duration_ms);
    let mut graph = format!(
        "color=c={}:s={w}x{h}:r={fps}:d={dur_s}[base0]",
        hex_to_ffmpeg(&project.background)
    );
    let mut cur = "base0".to_string();
    let mut label = 0usize;

    // Video tracks in declared order, clips by start time.
    for (_, c) in video_clips {
        let inp = uses.get(&c.id).expect("input use");
        let idx = inp.index;
        let clip_sec = sec(c.duration_ms);
        let target_w = ((f64::from(w) * c.scale).round() as u32).max(2) & !1;
        let target_h = ((f64::from(h) * c.scale).round() as u32).max(2) & !1;
        let mut f = format!(
            "[{idx}:v]setpts=(PTS-STARTPTS)/{:.6},fps={fps},trim=duration={clip_sec},setpts=PTS-STARTPTS,format=rgba",
            c.speed
        );
        match c.fit {
            Fit::Contain => f.push_str(&format!(
                ",scale=w={target_w}:h={target_h}:force_original_aspect_ratio=decrease,pad={target_w}:{target_h}:(ow-iw)/2:(oh-ih)/2:color=black@0"
            )),
            Fit::Cover => f.push_str(&format!(
                ",scale=w={target_w}:h={target_h}:force_original_aspect_ratio=increase,crop={target_w}:{target_h}"
            )),
            Fit::Stretch => f.push_str(&format!(",scale={target_w}:{target_h}")),
        }
        f.push_str(&format!(
            ",eq=brightness={:.4}:contrast={:.4}:saturation={:.4}",
            c.brightness, c.contrast, c.saturation
        ));
        if c.hue_deg.abs() > 1e-9 {
            f.push_str(&format!(",hue=h={:.4}", c.hue_deg));
        }
        if c.blur > 0.0 {
            f.push_str(&format!(",gblur=sigma={:.4}", c.blur));
        }
        f.push_str(",format=rgba");
        if c.fade_in_ms > 0 {
            f.push_str(&format!(
                ",fade=t=in:st=0:d={}:alpha=1",
                sec(c.fade_in_ms)
            ));
        }
        if c.fade_out_ms > 0 {
            let st = (c.duration_ms.saturating_sub(c.fade_out_ms)) as f64 / 1000.0;
            f.push_str(&format!(
                ",fade=t=out:st={st:.6}:d={}:alpha=1",
                sec(c.fade_out_ms)
            ));
        }
        f.push_str(&format!(
            ",colorchannelmixer=aa={:.4},format=rgba,setpts=PTS-STARTPTS+{}/TB",
            c.opacity,
            sec(c.start_ms)
        ));
        let vlabel = format!("v{label}");
        graph.push_str(&format!(";{f}[{vlabel}]"));
        let next = format!("o{label}");
        graph.push_str(&format!(
            ";[{cur}][{vlabel}]overlay=x=(W-w)/2+{}:y=(H-h)/2+{}:eof_action=pass:shortest=0:enable='between(t,{},{})'[{next}]",
            c.offset_x,
            c.offset_y,
            sec(c.start_ms),
            sec(c.end_ms())
        ));
        cur = next;
        label += 1;
    }

    // Text overlays in declared track order.
    for (n, (_, c)) in text_clips.iter().enumerate() {
        let text = c.text.clone().unwrap_or_default();
        let txt_path = work.join(format!("text-{n}.txt"));
        fs::write(&txt_path, text).map_err(|e| Error::Io(format!("{}: {e}", txt_path.display())))?;
        let font = c.font.clone().unwrap_or_else(|| DEJAVU.to_string());
        let font_esc = escape_filter(&font);
        let txt_esc = escape_filter(&txt_path.to_string_lossy());
        let mut dt = format!(
            "drawtext=fontfile='{font_esc}':textfile='{txt_esc}':fontcolor={}:fontsize={}:x=(w-text_w)*{:.4}:y=(h-text_h)*{:.4}:borderw=2:bordercolor=black@0.85:enable='between(t,{},{})'",
            hex_to_ffmpeg(&c.color),
            c.font_size,
            c.text_x,
            c.text_y,
            sec(c.start_ms),
            sec(c.end_ms())
        );
        if c.boxed {
            dt.push_str(":box=1:boxcolor=black@0.55:boxborderw=12");
        }
        let next = format!("t{label}");
        graph.push_str(&format!(";[{cur}]{dt}[{next}]"));
        cur = next;
        label += 1;
    }

    // Audio: every video clip with audio, then every audio track clip.
    let mut audio_labels: Vec<String> = Vec::new();
    let mut audio_count = 0usize;
    for (_, c) in video_clips.iter().chain(audio_clips.iter()) {
        let inp = uses.get(&c.id).expect("input use");
        if !inp.has_audio {
            continue;
        }
        let idx = inp.index;
        let clip_sec = sec(c.duration_ms);
        let chain = format!(
            "[{idx}:a]asetpts=PTS-STARTPTS,{}atrim=duration={clip_sec},asetpts=PTS-STARTPTS,volume={:.4}",
            atempo_chain(c.speed),
            c.volume
        );
        let mut chain = chain;
        if c.fade_in_ms > 0 {
            chain.push_str(&format!(",afade=t=in:st=0:d={}", sec(c.fade_in_ms)));
        }
        if c.fade_out_ms > 0 {
            let st = (c.duration_ms.saturating_sub(c.fade_out_ms)) as f64 / 1000.0;
            chain.push_str(&format!(
                ",afade=t=out:st={st:.6}:d={}",
                sec(c.fade_out_ms)
            ));
        }
        chain.push_str(&format!(",adelay={}|{}", c.start_ms, c.start_ms));
        let alabel = format!("a{audio_count}");
        graph.push_str(&format!(";{chain}[{alabel}]"));
        audio_labels.push(format!("[{alabel}]"));
        audio_count += 1;
    }
    let has_audio = !audio_labels.is_empty();
    if has_audio {
        graph.push_str(&format!(
            ";{}amix=inputs={}:duration=longest:dropout_transition=0:normalize=0,atrim=duration={dur_s},asetpts=PTS-STARTPTS[aout]",
            audio_labels.join(""),
            audio_labels.len()
        ));
    }

    let graph_path = work.join("graph.txt");
    fs::write(&graph_path, graph).map_err(|e| Error::Io(format!("{}: {e}", graph_path.display())))?;

    let mut args: Vec<String> = vec!["-y".into(), "-loglevel".into(), "error".into()];
    for i in inputs {
        if i.start_ms > 0 {
            args.push("-ss".into());
            args.push(sec(i.start_ms));
        }
        args.push("-t".into());
        args.push(sec(i.duration_ms));
        args.push("-i".into());
        args.push(i.path.clone());
    }
    args.extend([
        "-filter_complex_script".into(),
        graph_path.to_string_lossy().into_owned(),
        "-map".into(),
        format!("[{cur}]"),
    ]);
    if has_audio {
        args.extend(["-map".into(), "[aout]".into()]);
    } else {
        args.push("-an".into());
    }
    args.extend([
        "-t".into(),
        dur_s.clone(),
        "-r".into(),
        fps.to_string(),
        "-c:v".into(),
        "libx264".into(),
        "-preset".into(),
        quality.preset().into(),
        "-crf".into(),
        quality.crf().into(),
        "-pix_fmt".into(),
        "yuv420p".into(),
    ]);
    if has_audio {
        args.extend([
            "-c:a".into(),
            "aac".into(),
            "-b:a".into(),
            "192k".into(),
            "-ar".into(),
            "48000".into(),
        ]);
    }
    args.extend([
        "-movflags".into(),
        "+faststart".into(),
        out.to_string_lossy().into_owned(),
    ]);
    let output = Command::new(FFMPEG)
        .args(&args)
        .output()
        .map_err(|e| Error::Io(format!("ffmpeg: {e}")))?;
    if !output.status.success() {
        let err = String::from_utf8_lossy(&output.stderr);
        let tail: Vec<&str> = err.lines().rev().take(8).collect();
        return Err(Error::Io(format!(
            "ffmpeg failed ({}): {}",
            output.status,
            tail.into_iter().rev().collect::<Vec<_>>().join(" | ")
        )));
    }
    let probed = probe_media(&out.to_string_lossy())?;
    Ok(RenderSummary {
        file: out.to_path_buf(),
        duration_ms: probed.duration_ms,
        video_clips: video_clips.len(),
        audio_clips: audio_clips.len(),
        text_clips: text_clips.len(),
    })
}

/* ------------------------------------------------------------------ tests */

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn temp_dir(tag: &str) -> PathBuf {
        let n = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let p = std::env::temp_dir().join(format!("media-edit-{tag}-{}-{n}", std::process::id()));
        fs::create_dir_all(&p).unwrap();
        p
    }

    fn make_clip(source: &str, start_ms: u64, duration_ms: u64) -> Clip {
        Clip {
            source: Some(source.into()),
            start_ms,
            duration_ms,
            ..Default::default()
        }
    }

    #[test]
    fn open_refuses_a_missing_file() {
        assert!(open_path(Path::new("/definitely/not/here.mp4")).is_err());
    }

    #[test]
    fn parses_times_and_rejects_garbage() {
        assert_eq!(parse_time_ms("0ms").unwrap(), 0);
        assert_eq!(parse_time_ms("500ms").unwrap(), 500);
        assert_eq!(parse_time_ms("5s").unwrap(), 5000);
        assert_eq!(parse_time_ms("1.5s").unwrap(), 1500);
        assert_eq!(parse_time_ms("1m").unwrap(), 60_000);
        assert!(parse_time_ms("-1s").is_err());
        assert!(parse_time_ms("banana").is_err());
        assert_eq!(format_time(1500), "1.500s");
    }

    #[test]
    fn edits_are_non_destructive_and_validated() {
        let mut p = new_project(320, 240, 12, 5000, "#000000");
        let id = add_clip(
            &mut p,
            "v1",
            TrackKind::Video,
            make_clip("/tmp/a.mp4", 0, 2000),
        )
        .unwrap();
        assert_eq!(id, "clip-1");
        assert!(validate(&p).is_ok());
        // Overlap on the same track is refused and the project is unchanged.
        let before = p.clone();
        assert!(add_clip(
            &mut p,
            "v1",
            TrackKind::Video,
            make_clip("/tmp/b.mp4", 1000, 2000)
        )
        .is_err());
        assert_eq!(p, before);

        // Speed preserves the source span: 2s @1x becomes 1s @2x.
        speed_clip(&mut p, "v1", "clip-1", 2.0).unwrap();
        let c = &p.tracks[0].clips[0];
        assert_eq!(c.duration_ms, 1000);
        assert_eq!(c.consumed_ms(), 2000);

        // Split the 1s clip at 0.4s into two contiguous clips.
        let second = split_clip(&mut p, "v1", "clip-1", 400).unwrap();
        assert_eq!(p.tracks[0].clips.len(), 2);
        let first = p.tracks[0].clips.iter().find(|c| c.id == "clip-1").unwrap();
        let second = p.tracks[0].clips.iter().find(|c| c.id == second).unwrap();
        assert_eq!(first.duration_ms, 400);
        assert_eq!(second.start_ms, 400);
        assert_eq!(second.duration_ms, 600);
        assert_eq!(second.source_start_ms, 800);

        // Text and audio clips on named tracks.
        let mut text = Clip {
            text: Some("hello".into()),
            font_size: 32,
            ..Default::default()
        };
        text.start_ms = 100;
        text.duration_ms = 700;
        add_clip(&mut p, "t1", TrackKind::Text, text).unwrap();
        let audio_id = add_clip(
            &mut p,
            "a1",
            TrackKind::Audio,
            make_clip("/tmp/a.mp4", 0, 1500),
        )
        .unwrap();
        move_clip(&mut p, "a1", &audio_id, 2500).unwrap();
        assert_eq!(p.duration_ms, 5000);
        remove_clip(&mut p, "a1", &audio_id).unwrap();
        assert!(validate(&p).is_ok());
        let json = serde_json::to_string_pretty(&p).unwrap();
        let parsed: Project = serde_json::from_str(&json).unwrap();
        assert_eq!(parsed, p);
        assert!(describe(&p).contains("tiny") || describe(&p).contains("hello"));
    }

    #[test]
    fn renders_a_multi_track_project_with_audio_and_text() {
        let dir = temp_dir("render");
        let a = dir.join("a.mp4");
        let run = |args: &[String]| {
            let out = Command::new(FFMPEG).args(args).output().unwrap();
            assert!(
                out.status.success(),
                "ffmpeg failed: {}",
                String::from_utf8_lossy(&out.stderr)
            );
        };
        run(&[
            "-y".into(),
            "-loglevel".into(),
            "error".into(),
            "-f".into(),
            "lavfi".into(),
            "-i".into(),
            "testsrc2=size=320x240:rate=12".into(),
            "-f".into(),
            "lavfi".into(),
            "-i".into(),
            "sine=frequency=440:sample_rate=48000".into(),
            "-t".into(),
            "2".into(),
            "-c:v".into(),
            "libx264".into(),
            "-pix_fmt".into(),
            "yuv420p".into(),
            "-c:a".into(),
            "aac".into(),
            "-shortest".into(),
            a.to_string_lossy().into_owned(),
        ]);
        let mut p = new_project(320, 240, 12, 2000, "#101010");
        let mut v1 = make_clip(&a.to_string_lossy(), 0, 1500);
        v1.fade_in_ms = 200;
        v1.fade_out_ms = 200;
        v1.saturation = 1.2;
        add_clip(&mut p, "v1", TrackKind::Video, v1).unwrap();
        let mut v2 = make_clip(&a.to_string_lossy(), 500, 1000);
        v2.scale = 0.35;
        v2.offset_x = 90;
        v2.offset_y = 55;
        v2.fit = Fit::Contain;
        add_clip(&mut p, "v2", TrackKind::Video, v2).unwrap();
        let mut txt = Clip {
            text: Some("TEST".into()),
            font_size: 28,
            color: "#ffcc00".into(),
            boxed: true,
            ..Default::default()
        };
        txt.start_ms = 200;
        txt.duration_ms = 1200;
        add_clip(&mut p, "t1", TrackKind::Text, txt).unwrap();
        let mut aud = make_clip(&a.to_string_lossy(), 0, 1200);
        aud.volume = 0.3;
        add_clip(&mut p, "a1", TrackKind::Audio, aud).unwrap();

        let out = dir.join("out.mp4");
        let summary = render(&p, &out, Quality::Draft).expect("render");
        assert!(summary.file.exists());
        assert_eq!(summary.video_clips, 2);
        assert_eq!(summary.audio_clips, 1);
        assert_eq!(summary.text_clips, 1);
        let info = probe_media(&out.to_string_lossy()).unwrap();
        assert_eq!(info.has_video, true);
        assert_eq!(info.has_audio, true);
        assert!((info.duration_ms as i64 - 2000).abs() <= 150, "{}", info.duration_ms);
        let _ = fs::remove_dir_all(&dir);
    }
}
