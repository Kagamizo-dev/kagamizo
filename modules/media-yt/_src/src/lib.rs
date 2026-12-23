//! YouTube (and any declared host) as a typed media provider through the
//! pinned `yt-dlp` binary (modules/media-yt).
//!
//! Every URL is accepted only when its host belongs to a provider declared in
//! the Nix module (`MEDIA_YT_PROVIDERS`), the same rule Lean states in
//! `../_lean/Provider.lean`. `yt-dlp` is invoked as a pinned subprocess, the
//! way the media modules invoke ffmpeg and curl, so the crate keeps the same
//! two dependencies as its neighbours and fetches nothing new at build.
//!
//! The `Info` and `Format` types are a typed subset of `yt-dlp --dump-json`,
//! captured in `../fixtures/youtube-info.json` from yt-dlp 2026.12.12 on the
//! public "Me at the zoo" video (metadata only, no media downloaded). Unknown
//! fields are deliberately ignored because yt-dlp adds them across releases;
//! the fields this module uses are held to the fixture by the crate tests.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::str::FromStr;
use std::time::{SystemTime, UNIX_EPOCH};

pub mod sha256;

/// yt-dlp writes `null` where a list is empty (for example `chapters` on a
/// track with none), so a `Vec` field must read null as the empty list rather
/// than fail the whole parse.
fn null_as_default<'de, D, T>(d: D) -> std::result::Result<T, D::Error>
where
    D: serde::Deserializer<'de>,
    T: Default + serde::Deserialize<'de>,
{
    Ok(Option::<T>::deserialize(d)?.unwrap_or_default())
}

pub const YT_DLP: &str = env!("YT_DLP");
pub const FFMPEG: &str = env!("FFMPEG");
const PROVIDERS_JSON: &str = env!("MEDIA_YT_PROVIDERS");

/// The declared defaults (media-yt.*), rendered by ../../default.nix.
pub fn default_out_dir() -> &'static str {
    env!("MEDIA_YT_OUT_DIR")
}
pub fn default_provider() -> &'static str {
    env!("MEDIA_YT_DEFAULT_PROVIDER")
}
pub fn default_quality() -> &'static str {
    env!("MEDIA_YT_DEFAULT_QUALITY")
}

/* ------------------------------------------------------------------ errors */

#[derive(Debug)]
pub enum Error {
    Io(String),
    Shape(String),
    Spec(String),
    Host(String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Io(m) => write!(f, "{m}"),
            Error::Shape(m) => write!(f, "unexpected yt-dlp shape: {m}"),
            Error::Spec(m) => write!(f, "{m}"),
            Error::Host(m) => write!(f, "refused provider host: {m}"),
        }
    }
}

impl std::error::Error for Error {}

pub type Result<T> = std::result::Result<T, Error>;

/* --------------------------------------------------------------- providers */

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub struct Provider {
    pub hosts: Vec<String>,
}

pub fn parse_providers(json: &str) -> Result<BTreeMap<String, Provider>> {
    serde_json::from_str(json).map_err(|e| Error::Shape(format!("providers: {e}")))
}

pub fn providers() -> Result<BTreeMap<String, Provider>> {
    parse_providers(PROVIDERS_JSON)
}

/// The URL's hostname, lowercased, without userinfo or port. Only `https://`
/// is accepted; the declared provider hosts are all HTTPS origins.
pub fn host_of(url: &str) -> Result<String> {
    let rest = url
        .strip_prefix("https://")
        .ok_or_else(|| Error::Host(format!("not an https URL: {url}")))?;
    let authority = rest
        .split(['/', '?', '#'])
        .next()
        .unwrap_or_default();
    let hostport = authority.rsplit('@').next().unwrap_or(authority);
    let host = if hostport.starts_with('[') {
        hostport
            .find(']')
            .map(|i| &hostport[..=i])
            .unwrap_or(hostport)
    } else {
        hostport.split(':').next().unwrap_or(hostport)
    };
    if host.is_empty()
        || host.contains(char::is_whitespace)
        || host.contains('/')
        || host.contains('\\')
    {
        return Err(Error::Host(format!("bad host in {url}")));
    }
    Ok(host.to_ascii_lowercase())
}

/// One declared pattern matches one host: an exact hostname, or a leading
/// `*.` matching a proper subdomain (never the bare suffix and never a
/// lookalike such as `evilyoutube.com`).
pub fn host_matches(pattern: &str, host: &str) -> bool {
    match pattern.strip_prefix("*.") {
        None => pattern == host,
        Some(suffix) => {
            host.len() > suffix.len() + 1
                && host.ends_with(suffix)
                && host.as_bytes()[host.len() - suffix.len() - 1] == b'.'
        }
    }
}

pub fn allowed_host(hosts: &[String], host: &str) -> bool {
    hosts.iter().any(|p| host_matches(p, host))
}

/// Which declared provider owns the URL, refusing any host not declared by
/// any provider before yt-dlp is ever invoked.
pub fn provider_for<'a>(
    url: &str,
    all: &'a BTreeMap<String, Provider>,
) -> Result<(&'a str, &'a Provider)> {
    let host = host_of(url)?;
    for (name, p) in all {
        if allowed_host(&p.hosts, &host) {
            return Ok((name.as_str(), p));
        }
    }
    Err(Error::Host(format!(
        "{host} is not declared by any provider (declared: {})",
        all.keys().cloned().collect::<Vec<_>>().join(", ")
    )))
}

/* ----------------------------------------------------------------- quality */

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Quality {
    Best,
    Fhd1080,
    Hd720,
    Sd480,
    Audio,
}

