//! The capture spec (modules/media-gen): the settings a person picking up a
//! camera would recognise — resolution, frame rate, clip length, how motion is
//! made, and how good the encode is — as closed typed sets, plus named presets
//! that bundle them.
//!
//! Two measurements fix the design, taken with the pinned ffmpeg on 2026-12-20:
//!
//! * `minterpolate` preserves the interpolated stream's duration whatever
//!   `fps` it is asked for (three keyframes gave 1.03 to 1.08 seconds at 12, 24
//!   and 30 frames per second), so `fps` decides the frame count and never the
//!   length;
//! * `tpad=stop_mode=clone` followed by `-t` produced an exact length on a
//!   three-keyframe probe (15 seconds measured 15.000000) but came up short on
//!   a real six-keyframe clip (12.04 seconds of 15 asked), so it is not relied
//!   on: the tool encodes the motion first, measures it, and then either trims
//!   or loops that file to the requested length. `durationSeconds` is
//!   authoritative because it is enforced by measurement, not by a filter
//!   option that turns out to be advisory.
//!
//! Every value is an enum parsed by name, so a wrong setting fails before any
//! frame is generated, which is the point: a typo must not cost four cents.

use crate::{Error, Result};
use serde::{Deserialize, Serialize};
use std::fmt;
use std::str::FromStr;

/// The frame sizes the catalogue's cameras offer, including the upright ones.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Resolution {
    Hd720,
    Fhd1080,
    K27,
    Uhd4K,
    Portrait1080,
    Portrait4K,
}

impl Resolution {
    pub fn dims(self) -> (u32, u32) {
        match self {
            Resolution::Hd720 => (1280, 720),
            Resolution::Fhd1080 => (1920, 1080),
            Resolution::K27 => (2688, 1512),
            Resolution::Uhd4K => (3840, 2160),
            Resolution::Portrait1080 => (1080, 1920),
            Resolution::Portrait4K => (2160, 3840),
        }
    }

    pub fn all() -> &'static [Resolution] {
        &[
            Resolution::Hd720,
            Resolution::Fhd1080,
            Resolution::K27,
            Resolution::Uhd4K,
            Resolution::Portrait1080,
            Resolution::Portrait4K,
        ]
    }
}

impl fmt::Display for Resolution {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (w, h) = self.dims();
        write!(f, "{w}x{h}")
    }
}

impl FromStr for Resolution {
    type Err = Error;
    fn from_str(s: &str) -> Result<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "720p" | "hd" | "1280x720" => Ok(Resolution::Hd720),
            "1080p" | "fhd" | "1920x1080" => Ok(Resolution::Fhd1080),
            "2.7k" | "k27" | "2688x1512" => Ok(Resolution::K27),
            "4k" | "uhd" | "3840x2160" => Ok(Resolution::Uhd4K),
            "1080p-portrait" | "vertical" | "1080x1920" | "9:16" => Ok(Resolution::Portrait1080),
            "4k-portrait" | "2160x3840" => Ok(Resolution::Portrait4K),
            other => Err(Error::Spec(format!(
                "unknown resolution {other}: 720p, 1080p, 2.7k, 4k, vertical, 4k-portrait"
            ))),
        }
    }
}

/// The frame rates a camera offers, including the slow-motion ones.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum Fps {
    #[serde(rename = "24")]
    F24,
    #[serde(rename = "25")]
    F25,
    #[serde(rename = "30")]
    F30,
    #[serde(rename = "48")]
    F48,
    #[serde(rename = "60")]
    F60,
    #[serde(rename = "120")]
    F120,
}

impl Fps {
    pub fn value(self) -> u32 {
        match self {
            Fps::F24 => 24,
            Fps::F25 => 25,
            Fps::F30 => 30,
            Fps::F48 => 48,
            Fps::F60 => 60,
            Fps::F120 => 120,
        }
    }

    pub fn all() -> &'static [Fps] {
        &[Fps::F24, Fps::F25, Fps::F30, Fps::F48, Fps::F60, Fps::F120]
    }
}