impl Quality {
    pub fn all() -> &'static [Quality] {
        &[
            Quality::Best,
            Quality::Fhd1080,
            Quality::Hd720,
            Quality::Sd480,
            Quality::Audio,
        ]
    }

    pub fn name(self) -> &'static str {
        match self {
            Quality::Best => "best",
            Quality::Fhd1080 => "1080p",
            Quality::Hd720 => "720p",
            Quality::Sd480 => "480p",
            Quality::Audio => "audio",
        }
    }

    /// The yt-dlp format selector this quality stands for.
    pub fn selector(self) -> &'static str {
        match self {
            Quality::Best => "bestvideo+bestaudio/best",
            Quality::Fhd1080 => "bestvideo[height<=1080]+bestaudio/best[height<=1080]",
            Quality::Hd720 => "bestvideo[height<=720]+bestaudio/best[height<=720]",
            Quality::Sd480 => "bestvideo[height<=480]+bestaudio/best[height<=480]",
            Quality::Audio => "bestaudio/best",
        }
    }

    pub fn is_audio(self) -> bool {
        matches!(self, Quality::Audio)
    }
}

impl fmt::Display for Quality {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.name())
    }
}

impl FromStr for Quality {
    type Err = Error;
    fn from_str(s: &str) -> Result<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "best" => Ok(Quality::Best),
            "1080p" | "1080" | "fhd" => Ok(Quality::Fhd1080),
            "720p" | "720" | "hd" => Ok(Quality::Hd720),
            "480p" | "480" | "sd" => Ok(Quality::Sd480),
            "audio" | "mp3" | "m4a" => Ok(Quality::Audio),
            other => Err(Error::Spec(format!(
                "unknown quality {other}: best, 1080p, 720p, 480p, audio"
            ))),
        }
    }
}

/* -------------------------------------------------------------------- info */

#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq)]
pub struct Format {
    #[serde(default)]
    pub format_id: Option<String>,
    #[serde(default)]
    pub ext: Option<String>,
    #[serde(default)]
    pub width: Option<u32>,
    #[serde(default)]
    pub height: Option<u32>,
    #[serde(default)]
    pub fps: Option<f64>,
    #[serde(default)]
    pub vcodec: Option<String>,
    #[serde(default)]
    pub acodec: Option<String>,
    #[serde(default)]
    pub filesize: Option<u64>,
    #[serde(default)]
    pub filesize_approx: Option<u64>,
    #[serde(default)]
    pub tbr: Option<f64>,
    #[serde(default)]
    pub format_note: Option<String>,
    #[serde(default)]
    pub protocol: Option<String>,
}

impl Format {
    pub fn bytes(&self) -> Option<u64> {
        self.filesize.or(self.filesize_approx)
    }

    pub fn resolution(&self) -> String {
        match (self.width, self.height) {
            (Some(w), Some(h)) => format!("{w}x{h}"),
            _ => self
                .format_note
                .clone()
                .unwrap_or_else(|| "unknown".into()),
        }
    }

    pub fn line(&self) -> String {
        format!(
            "{:<10} {:<5} {:<11} {:<6} {:<7} {:>8} {:>7}  {}",
            self.format_id.as_deref().unwrap_or("-"),
            self.ext.as_deref().unwrap_or("-"),
            self.resolution(),
            self.fps.map(|f| format!("{f:.0}")).unwrap_or_else(|| "-".into()),
            self.vcodec.as_deref().unwrap_or("-"),
            self.acodec.as_deref().unwrap_or("-"),
            self.bytes()
                .map(|b| format!("{:.1}M", b as f64 / 1_000_000.0))
                .unwrap_or_else(|| "-".into()),
            self.tbr
                .map(|t| format!("{t:.0}k"))
                .unwrap_or_else(|| "-".into())
        )
    }
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
pub struct Info {
    pub id: String,
    pub title: String,
    #[serde(default)]
    pub uploader: Option<String>,
    #[serde(default)]
    pub channel: Option<String>,
    #[serde(default)]
    pub duration: Option<f64>,
    #[serde(default)]
    pub webpage_url: Option<String>,
    #[serde(default)]
    pub extractor: Option<String>,
    #[serde(default)]
    pub extractor_key: Option<String>,
    #[serde(default)]
    pub format: Option<String>,
    #[serde(default)]
    pub format_id: Option<String>,
    #[serde(default)]
    pub ext: Option<String>,
    #[serde(default)]
    pub is_live: Option<bool>,
    #[serde(default)]
    pub thumbnail: Option<String>,
    #[serde(default, deserialize_with = "null_as_default")]
    pub chapters: Vec<Chapter>,
    #[serde(default, deserialize_with = "null_as_default")]
    pub formats: Vec<Format>,
}

pub fn parse_info(json: &str) -> Result<Info> {
    serde_json::from_str(json).map_err(|e| Error::Shape(format!("info: {e}")))
}

pub fn describe_info(info: &Info) -> String {
    let who = info
        .uploader
        .as_deref()
        .or(info.channel.as_deref())
        .unwrap_or("unknown");
    let dur = info
        .duration
        .map(|d| format!("{d:.1}s"))
        .unwrap_or_else(|| "live/unknown".into());
    format!(
        "{} — {}\n  uploader {who} · {dur} · {} format(s)\n  {}\n",
        info.id,
        info.title,
        info.formats.len(),
        info.webpage_url.as_deref().unwrap_or("-")
    )
}

pub fn describe_formats(info: &Info) -> String {
    let mut out = format!(
        "{:<10} {:<5} {:<11} {:<6} {:<7} {:>8} {:>7}\n",
        "ID", "EXT", "RES", "FPS", "VCODEC", "SIZE", "TBR"
    );
    for f in &info.formats {
        out.push_str(&f.line());
        out.push('\n');
    }
    out
}

/* ------------------------------------------------------------------ search */

#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq)]
pub struct SearchEntry {
    pub id: String,
    pub title: String,
    #[serde(default)]
    pub url: Option<String>,
    #[serde(default)]
    pub webpage_url: Option<String>,
    #[serde(default)]
    pub uploader: Option<String>,
    #[serde(default)]
    pub channel: Option<String>,
    #[serde(default)]
    pub duration: Option<f64>,
    #[serde(default)]
    pub view_count: Option<u64>,
    #[serde(default)]
    pub ie_key: Option<String>,
}

impl SearchEntry {
    pub fn watch_url(&self) -> String {
        self.url
            .clone()
            .or_else(|| self.webpage_url.clone())
            .unwrap_or_else(|| format!("https://www.youtube.com/watch?v={}", self.id))
    }

    pub fn who(&self) -> &str {
        self.uploader
            .as_deref()
            .or(self.channel.as_deref())
            .unwrap_or("unknown")
    }
}

#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq)]
pub struct SearchPage {
    #[serde(default)]
    pub id: Option<String>,
    #[serde(default)]
    pub title: Option<String>,
    #[serde(default)]
    pub extractor: Option<String>,
    #[serde(default)]
    pub webpage_url: Option<String>,
    #[serde(default, deserialize_with = "null_as_default")]
    pub entries: Vec<SearchEntry>,
}

pub const MAX_SEARCH_LIMIT: u32 = 50;

pub fn parse_search(json: &str) -> Result<SearchPage> {
    serde_json::from_str(json).map_err(|e| Error::Shape(format!("search: {e}")))
}

pub fn search_args(query: &str, limit: u32) -> Result<Vec<String>> {
    let query = query.trim();
    if query.is_empty() {
        return Err(Error::Spec("search needs a non-empty query".into()));
    }
    if limit == 0 || limit > MAX_SEARCH_LIMIT {
        return Err(Error::Spec(format!(
            "search limit must be between 1 and {MAX_SEARCH_LIMIT}"
        )));
    }
    Ok(vec![
        "--flat-playlist".into(),
        "--dump-single-json".into(),
        "--skip-download".into(),
        "--no-warnings".into(),
        format!("ytsearch{limit}:{query}"),
    ])
}

pub fn search(query: &str, limit: u32) -> Result<SearchPage> {
    let all = providers()?;
    if !all.contains_key("youtube") {
        return Err(Error::Host(
            "search requires the declared youtube provider".into(),
        ));
    }
    let raw = run_yt_dlp(&search_args(query, limit)?)?;
    parse_search(&raw)
}

pub fn describe_search(page: &SearchPage) -> String {
    let mut out = String::new();
    for (i, e) in page.entries.iter().enumerate() {
        let dur = e
            .duration
            .map(|d| format!("{d:.1}s"))
            .unwrap_or_else(|| "?".into());
        let views = e
            .view_count
            .map(|v| format!(" · {v} views"))
            .unwrap_or_default();
        out.push_str(&format!(
            "{}. {} — {} ({dur}{views})\n   {}\n   {}\n",
            i + 1,
            e.id,
            e.title,
            e.who(),
            e.watch_url()
        ));
    }
    out
}

/* ------------------------------------------------------------------ rights */

/// What a source's terms permit. A closed set: an unknown value fails to
/// parse rather than being guessed at. The NonCommercial variants forbid
/// commercial use by construction, which `Rights::validate` enforces.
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

impl FromStr for License {
    type Err = Error;
    fn from_str(s: &str) -> Result<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "all-rights-reserved" | "arr" => Ok(License::AllRightsReserved),
            "public-domain" | "pd" => Ok(License::PublicDomain),
            "cc0" => Ok(License::Cc0),
            "cc-by" | "ccby" => Ok(License::CcBy),
            "cc-by-sa" | "ccbysa" => Ok(License::CcBySa),
            "cc-by-nc" | "ccbync" => Ok(License::CcByNc),
            "cc-by-nc-sa" | "ccbyncsa" => Ok(License::CcByNcSa),
            "unknown" => Ok(License::Unknown),
            other => Err(Error::Spec(format!(
                "unknown license {other}: all-rights-reserved, public-domain, cc0, cc-by, cc-by-sa, cc-by-nc, cc-by-nc-sa, unknown"
            ))),
        }
    }
}

impl fmt::Display for License {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

/// What a source may be used for. Analysis reads facts; PersonalDerivative
/// keeps a derived render private; Commercial and Redistribution are the two
/// permissive uses the rights guard exists to refuse when the license forbids
/// them. `Rights::validate` keeps the flags and this list in agreement.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Use {
    Analysis,
    PersonalDerivative,
    Commercial,
    Redistribution,
}

impl Use {
    pub fn all() -> &'static [Use] {
        &[
            Use::Analysis,
            Use::PersonalDerivative,
            Use::Commercial,
            Use::Redistribution,
        ]
    }

    pub fn name(self) -> &'static str {
        match self {
            Use::Analysis => "analysis",
            Use::PersonalDerivative => "personal-derivative",
            Use::Commercial => "commercial",
            Use::Redistribution => "redistribution",
        }
    }
}

impl FromStr for Use {
    type Err = Error;
    fn from_str(s: &str) -> Result<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "analysis" => Ok(Use::Analysis),
            "personal-derivative" | "personal" => Ok(Use::PersonalDerivative),
            "commercial" => Ok(Use::Commercial),
            "redistribution" | "redistribute" => Ok(Use::Redistribution),
            other => Err(Error::Spec(format!(
                "unknown use {other}: analysis, personal-derivative, commercial, redistribution"
            ))),
        }
    }
}