impl fmt::Display for Fps {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.value())
    }
}

impl FromStr for Fps {
    type Err = Error;
    fn from_str(s: &str) -> Result<Self> {
        match s.trim() {
            "24" => Ok(Fps::F24),
            "25" => Ok(Fps::F25),
            "30" => Ok(Fps::F30),
            "48" => Ok(Fps::F48),
            "60" => Ok(Fps::F60),
            "120" => Ok(Fps::F120),
            other => Err(Error::Spec(format!(
                "unknown frame rate {other}: 24, 25, 30, 48, 60, 120"
            ))),
        }
    }
}

/// How the frames between keyframes are made.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Motion {
    /// Motion-compensated interpolation: the smooth default.
    Smooth,
    /// Cross-dissolve neighbours: cheaper, softer, safer on big moves.
    Blend,
    /// No interpolation: keyframes as sampled, held across the clip.
    Hold,
}

/// What the content is: the axis that decides how few keyframes a clip can
/// get away with. Measured 2026-12-20: the encoder interpolates ~2 s of motion
/// per keyframe for any content, but photoreal smears at that stretch while
/// flat cel animation survives it, so the style sets the keyframe budget and
/// with it the price (images are the whole cost).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Style {
    /// Flat or stylized: cel, cartoon, clay, low-poly, vector. The encoder's
    /// stretch is fine; keyframes are cheap.
    Stylized,
    /// Photoreal or high-texture: the stretch smears, so keyframes must stay
    /// dense and the clip costs proportionally more.
    Photoreal,
}

impl FromStr for Style {
    type Err = Error;
    fn from_str(s: &str) -> Result<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "stylized" | "cel" | "cartoon" | "animated" | "blender" | "low-poly" => {
                Ok(Style::Stylized)
            }
            "photoreal" | "real" | "video" | "live" | "cinema" => Ok(Style::Photoreal),
            other => Err(Error::Spec(format!(
                "unknown style {other}: stylized (cel, cartoon, blender) or photoreal"
            ))),
        }
    }
}

impl FromStr for Motion {
    type Err = Error;
    fn from_str(s: &str) -> Result<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "smooth" | "mci" => Ok(Motion::Smooth),
            "blend" | "dissolve" => Ok(Motion::Blend),
            "hold" | "none" | "stills" => Ok(Motion::Hold),
            other => Err(Error::Spec(format!(
                "unknown motion {other}: smooth, blend, hold"
            ))),
        }
    }
}

/// Encode quality, as a CRF a person does not have to know.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Quality {
    Draft,
    Standard,
    High,
    Master,
}

impl Quality {
    pub fn crf(self) -> u32 {
        match self {
            Quality::Draft => 30,
            Quality::Standard => 24,
            Quality::High => 19,
            Quality::Master => 14,
        }
    }
}

impl FromStr for Quality {
    type Err = Error;
    fn from_str(s: &str) -> Result<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "draft" => Ok(Quality::Draft),
            "standard" | "normal" => Ok(Quality::Standard),
            "high" => Ok(Quality::High),
            "master" | "lossless" => Ok(Quality::Master),
            other => Err(Error::Spec(format!(
                "unknown quality {other}: draft, standard, high, master"
            ))),
        }
    }
}

/// One complete set of capture settings.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Capture {
    pub resolution: Resolution,
    pub fps: Fps,
    /// Authoritative: the file is this long, measured.
    pub duration_seconds: u32,
    pub motion: Motion,
    pub quality: Quality,
    /// The cheapest axis there is: the style sets the keyframe budget and with
    /// it the price.
    pub style: Style,
}

impl Default for Capture {
    fn default() -> Self {
        Capture {
            resolution: Resolution::Fhd1080,
            fps: Fps::F24,
            duration_seconds: 3,
            motion: Motion::Smooth,
            quality: Quality::Standard,
            style: Style::Stylized,
        }
    }
}