impl fmt::Display for Use {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

/// The rights of a pool entry, as written into the manifest. There is no
/// field for a permission that has no declaration: `allowedUses` is the
/// source of truth and the two booleans are its summary.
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
    /// A noncommercial license may never carry `commercialAllowed`, and the
    /// summary booleans must agree with `allowedUses`. The manifest is the
    /// input to the other media tools, so this is checked before it is
    /// written; `../_lean/Pool.lean` states the same rule.
    pub fn validate(&self) -> Result<()> {
        if self.license.noncommercial() && self.commercial_allowed {
            return Err(Error::Spec(format!(
                "{} licenses no commercial use, so commercialAllowed cannot be true",
                self.license
            )));
        }
        let commercial = self.allowed_uses.contains(&Use::Commercial);
        let redistribute = self.allowed_uses.contains(&Use::Redistribution);
        if commercial != self.commercial_allowed {
            return Err(Error::Spec(
                "commercialAllowed must match whether allowedUses contains commercial".into(),
            ));
        }
        if redistribute != self.redistribution_allowed {
            return Err(Error::Spec(
                "redistributionAllowed must match whether allowedUses contains redistribution"
                    .into(),
            ));
        }
        Ok(())
    }

    pub fn permits(&self, u: Use) -> bool {
        self.allowed_uses.contains(&u)
    }
}

/// A rights profile before its source and date are known: the Nix-declared
/// default (`media-yt.defaultRights`) with the command-line overrides on top.
/// Looks exactly like `Rights` minus the fields only the ingest can fill.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RightsDraft {
    pub license: License,
    #[serde(default)]
    pub rights_holder: Option<String>,
    #[serde(default)]
    pub terms_url: Option<String>,
    #[serde(default)]
    pub allowed_uses: Vec<Use>,
    #[serde(default)]
    pub commercial_allowed: bool,
    #[serde(default)]
    pub redistribution_allowed: bool,
    #[serde(default)]
    pub attribution: Option<String>,
    #[serde(default)]
    pub notes: Option<String>,
}

impl RightsDraft {
    pub fn into_rights(self, source: &str, acquired: &str) -> Rights {
        Rights {
            source: source.to_string(),
            license: self.license,
            rights_holder: self.rights_holder,
            terms_url: self.terms_url,
            acquired: acquired.to_string(),
            allowed_uses: self.allowed_uses,
            commercial_allowed: self.commercial_allowed,
            redistribution_allowed: self.redistribution_allowed,
            attribution: self.attribution,
            notes: self.notes,
        }
    }
}

/// The declared default rights profile, baked in by ../../default.nix.
pub fn default_rights() -> Result<RightsDraft> {
    serde_json::from_str(env!("MEDIA_YT_DEFAULT_RIGHTS"))
        .map_err(|e| Error::Shape(format!("default rights: {e}")))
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

/// The sidecar files `yt-dlp` writes beside the media, as ordinary paths.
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

/// A chapter marker from `yt-dlp`'s metadata, in whole seconds.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Chapter {
    #[serde(alias = "start_time")]
    pub start_seconds: f64,
    #[serde(alias = "end_time")]
    pub end_seconds: f64,
    pub title: String,
}

/// One ingested source in the media pool: the media, its metadata sidecars,
/// its chapters and its rights. `media-pool/v1` is the contract the audio,
/// edit, pipeline and stream tools read; `../_lean/Pool.lean` proves the
/// rights rule this record is held to.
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

impl Default for PoolManifest {
    fn default() -> Self {
        PoolManifest {
            schema: POOL_SCHEMA.to_string(),
            entries: Vec::new(),
        }
    }
}

impl PoolManifest {
    /// Read a manifest, or start an empty one when the file does not exist.
    pub fn load(path: &Path) -> Result<Self> {
        match fs::read_to_string(path) {
            Ok(text) => {
                let m: PoolManifest =
                    serde_json::from_str(&text).map_err(|e| Error::Shape(format!("pool: {e}")))?;
                if m.schema != POOL_SCHEMA {
                    return Err(Error::Shape(format!(
                        "pool schema is {} not {POOL_SCHEMA}",
                        m.schema
                    )));
                }
                Ok(m)
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(PoolManifest::default()),
            Err(e) => Err(Error::Io(format!("{}: {e}", path.display()))),
        }
    }

    pub fn save(&self, path: &Path) -> Result<()> {
        if let Some(parent) = path.parent() {
            if !parent.as_os_str().is_empty() {
                fs::create_dir_all(parent)
                    .map_err(|e| Error::Io(format!("{}: {e}", parent.display())))?;
            }
        }
        let json = serde_json::to_string_pretty(self)
            .map_err(|e| Error::Shape(format!("pool: {e}")))?;
        fs::write(path, format!("{json}\n")).map_err(|e| Error::Io(format!("{}: {e}", path.display())))
    }

    /// Insert or replace by id, keeping entries sorted by id so the file is
    /// stable across runs.
    pub fn upsert(&mut self, entry: PoolEntry) {
        match self.entries.iter_mut().find(|e| e.id == entry.id) {
            Some(slot) => *slot = entry,
            None => self.entries.push(entry),
        }
        self.entries.sort_by(|a, b| a.id.cmp(&b.id));
    }

    pub fn get(&self, id: &str) -> Option<&PoolEntry> {
        self.entries.iter().find(|e| e.id == id)
    }
}

/* ------------------------------------------------------------------- fetch */

/// Which metadata sidecars a download should write, and the one audio and
/// section option. An empty `Fetch` writes nothing extra, matching the
/// pre-ingest behaviour of `download`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Fetch {
    pub audio_format: Option<String>,
    pub write_info_json: bool,
    pub write_thumbnail: bool,
    pub write_subs: bool,
    pub write_auto_subs: bool,
    pub sub_langs: Option<String>,
    pub section: Option<String>,
}

/// The audio containers `--audio-format` accepts; `m4a` is the default.
pub const AUDIO_FORMATS: &[&str] = &["m4a", "opus", "mp3", "wav", "flac"];

/* ---------------------------------------------------------------- commands */

fn run_yt_dlp(args: &[String]) -> Result<String> {
    let out = Command::new(YT_DLP)
        .args(args)
        .output()
        .map_err(|e| Error::Io(format!("yt-dlp: {e}")))?;
    if !out.status.success() {
        return Err(Error::Io(format!(
            "yt-dlp exited {}: {}",
            out.status,
            String::from_utf8_lossy(&out.stderr).trim()
        )));
    }
    Ok(String::from_utf8_lossy(&out.stdout).into_owned())
}

pub fn info_args(url: &str) -> Vec<String> {
    vec![
        "--dump-single-json".into(),
        "--skip-download".into(),
        "--no-playlist".into(),
        "--no-warnings".into(),
        url.to_string(),
    ]
}

pub fn fetch_info(url: &str) -> Result<(String, Info)> {
    let all = providers()?;
    let (provider, _) = provider_for(url, &all)?;
    let raw = run_yt_dlp(&info_args(url))?;
    let info = parse_info(&raw)?;
    Ok((provider.to_string(), info))
}

pub fn url_args(url: &str, quality: Quality, audio_only: bool) -> Vec<String> {
    let q = if audio_only { Quality::Audio } else { quality };
    let mut args: Vec<String> = vec![
        "--get-url".into(),
        "--no-playlist".into(),
        "--no-warnings".into(),
        "-f".into(),
        q.selector().into(),
    ];
    if q.is_audio() || audio_only {
        args.push("--audio-format".into());
        args.push("m4a".into());
        args.push("--ffmpeg-location".into());
        args.push(FFMPEG.to_string());
    }
    args.push(url.to_string());
    args
}

pub fn resolve_urls(url: &str, quality: Quality, audio_only: bool) -> Result<Vec<String>> {
    let all = providers()?;
    provider_for(url, &all)?;
    let raw = run_yt_dlp(&url_args(url, quality, audio_only))?;
    Ok(raw
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(str::to_string)
        .collect())
}

/// The yt-dlp argument vector for a download. Everything is an argument, so
/// no shell is involved; the sidecar flags come from `Fetch` and the audio
/// container is validated against `AUDIO_FORMATS` before it is used.
pub fn download_args(
    url: &str,
    out_dir: &str,
    quality: Quality,
    audio_only: bool,
    name: Option<&str>,
    playlist: bool,
    fetch: &Fetch,
) -> Result<Vec<String>> {
    let q = if audio_only { Quality::Audio } else { quality };
    let mut args: Vec<String> = vec![
        "--no-warnings".into(),
        "--no-progress".into(),
        "--print".into(),
        "after_move:filepath".into(),
        "-P".into(),
        out_dir.to_string(),
        "-f".into(),
        q.selector().into(),
    ];
    if !playlist {
        args.push("--no-playlist".into());
    }
    let fmt = fetch
        .audio_format
        .clone()
        .unwrap_or_else(|| "m4a".into())
        .to_ascii_lowercase();
    if !AUDIO_FORMATS.contains(&fmt.as_str()) {
        return Err(Error::Spec(format!(
            "unknown audio format {fmt}: {}",
            AUDIO_FORMATS.join(", ")
        )));
    }
    if q.is_audio() || audio_only {
        args.push("-x".into());
        args.push("--audio-format".into());
        args.push(fmt);
        args.push("--ffmpeg-location".into());
        args.push(FFMPEG.to_string());
    } else {
        args.push("--merge-output-format".into());
        args.push("mp4".into());
        args.push("--ffmpeg-location".into());
        args.push(FFMPEG.to_string());
    }
    if fetch.write_info_json {
        args.push("--write-info-json".into());
    }
    if fetch.write_thumbnail {
        args.push("--write-thumbnail".into());
    }
    if fetch.write_subs || fetch.write_auto_subs {
        if fetch.write_auto_subs {
            args.push("--write-auto-subs".into());
        }
        if fetch.write_subs {
            args.push("--write-subs".into());
        }
        args.push("--sub-langs".into());
        args.push(fetch.sub_langs.clone().unwrap_or_else(|| "en".into()));
        args.push("--convert-subs".into());
        args.push("srt".into());
        args.push("--ffmpeg-location".into());
        args.push(FFMPEG.to_string());
    }
    if let Some(section) = &fetch.section {
        let section = section.trim();
        if section.is_empty() || !section.contains('-') {
            return Err(Error::Spec(format!(
                "section must be START-END (seconds or HH:MM:SS), got {section:?}"
            )));
        }
        args.push("--download-sections".into());
        args.push(if section.starts_with('*') {
            section.to_string()
        } else {
            format!("*{section}")
        });
    }
    let template = match name {
        Some(n) if !n.trim().is_empty() => format!("{n}.%(ext)s"),
        _ => "%(title).120s [%(id)s].%(ext)s".into(),
    };
    args.push("-o".into());
    args.push(template);
    args.push(url.to_string());
    Ok(args)
}

pub fn parse_download_path(stdout: &str) -> Option<PathBuf> {
    stdout
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .next_back()
        .map(PathBuf::from)
}

pub fn download(
    url: &str,
    out_dir: &Path,
    quality: Quality,
    audio_only: bool,
    name: Option<&str>,
    playlist: bool,
    fetch: &Fetch,
) -> Result<PathBuf> {
    let all = providers()?;
    provider_for(url, &all)?;
    fs::create_dir_all(out_dir).map_err(|e| Error::Io(format!("{}: {e}", out_dir.display())))?;
    let out = out_dir.to_string_lossy().into_owned();
    let raw = run_yt_dlp(&download_args(
        url, &out, quality, audio_only, name, playlist, fetch,
    )?)?;
    let path = parse_download_path(&raw)
        .ok_or_else(|| Error::Shape("yt-dlp printed no output path".into()))?;
    if !path.exists() {
        return Err(Error::Io(format!(
            "yt-dlp reported {} but it does not exist",
            path.display()
        )));
    }
    Ok(path)
}