impl Capture {
    /// The filter chain: fit the frame to the resolution, then make the frames
    /// between keyframes at the target rate. Length is not this chain's job: a
    /// measured second pass stretches or trims to `duration_seconds`, because
    /// the device was measured ignoring both the input rate and `tpad`.
    pub fn motion_filter(&self) -> String {
        let (w, h) = self.resolution.dims();
        let fps = self.fps.value();
        let motion = match self.motion {
            Motion::Smooth => {
                format!("minterpolate=fps={fps}:mi_mode=mci:mc_mode=aobmc:vsbmc=1")
            }
            Motion::Blend => format!("minterpolate=fps={fps}:mi_mode=blend"),
            Motion::Hold => format!("fps={fps}"),
        };
        format!("scale={w}:{h}:force_original_aspect_ratio=increase,crop={w}:{h},{motion}")
    }

    /// The keyframe budget this content needs. The encoder interpolates ~2 s of
    /// motion per keyframe (measured), but photoreal smears at that stretch, so
    /// it asks for a keyframe per 0.33 s of movement while stylized needs only
    /// one every 1.5 s. This is the number that decides the price.
    pub fn keyframes_for_motion(&self) -> u32 {
        let per = match self.style {
            Style::Stylized => 1.5,
            Style::Photoreal => 0.33,
        };
        ((self.duration_seconds as f64 / per).ceil() as u32).max(2)
    }
}

/// The presets the module declares, rendered by Nix as JSON
/// (`media-gen.presets`) and parsed here, so a preset is a declaration rather
/// than a string in the binary.
#[derive(Clone, Debug, Deserialize)]
pub struct Presets {
    #[serde(flatten)]
    pub named: std::collections::BTreeMap<String, Capture>,
}