/* ------------------------------------------------------------------ ingest */

/// The `yt-dlp --dump-single-json` call used to read a source's metadata and
/// chapters. `info_args` is kept separate so `ingest` reuses the same shape
/// the `info` command shows.
fn ingest_info(url: &str) -> Result<Info> {
    let raw = run_yt_dlp(&info_args(url))?;
    parse_info(&raw)
}

/// A stable, slug-shaped id for a pool entry: the extractor id lowercased
/// with every run of non-alphanumerics collapsed to a dash.
pub fn slug(id: &str) -> String {
    let mut out = String::with_capacity(id.len());
    let mut dash = false;
    for c in id.chars() {
        if c.is_ascii_alphanumeric() {
            out.push(c.to_ascii_lowercase());
            dash = false;
        } else if !dash {
            out.push('-');
            dash = true;
        }
    }
    out.trim_matches('-').to_string()
}

/// `YYYY-MM-DD` in UTC, without a date crate: days since the epoch to the
/// civil date by Howard Hinnant's algorithm.
pub fn today_iso() -> String {
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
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

/// The sidecars yt-dlp wrote beside `media`, discovered by the media's own
/// stem so a title with spaces or unicode needs no guessing.
fn collect_sidecars(media: &Path) -> Sidecars {
    let dir = media.parent().unwrap_or_else(|| Path::new("."));
    let stem = media
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_default();
    let prefix = format!("{stem}.");
    let mut sidecars = Sidecars::default();
    let Ok(rd) = fs::read_dir(dir) else {
        return sidecars;
    };
    for entry in rd.flatten() {
        let path = entry.path();
        let name = path
            .file_name()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_default();
        if !name.starts_with(&prefix) {
            continue;
        }
        let display = path.display().to_string();
        if name.ends_with(".info.json") {
            sidecars.info_json = Some(display);
        } else {
            match path.extension().and_then(|e| e.to_str()) {
                Some("srt" | "vtt" | "ass") => sidecars.subtitles.push(display),
                Some("webp" | "jpg" | "png") => sidecars.thumbnail = Some(display),
                _ => {}
            }
        }
    }
    sidecars.subtitles.sort();
    sidecars
}

/// Ingest one source into the media pool: download the media and its
/// sidecars, hash the media, attach the rights profile, and upsert the entry
/// into `<pool>/media-pool.json`. The host gate runs before yt-dlp starts.
#[allow(clippy::too_many_arguments)]
pub fn ingest(
    url: &str,
    pool_dir: &Path,
    quality: Quality,
    audio_only: bool,
    name: Option<&str>,
    playlist: bool,
    fetch: &Fetch,
    draft: &RightsDraft,
) -> Result<(PathBuf, PoolEntry)> {
    let all = providers()?;
    let (provider, _) = provider_for(url, &all)?;
    let info = ingest_info(url)?;
    fs::create_dir_all(pool_dir)
        .map_err(|e| Error::Io(format!("{}: {e}", pool_dir.display())))?;
    let media_path = download(url, pool_dir, quality, audio_only, name, playlist, fetch)?;
    let meta = fs::metadata(&media_path)
        .map_err(|e| Error::Io(format!("{}: {e}", media_path.display())))?;
    let digest = sha256::file_hex(&media_path)
        .map_err(|e| Error::Io(format!("{}: {e}", media_path.display())))?;
    let acquired = today_iso();
    let rights = draft.clone().into_rights(url, &acquired);
    rights.validate()?;
    let entry = PoolEntry {
        id: slug(&info.id),
        source: url.to_string(),
        provider: provider.to_string(),
        title: info.title.clone(),
        uploader: info.uploader.clone().or_else(|| info.channel.clone()),
        duration_seconds: info.duration,
        rights,
        media: MediaFile {
            path: media_path.display().to_string(),
            ext: media_path
                .extension()
                .map(|e| e.to_string_lossy().into_owned())
                .unwrap_or_default(),
            bytes: meta.len(),
            sha256: digest,
        },
        sidecars: collect_sidecars(&media_path),
        chapters: info.chapters,
        created: acquired,
    };
    let manifest_path = pool_dir.join("media-pool.json");
    let mut manifest = PoolManifest::load(&manifest_path)?;
    manifest.upsert(entry.clone());
    manifest.save(&manifest_path)?;
    Ok((manifest_path, entry))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_providers() -> BTreeMap<String, Provider> {
        parse_providers(
            r#"{"youtube":{"hosts":["youtube.com","*.youtube.com","youtu.be","*.googlevideo.com"]}}"#,
        )
        .unwrap()
    }

    #[test]
    fn hosts_are_extracted_and_declared_only() {
        let all = sample_providers();
        assert_eq!(host_of("https://www.youtube.com/watch?v=x").unwrap(), "www.youtube.com");
        assert_eq!(host_of("https://youtu.be/x?t=1").unwrap(), "youtu.be");
        assert_eq!(host_of("https://user@Music.YouTube.com:443/x").unwrap(), "music.youtube.com");
        assert!(host_of("http://www.youtube.com/x").is_err());
        assert!(provider_for("https://www.youtube.com/watch?v=x", &all).is_ok());
        assert!(provider_for("https://evilyoutube.com/x", &all).is_err());
        assert!(provider_for("https://youtube.com.evil.example/x", &all).is_err());
        assert!(provider_for("https://example.com/x", &all).is_err());
    }

    #[test]
    fn wildcard_matches_a_proper_subdomain_only() {
        assert!(host_matches("*.youtube.com", "www.youtube.com"));
        assert!(host_matches("*.youtube.com", "music.youtube.com"));
        assert!(!host_matches("*.youtube.com", "youtube.com"));
        assert!(!host_matches("*.youtube.com", "evilyoutube.com"));
        assert!(host_matches("youtube.com", "youtube.com"));
        assert!(!host_matches("youtube.com", "www.youtube.com"));
        assert!(allowed_host(&["*.youtube.com".into()], "www.youtube.com"));
        assert!(!allowed_host(&[], "www.youtube.com"));
    }

    #[test]
    fn fixture_parses_into_the_typed_info() {
        let raw = include_str!("../fixtures/youtube-info.json");
        let info = parse_info(raw).unwrap();
        assert_eq!(info.id, "jNQXAC9IVRw");
        assert_eq!(info.title, "Me at the zoo");
        assert_eq!(info.uploader.as_deref(), Some("jawed"));
        assert_eq!(info.duration, Some(19.0));
        assert_eq!(info.extractor.as_deref(), Some("youtube"));
        assert!(info.formats.len() >= 20);
        let audio = info
            .formats
            .iter()
            .find(|f| f.format_id.as_deref() == Some("251-drc"))
            .expect("the fixture has the medium audio format");
        assert_eq!(audio.ext.as_deref(), Some("webm"));
        assert_eq!(audio.acodec.as_deref(), Some("opus"));
        assert!(audio.bytes().is_some());
        assert!(describe_info(&info).contains("Me at the zoo"));
        assert!(describe_formats(&info).contains("251-drc"));
    }

    #[test]
    fn chapters_parse_from_the_metadata() {
        let info = parse_info(
            r#"{"id":"x","title":"t","chapters":[
                {"start_time":0.0,"end_time":12.5,"title":"Intro"},
                {"start_time":12.5,"end_time":45.0,"title":"Verse"}]}"#,
        )
        .unwrap();
        assert_eq!(info.chapters.len(), 2);
        assert_eq!(info.chapters[0].title, "Intro");
        assert_eq!(info.chapters[1].start_seconds, 12.5);
        assert_eq!(info.chapters[1].end_seconds, 45.0);
    }

    #[test]
    fn null_lists_read_as_empty() {
        let info = parse_info(r#"{"id":"x","title":"t","formats":null,"chapters":null}"#).unwrap();
        assert!(info.formats.is_empty());
        assert!(info.chapters.is_empty());
        let page = parse_search(r#"{"entries":null}"#).unwrap();
        assert!(page.entries.is_empty());
    }

    #[test]
    fn qualities_parse_and_map_to_selectors() {
        assert_eq!("best".parse::<Quality>().unwrap(), Quality::Best);
        assert_eq!("1080p".parse::<Quality>().unwrap(), Quality::Fhd1080);
        assert_eq!("720".parse::<Quality>().unwrap(), Quality::Hd720);
        assert_eq!("audio".parse::<Quality>().unwrap(), Quality::Audio);
        assert!("8k".parse::<Quality>().is_err());
        assert_eq!(Quality::Fhd1080.selector(), "bestvideo[height<=1080]+bestaudio/best[height<=1080]");
        assert_eq!(Quality::Audio.selector(), "bestaudio/best");
        assert!(Quality::Audio.is_audio());
        assert!(!Quality::Best.is_audio());
    }

    #[test]
    fn download_arguments_are_typed_and_never_shell() {
        let args = download_args(
            "https://www.youtube.com/watch?v=x",
            "out",
            Quality::Hd720,
            false,
            Some("clip"),
            false,
            &Fetch::default(),
        )
        .unwrap();
        assert!(args.contains(&"--no-playlist".to_string()));
        assert!(args.contains(&"--merge-output-format".to_string()));
        assert!(args.contains(&"clip.%(ext)s".to_string()));
        assert_eq!(args.last().map(String::as_str), Some("https://www.youtube.com/watch?v=x"));
        let audio = download_args(
            "https://youtu.be/x",
            "out",
            Quality::Best,
            true,
            None,
            true,
            &Fetch::default(),
        )
        .unwrap();
        assert!(!audio.contains(&"--no-playlist".to_string()));
        assert!(audio.contains(&"-x".to_string()));
        assert!(audio.contains(&"--audio-format".to_string()));
        assert!(audio.iter().any(|a| a.contains("%(id)s")));
    }

    #[test]
    fn download_sidecars_and_sections_are_typed() {
        let fetch = Fetch {
            audio_format: Some("opus".into()),
            write_info_json: true,
            write_thumbnail: true,
            write_subs: true,
            write_auto_subs: false,
            sub_langs: Some("en,es".into()),
            section: Some("90-150".into()),
        };
        let args = download_args(
            "https://youtu.be/x",
            "out",
            Quality::Audio,
            true,
            None,
            false,
            &fetch,
        )
        .unwrap();
        for flag in [
            "--write-info-json",
            "--write-thumbnail",
            "--write-subs",
            "--convert-subs",
            "--download-sections",
        ] {
            assert!(args.contains(&flag.to_string()), "missing {flag}");
        }
        assert!(args.contains(&"opus".to_string()));
        assert!(args.contains(&"en,es".to_string()));
        assert!(args.contains(&"*90-150".to_string()));

        // A bad container or a malformed section is refused before yt-dlp runs.
        let bad_format = Fetch {
            audio_format: Some("aiff".into()),
            ..Fetch::default()
        };
        assert!(download_args(
            "https://youtu.be/x",
            "out",
            Quality::Audio,
            true,
            None,
            false,
            &bad_format
        )
        .is_err());
        let bad_section = Fetch {
            section: Some("nonsense".into()),
            ..Fetch::default()
        };
        assert!(download_args(
            "https://youtu.be/x",
            "out",
            Quality::Audio,
            true,
            None,
            false,
            &bad_section
        )
        .is_err());
    }

    #[test]
    fn licenses_and_uses_parse_by_name() {
        assert_eq!(
            "all-rights-reserved".parse::<License>().unwrap(),
            License::AllRightsReserved
        );
        assert_eq!("cc-by-nc".parse::<License>().unwrap(), License::CcByNc);
        assert!(License::CcByNc.noncommercial());
        assert!(!License::CcBy.noncommercial());
        assert!("proprietary".parse::<License>().is_err());
        assert_eq!(
            "personal-derivative".parse::<Use>().unwrap(),
            Use::PersonalDerivative
        );
        assert_eq!("redistribution".parse::<Use>().unwrap(), Use::Redistribution);
        assert!("sublicense".parse::<Use>().is_err());
    }

    fn arr_rights() -> Rights {
        Rights {
            source: "https://www.youtube.com/watch?v=x".into(),
            license: License::AllRightsReserved,
            rights_holder: Some("Fouzia".into()),
            terms_url: None,
            acquired: "2026-12-23".into(),
            allowed_uses: vec![Use::Analysis, Use::PersonalDerivative],
            commercial_allowed: false,
            redistribution_allowed: false,
            attribution: None,
            notes: None,
        }
    }

    #[test]
    fn rights_validate_the_summary_flags_against_the_uses() {
        assert!(arr_rights().validate().is_ok());
        assert!(arr_rights().permits(Use::Analysis));
        assert!(!arr_rights().permits(Use::Commercial));

        // A commercial use without the flag, and a flag without the use, are
        // both refused.
        let mut missing_flag = arr_rights();
        missing_flag.allowed_uses.push(Use::Commercial);
        assert!(missing_flag.validate().is_err());
        let mut stray_flag = arr_rights();
        stray_flag.commercial_allowed = true;
        assert!(stray_flag.validate().is_err());

        // A noncommercial license can never carry commercial use.
        let mut nc = arr_rights();
        nc.license = License::CcByNc;
        nc.allowed_uses.push(Use::Commercial);
        nc.commercial_allowed = true;
        assert!(nc.validate().is_err());
    }

    #[test]
    fn pool_manifest_round_trips_and_upserts_by_id() {
        let entry = PoolEntry {
            id: slug("jNQXAC9IVRw"),
            source: "https://www.youtube.com/watch?v=jNQXAC9IVRw".into(),
            provider: "youtube".into(),
            title: "Me at the zoo".into(),
            uploader: Some("jawed".into()),
            duration_seconds: Some(19.0),
            rights: arr_rights(),
            media: MediaFile {
                path: "out/me-at-the-zoo.m4a".into(),
                ext: "m4a".into(),
                bytes: 123,
                sha256: sha256::hex(b"me at the zoo"),
            },
            sidecars: Sidecars {
                info_json: Some("out/me-at-the-zoo.info.json".into()),
                thumbnail: None,
                subtitles: vec!["out/me-at-the-zoo.en.srt".into()],
            },
            chapters: vec![Chapter {
                start_seconds: 0.0,
                end_seconds: 19.0,
                title: "Intro".into(),
            }],
            created: "2026-12-23".into(),
        };
        let mut manifest = PoolManifest::default();
        manifest.upsert(entry.clone());
        manifest.upsert(entry.clone());
        assert_eq!(manifest.entries.len(), 1);
        let json = serde_json::to_string_pretty(&manifest).unwrap();
        let back: PoolManifest = serde_json::from_str(&json).unwrap();
        assert_eq!(back, manifest);
        assert_eq!(back.get("jnqxac9ivrw").map(|e| e.title.as_str()), Some("Me at the zoo"));
        assert_eq!(back.schema, POOL_SCHEMA);
    }

    #[test]
    fn slug_and_date_are_well_formed() {
        assert_eq!(slug("jNQXAC9IVRw"), "jnqxac9ivrw");
        assert_eq!(slug("A B/C__D"), "a-b-c-d");
        assert_eq!(slug("--x--"), "x");
        let today = today_iso();
        assert_eq!(today.len(), 10);
        assert_eq!(&today[4..5], "-");
        assert_eq!(&today[7..8], "-");
        assert_eq!(civil_from_days(0), (1970, 1, 1));
        assert_eq!(civil_from_days(19_723), (2024, 1, 1));
    }

    #[test]
    fn download_path_is_the_last_printed_line() {
        let p = parse_download_path("warning line\n/out/clip.mp4\n").unwrap();
        assert_eq!(p, PathBuf::from("/out/clip.mp4"));
        assert!(parse_download_path("\n \n").is_none());
    }

    #[test]
    fn search_fixture_parses_and_arguments_are_typed() {
        let raw = include_str!("../fixtures/youtube-search.json");
        let page = parse_search(raw).unwrap();
        assert_eq!(page.entries.len(), 3);
        let first = &page.entries[0];
        assert_eq!(first.id, "jNQXAC9IVRw");
        assert_eq!(first.title, "Me at the zoo");
        assert_eq!(first.uploader.as_deref(), Some("jawed"));
        assert_eq!(first.duration, Some(19.0));
        assert_eq!(
            first.watch_url(),
            "https://www.youtube.com/watch?v=jNQXAC9IVRw"
        );
        assert!(describe_search(&page).contains("Me at the zoo"));
        let args = search_args("me at the zoo", 3).unwrap();
        assert!(args.contains(&"--flat-playlist".to_string()));
        assert_eq!(args.last().map(String::as_str), Some("ytsearch3:me at the zoo"));
        assert!(search_args(" ", 3).is_err());
        assert!(search_args("x", 0).is_err());
        assert!(search_args("x", MAX_SEARCH_LIMIT + 1).is_err());
    }
}