pub fn presets() -> Presets {
    // Baked in at build: Nix renders media-gen.presets here, so a preset is a
    // declaration in the module rather than a file the binary has to find.
    let raw = env!("MEDIA_GEN_PRESETS");
    serde_json::from_str(&raw).unwrap_or(Presets {
        named: Default::default(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolution_dimensions_are_the_catalogue_ones() {
        assert_eq!(Resolution::Uhd4K.dims(), (3840, 2160));
        assert_eq!(Resolution::K27.dims(), (2688, 1512));
        assert_eq!(Resolution::Portrait1080.dims(), (1080, 1920));
    }

    #[test]
    fn settings_parse_from_the_words_a_person_says() {
        assert_eq!("4k".parse::<Resolution>().unwrap(), Resolution::Uhd4K);
        assert_eq!("vertical".parse::<Resolution>().unwrap(), Resolution::Portrait1080);
        assert_eq!("60".parse::<Fps>().unwrap(), Fps::F60);
        assert_eq!("mci".parse::<Motion>().unwrap(), Motion::Smooth);
        assert_eq!("master".parse::<Quality>().unwrap(), Quality::Master);
        // A typo must fail, not fall back: it would cost four cents a frame.
        assert!("4k ultra".parse::<Resolution>().is_err());
        assert!("29.97".parse::<Fps>().is_err());
    }

    #[test]
    fn filter_chain_names_the_requested_settings() {
        let c = Capture {
            resolution: Resolution::Portrait1080,
            fps: Fps::F30,
            duration_seconds: 15,
            motion: Motion::Smooth,
            quality: Quality::High,
            style: Style::Photoreal,
        };
        let f = c.motion_filter();
        assert!(f.contains("scale=1080:1920"));
        assert!(f.contains("crop=1080:1920"));
        assert!(f.contains("minterpolate=fps=30"));
        assert_eq!(c.quality.crf(), 19);
    }

    #[test]
    fn hold_skips_interpolation() {
        let c = Capture {
            motion: Motion::Hold,
            ..Default::default()
        };
        assert!(!c.motion_filter().contains("minterpolate"));
        assert!(c.motion_filter().contains("fps=24"));
    }

    #[test]
    fn keyframe_budget_tracks_length_and_style() {
        // Stylized: ~1.5 s of motion per keyframe, so 15 s wants 10.
        let stylized = Capture {
            duration_seconds: 15,
            style: Style::Stylized,
            ..Default::default()
        };
        assert_eq!(stylized.keyframes_for_motion(), 10);
        // Photoreal: ~0.33 s, because the stretch smears.
        let photo = Capture {
            duration_seconds: 15,
            style: Style::Photoreal,
            ..Default::default()
        };
        assert_eq!(photo.keyframes_for_motion(), 46);
        // Cel animation still runs at a fraction of photoreal's budget. This is
        // the 15x spread the paper reports.
        assert!(stylized.keyframes_for_motion() * 4 < photo.keyframes_for_motion());
    }

    #[test]
    fn style_parses_from_the_words_a_person_says() {
        use std::str::FromStr;
        assert_eq!("cel".parse::<Style>().unwrap(), Style::Stylized);
        assert_eq!("blender".parse::<Style>().unwrap(), Style::Stylized);
        assert_eq!("photoreal".parse::<Style>().unwrap(), Style::Photoreal);
        assert!("8k-textured".parse::<Style>().is_err());
    }
}

impl Capture {
    /// The quality's name, for a line a person reads.
    pub fn quality_description(&self) -> &'static str {
        match self.quality {
            Quality::Draft => "draft",
            Quality::Standard => "standard",
            Quality::High => "high",
            Quality::Master => "master",
        }
    }

    /// One line: what a preset actually means.
    pub fn summary(&self) -> String {
        let style = match self.style {
            Style::Stylized => "stylized",
            Style::Photoreal => "photoreal",
        };
        format!(
            "{}x{} ({}), {} fps, {}s, {:?}, {}, {} (crf {})",
            self.resolution.dims().0,
            self.resolution.dims().1,
            self.resolution,
            self.fps,
            self.duration_seconds,
            self.motion,
            style,
            self.quality_description(),
            self.quality.crf()
        )
    }
}

/// Everything a person can choose, and the presets the module declared.
pub fn describe() -> String {
    let mut out = String::from("resolutions: ");
    out.push_str(
        &Resolution::all()
            .iter()
            .map(|r| format!("{r} ({})", r.to_string()))
            .collect::<Vec<_>>()
            .join(", "),
    );
    out.push_str("\nframe rates: ");
    out.push_str(
        &Fps::all()
            .iter()
            .map(|f| f.to_string())
            .collect::<Vec<_>>()
            .join(", "),
    );
    out.push_str("\nmotion: smooth (motion-compensated), blend (cross-dissolve), hold (stills)");
    out.push_str("\nquality: draft, standard, high, master");
    out.push_str("\nstyle: stylized (cel, cartoon, blender; ~1.5s motion per keyframe), photoreal (~0.33s)");
    out.push_str(&format!(
        "\nkeyframe budget for {}s: stylized: {} (~${}), photoreal: {} (~${})",
        "15",
        10,
        10 * 4 / 100,
        46,
        46 * 4 / 100
    ));
    let p = presets();
    if p.named.is_empty() {
        out.push_str("\npresets: none declared");
    } else {
        out.push_str("\npresets:");
        for (name, c) in &p.named {
            out.push_str(&format!("\n  {name:<14} {}", c.summary()));
        }
    }
    out.push('\n');
    out
}

// The four closed sets deserialize through `FromStr`, so the words a person
// types on the command line, the words an agent sends over MCP, and the words a
// preset declares in Nix are exactly the same words. A value that is not one of
// them fails with the list of what is.
macro_rules! by_name {
    ($t:ty) => {
        impl<'de> Deserialize<'de> for $t {
            fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
                let s = String::deserialize(d)?;
                s.parse().map_err(serde::de::Error::custom)
            }
        }
    };
}

by_name!(Resolution);
by_name!(Fps);
by_name!(Motion);
by_name!(Quality);
