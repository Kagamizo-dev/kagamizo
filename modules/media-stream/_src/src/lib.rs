//! Camera/phone ingest, HLS packaging, a small static HTTP server and the
//! open-in-player collaboration command (modules/media-stream).
//!
//! FFmpeg is pinned by Nix and invoked directly as an argument vector. The
//! HTTP server is std-only Rust: path resolution rejects `.`/`..`/`%`/`\`
//! segments exactly as Lean's `safePath` states, and byte ranges are clamped
//! to the file length as `clipRange` states. The tests generate a synthetic
//! clip, package it to HLS, probe it, serve it over a loopback socket and
//! exercise GET, HEAD, Range and a traversal attempt without a network.

use serde::Serialize;
use std::collections::BTreeMap;
use std::fmt;
use std::fs;
use std::io::{BufRead, BufReader, Read, Seek, SeekFrom, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::str::FromStr;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;

pub const FFMPEG: &str = env!("FFMPEG");
pub const FFPROBE: &str = env!("FFPROBE");
pub const XDG_OPEN: &str = env!("XDG_OPEN");
pub const MPV: &str = env!("MPV");
pub const MEDIAMTX: &str = env!("MEDIAMTX");

pub fn default_bind() -> &'static str {
    env!("MEDIA_STREAM_BIND")
}
pub fn default_port() -> u16 {
    env!("MEDIA_STREAM_PORT")
        .parse()
        .expect("MEDIA_STREAM_PORT")
}
pub fn default_segment_seconds() -> u32 {
    env!("MEDIA_STREAM_SEGMENT_SECONDS")
        .parse()
        .expect("MEDIA_STREAM_SEGMENT_SECONDS")
}
pub fn default_out_dir() -> &'static str {
    env!("MEDIA_STREAM_OUT_DIR")
}
pub fn default_player() -> &'static str {
    env!("MEDIA_STREAM_PLAYER")
}
pub fn default_rtsp_port() -> u16 {
    env!("MEDIA_STREAM_RTSP_PORT").parse().expect("RTSP_PORT")
}
pub fn default_rtmp_port() -> u16 {
    env!("MEDIA_STREAM_RTMP_PORT").parse().expect("RTMP_PORT")
}
pub fn default_hls_port() -> u16 {
    env!("MEDIA_STREAM_HLS_PORT").parse().expect("HLS_PORT")
}
pub fn default_webrtc_port() -> u16 {
    env!("MEDIA_STREAM_WEBRTC_PORT").parse().expect("WEBRTC_PORT")
}
pub fn default_srt_port() -> u16 {
    env!("MEDIA_STREAM_SRT_PORT").parse().expect("SRT_PORT")
}

/* ------------------------------------------------------------------ ingest */

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct IngestPorts {
    pub bind: String,
    pub rtsp: u16,
    pub rtmp: u16,
    pub hls: u16,
    pub webrtc: u16,
    pub srt: u16,
}

impl IngestPorts {
    pub fn endpoints(&self) -> Vec<String> {
        vec![
            format!("rtsp://{}:{}/<stream>", self.bind, self.rtsp),
            format!("rtmp://{}:{}/<stream>", self.bind, self.rtmp),
            format!("srt://{}:{}?streamid=publish:<stream>", self.bind, self.srt),
            format!("http://{}:{}/<stream>/index.m3u8", self.bind, self.hls),
            format!("http://{}:{}/<stream>/", self.bind, self.webrtc),
        ]
    }
}

/// The declared ingest server (pinned MediaMTX): RTSP, RTMP, SRT, HLS and
/// WebRTC listen on the chosen bind/ports and any path name is accepted for
/// publishing. Generated as data, no shell wrapper.
pub fn ingest_config(p: &IngestPorts) -> String {
    format!(
        "logLevel: info\nrtsp: yes\nrtspAddress: {}:{}\nrtmp: yes\nrtmpAddress: {}:{}\nhls: yes\nhlsAddress: {}:{}\nwebrtc: yes\nwebrtcAddress: {}:{}\nsrt: yes\nsrtAddress: {}:{}\npaths:\n  all_others:\n",
        p.bind, p.rtsp, p.bind, p.rtmp, p.bind, p.hls, p.bind, p.webrtc, p.bind, p.srt
    )
}

pub fn write_ingest_config(p: &IngestPorts, path: &Path) -> Result<()> {
    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent)
                .map_err(|e| Error::Io(format!("{}: {e}", parent.display())))?;
        }
    }
    fs::write(path, ingest_config(p))
        .map_err(|e| Error::Io(format!("{}: {e}", path.display())))
}

pub fn run_ingest(p: &IngestPorts, config_path: &Path, check_only: bool) -> Result<()> {
    write_ingest_config(p, config_path)?;
    if check_only {
        let out = Command::new(MEDIAMTX)
            .arg(format!("--validate-conf={}", config_path.display()))
            .output()
            .map_err(|e| Error::Io(format!("mediamtx: {e}")))?;
        if !out.status.success() {
            return Err(Error::Io(format!(
                "mediamtx rejected config: {}",
                String::from_utf8_lossy(&out.stderr).trim()
            )));
        }
        println!("{}", config_path.display());
        return Ok(());
    }
    for e in p.endpoints() {
        println!("{e}");
    }
    let status = Command::new(MEDIAMTX)
        .arg(config_path)
        .status()
        .map_err(|e| Error::Io(format!("mediamtx: {e}")))?;
    if !status.success() {
        return Err(Error::Io(format!("mediamtx exited {status}")));
    }
    Ok(())
}

/* ------------------------------------------------------------------ errors */

#[derive(Debug)]
pub enum Error {
    Io(String),
    Shape(String),
    Spec(String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Io(m) => write!(f, "{m}"),
            Error::Shape(m) => write!(f, "unexpected shape: {m}"),
            Error::Spec(m) => write!(f, "{m}"),
        }
    }
}

impl std::error::Error for Error {}

pub type Result<T> = std::result::Result<T, Error>;

/* ------------------------------------------------------------------- input */

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum InputKind {
    File,
    Camera,
    Http,
    Hls,
    Rtsp,
    Rtmp,
    Rtmps,
    Srt,
}

/// Classify an input string. Local paths become File, `/dev/video*` or an
/// explicit camera flag becomes Camera, and only the declared network schemes
/// are accepted (never an arbitrary protocol string).
pub fn classify_input(input: &str, camera: bool) -> Result<InputKind> {
    let s = input.trim();
    if s.is_empty() {
        return Err(Error::Spec("input is empty".into()));
    }
    if camera || s.starts_with("/dev/video") {
        if camera || s.starts_with('/') {
            return Ok(InputKind::Camera);
        }
    }
    if let Some((scheme, _)) = s.split_once("://") {
        return match scheme.to_ascii_lowercase().as_str() {
            "http" => Ok(InputKind::Http),
            "https" => Ok(InputKind::Hls),
            "hls" => Ok(InputKind::Hls),
            "rtsp" => Ok(InputKind::Rtsp),
            "rtmp" => Ok(InputKind::Rtmp),
            "rtmps" => Ok(InputKind::Rtmps),
            "srt" => Ok(InputKind::Srt),
            other => Err(Error::Spec(format!(
                "unsupported input scheme {other}: file, camera, http(s), hls, rtsp, rtmp(s), srt"
            ))),
        };
    }
    if s.starts_with('/') || s.starts_with("./") || s.starts_with("../") || Path::new(s).exists() {
        return Ok(InputKind::File);
    }
    Err(Error::Spec(format!(
        "input {s} is neither an existing file, /dev/video*, nor a supported URL"
    )))
}

/* --------------------------------------------------------------- packaging */

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct PackageResult {
    pub dir: PathBuf,
    pub playlist: PathBuf,
    pub segments: usize,
    pub segment_seconds: u32,
    pub input: String,
    pub kind: InputKind,
}

pub fn absolute_dir(dir: &Path) -> Result<PathBuf> {
    if dir.is_absolute() {
        Ok(dir.to_path_buf())
    } else {
        std::env::current_dir()
            .map(|c| c.join(dir))
            .map_err(|e| Error::Io(format!("current dir: {e}")))
    }
}

pub fn package_args(
    input: &str,
    kind: &InputKind,
    out_dir: &Path,
    segment_seconds: u32,
    duration: Option<u32>,
) -> Result<Vec<String>> {
    if segment_seconds == 0 {
        return Err(Error::Spec("segment seconds must be positive".into()));
    }
    let dir = absolute_dir(out_dir)?;
    let playlist = dir.join("index.m3u8");
    let segment_pattern = dir.join("seg-%05d.ts");
    let mut args: Vec<String> = vec![
        "-y".into(),
        "-hide_banner".into(),
        "-loglevel".into(),
        "error".into(),
    ];
    if *kind == InputKind::Camera {
        args.push("-f".into());
        args.push("v4l2".into());
    }
    args.push("-i".into());
    args.push(input.to_string());
    if let Some(secs) = duration {
        args.push("-t".into());
        args.push(secs.to_string());
    }
    args.extend(
        [
            "-c:v",
            "libx264",
            "-preset",
            "veryfast",
            "-crf",
            "23",
            "-pix_fmt",
            "yuv420p",
            "-force_key_frames",
        ]
        .iter()
        .map(|s| s.to_string()),
    );
    args.push(format!("expr:gte(t,n_forced*{segment_seconds})"));
    args.extend(
        [
            "-c:a",
            "aac",
            "-b:a",
            "128k",
            "-ac",
            "2",
            "-f",
            "hls",
            "-hls_time",
        ]
        .iter()
        .map(|s| s.to_string()),
    );
    args.push(segment_seconds.to_string());
    args.push("-hls_playlist_type".into());
    args.push("vod".into());
    args.push("-hls_segment_filename".into());
    args.push(segment_pattern.to_string_lossy().into_owned());
    args.push(playlist.to_string_lossy().into_owned());
    Ok(args)
}

pub fn package(
    input: &str,
    camera: bool,
    out_dir: &Path,
    segment_seconds: u32,
    duration: Option<u32>,
) -> Result<PackageResult> {
    let kind = classify_input(input, camera)?;
    if kind == InputKind::File && !Path::new(input).exists() {
        return Err(Error::Io(format!("no such input file: {input}")));
    }
    let dir = absolute_dir(out_dir)?;
    fs::create_dir_all(&dir).map_err(|e| Error::Io(format!("{}: {e}", dir.display())))?;
    let args = package_args(input, &kind, &dir, segment_seconds, duration)?;
    let out = Command::new(FFMPEG)
        .args(&args)
        .output()
        .map_err(|e| Error::Io(format!("ffmpeg: {e}")))?;
    if !out.status.success() {
        return Err(Error::Io(format!(
            "ffmpeg exited {}: {}",
            out.status,
            String::from_utf8_lossy(&out.stderr).trim()
        )));
    }
    let playlist = dir.join("index.m3u8");
    let text = fs::read_to_string(&playlist)
        .map_err(|e| Error::Io(format!("{}: {e}", playlist.display())))?;
    if !text.starts_with("#EXTM3U") {
        return Err(Error::Shape(format!(
            "{} is not an m3u8 playlist",
            playlist.display()
        )));
    }
    let segments = text
        .lines()
        .filter(|l| !l.starts_with('#') && l.ends_with(".ts"))
        .count();
    if segments == 0 {
        return Err(Error::Shape("playlist has no segments".into()));
    }
    Ok(PackageResult {
        dir,
        playlist,
        segments,
        segment_seconds,
        input: input.to_string(),
        kind,
    })
}

/* ------------------------------------------------------------- HTTP server */

/// A request path is turned into safe, non-empty segments. Anything with a
/// parent, current-directory, percent or backslash segment is refused; the
/// Lean `safePath` states that a returned path never contains `..`.
pub fn safe_segments(target: &str) -> Result<Vec<String>> {
    let path = target.split('?').next().unwrap_or("");
    let path = path.split('#').next().unwrap_or("");
    if !path.starts_with('/') {
        return Err(Error::Spec("request target must start with /".into()));
    }
    let mut segs = Vec::new();
    for raw in path.split('/') {
        if raw.is_empty() {
            continue;
        }
        if raw == "." || raw == ".." || raw.contains('%') || raw.contains('\\') || raw.contains('\0')
        {
            return Err(Error::Spec(format!("unsafe path segment {raw:?}")));
        }
        segs.push(raw.to_string());
    }
    Ok(segs)
}

pub fn resolve_path(root: &Path, target: &str) -> Result<PathBuf> {
    let segs = safe_segments(target)?;
    let mut p = root.to_path_buf();
    for s in segs {
        p.push(s);
    }
    Ok(p)
}

/// Clamp an inclusive byte range `[start, end]` to `[0, len - 1]`. Lean's
/// `clipRange` proves both returned ends never exceed `len`.
pub fn clip_range(len: u64, start: u64, end_inclusive: u64) -> (u64, u64) {
    let top = len.saturating_sub(1);
    (start.min(top), end_inclusive.min(top))
}

/// Parse one `Range: bytes=...` header into an inclusive `(start, end)` clamp.
/// Returns `Ok(None)` for no header and `Err` for malformed/unsatisfiable.
pub fn parse_range(len: u64, header: Option<&str>) -> Result<Option<(u64, u64)>> {
    let Some(h) = header else {
        return Ok(None);
    };
    let spec = h
        .trim()
        .strip_prefix("bytes=")
        .ok_or_else(|| Error::Spec(format!("unsupported Range: {h}")))?;
    if spec.contains(',') {
        return Err(Error::Spec("multi-range requests are not supported".into()));
    }
    let (a, b) = spec
        .split_once('-')
        .ok_or_else(|| Error::Spec(format!("bad Range: {h}")))?;
    if len == 0 {
        return Err(Error::Spec("empty file has no satisfiable range".into()));
    }
    let (start, end_excl) = if a.is_empty() {
        let suffix: u64 = b
            .parse()
            .map_err(|_| Error::Spec(format!("bad Range: {h}")))?;
        if suffix == 0 {
            return Err(Error::Spec("zero-length suffix range".into()));
        }
        (len.saturating_sub(suffix), len)
    } else {
        let start: u64 = a
            .parse()
            .map_err(|_| Error::Spec(format!("bad Range: {h}")))?;
        let end_excl = if b.is_empty() {
            len
        } else {
            let end_incl: u64 = b
                .parse()
                .map_err(|_| Error::Spec(format!("bad Range: {h}")))?;
            if end_incl < start {
                return Err(Error::Spec(format!("inverted Range: {h}")));
            }
            end_incl + 1
        };
        (start, end_excl)
    };
    if start >= len {
        return Err(Error::Spec("range starts past end of file".into()));
    }
    let end_incl = end_excl.saturating_sub(1);
    let (clamped_start, clamped_end) = clip_range(len, start, end_incl);
    Ok(Some((clamped_start, clamped_end)))
}

pub fn mime_for(path: &Path) -> &'static str {
    match path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase()
        .as_str()
    {
        "m3u8" => "application/vnd.apple.mpegurl",
        "ts" => "video/mp2t",
        "mp4" | "m4v" => "video/mp4",
        "webm" => "video/webm",
        "mkv" => "video/x-matroska",
        "mov" => "video/quicktime",
        "m4a" => "audio/mp4",
        "mp3" => "audio/mpeg",
        "wav" => "audio/wav",
        "ogg" | "opus" => "audio/ogg",
        "html" => "text/html; charset=utf-8",
        "css" => "text/css; charset=utf-8",
        "txt" => "text/plain; charset=utf-8",
        _ => "application/octet-stream",
    }
}

fn index_page(dir: &Path, url_path: &str) -> String {
    let mut entries: Vec<String> = fs::read_dir(dir)
        .map(|rd| {
            rd.filter_map(|e| e.ok())
                .map(|e| e.file_name().to_string_lossy().into_owned())
                .collect()
        })
        .unwrap_or_default();
    entries.sort();
    let mut html = String::from("<!doctype html><meta charset=\"utf-8\"><title>media-stream</title><h1>media-stream</h1><ul>");
    for name in entries {
        let href = format!(
            "{}/{}",
            url_path.trim_end_matches('/'),
            name.replace(' ', "%20")
        );
        html.push_str(&format!(
            "<li><a href=\"{}\">{}</a></li>",
            href, name
        ));
    }
    html.push_str("</ul>");
    html
}

fn status_line(code: u16) -> &'static str {
    match code {
        200 => "200 OK",
        206 => "206 Partial Content",
        400 => "400 Bad Request",
        404 => "404 Not Found",
        405 => "405 Method Not Allowed",
        416 => "416 Range Not Satisfiable",
        _ => "500 Internal Server Error",
    }
}

fn write_response(
    stream: &mut TcpStream,
    code: u16,
    mime: &str,
    body: &[u8],
    range: Option<(u64, u64, u64)>,
    head: bool,
) -> std::io::Result<()> {
    let mut extra = String::new();
    if let Some((start, end, total)) = range {
        extra.push_str(&format!(
            "Content-Range: bytes {start}-{end}/{total}\r\nAccept-Ranges: bytes\r\n"
        ));
    } else {
        extra.push_str("Accept-Ranges: bytes\r\n");
    }
    let header = format!(
        "HTTP/1.1 {}\r\nContent-Type: {mime}\r\nContent-Length: {}\r\n{extra}Connection: close\r\n\r\n",
        status_line(code),
        body.len()
    );
    stream.write_all(header.as_bytes())?;
    if !head {
        stream.write_all(body)?;
    }
    stream.flush()
}

fn serve_one(mut stream: TcpStream, root: &Path) -> std::io::Result<()> {
    let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
    let mut reader = BufReader::new(stream.try_clone()?);
    let mut request_line = String::new();
    if reader.read_line(&mut request_line)? == 0 {
        return Ok(());
    }
    let mut headers = BTreeMap::new();
    loop {
        let mut line = String::new();
        if reader.read_line(&mut line)? == 0 {
            break;
        }
        let trimmed = line.trim_end_matches(['\r', '\n']);
        if trimmed.is_empty() {
            break;
        }
        if let Some((k, v)) = trimmed.split_once(':') {
            headers.insert(k.trim().to_ascii_lowercase(), v.trim().to_string());
        }
    }
    let parts: Vec<&str> = request_line.split_whitespace().collect();
    if parts.len() < 2 {
        return write_response(&mut stream, 400, "text/plain", b"bad request", None, false);
    }
    let method = parts[0];
    let target = parts[1];
    let head = match method {
        "GET" => false,
        "HEAD" => true,
        _ => {
            return write_response(
                &mut stream,
                405,
                "text/plain",
                b"method not allowed",
                None,
                false,
            )
        }
    };
    let path = match resolve_path(root, target) {
        Ok(p) => p,
        Err(e) => {
            return write_response(
                &mut stream,
                400,
                "text/plain",
                e.to_string().as_bytes(),
                None,
                head,
            )
        }
    };
    if path.is_dir() {
        let index = path.join("index.html");
        if index.is_file() {
            return serve_file(&mut stream, &index, &headers, head);
        }
        let html = index_page(&path, target);
        return write_response(
            &mut stream,
            200,
            "text/html; charset=utf-8",
            html.as_bytes(),
            None,
            head,
        );
    }
    if !path.is_file() {
        return write_response(&mut stream, 404, "text/plain", b"not found", None, head);
    }
    serve_file(&mut stream, &path, &headers, head)
}

fn serve_file(
    stream: &mut TcpStream,
    path: &Path,
    headers: &BTreeMap<String, String>,
    head: bool,
) -> std::io::Result<()> {
    let len = fs::metadata(path)?.len();
    let mime = mime_for(path);
    let range_header = headers.get("range").map(String::as_str);
    match parse_range(len, range_header) {
        Ok(None) => {
            let mut file = fs::File::open(path)?;
            let mut body = Vec::new();
            file.read_to_end(&mut body)?;
            let mut extra = String::from("Accept-Ranges: bytes\r\n");
            extra.push_str(&format!("Content-Length: {}\r\n", body.len()));
            let header = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: {mime}\r\n{extra}Connection: close\r\n\r\n"
            );
            stream.write_all(header.as_bytes())?;
            if !head {
                stream.write_all(&body)?;
            }
            stream.flush()
        }
        Ok(Some((start, end))) => {
            let count = (end - start + 1) as usize;
            let mut file = fs::File::open(path)?;
            file.seek(SeekFrom::Start(start))?;
            let mut body = vec![0u8; count];
            file.read_exact(&mut body)?;
            write_response(stream, 206, mime, &body, Some((start, end, len)), head)
        }
        Err(e) => write_response(
            stream,
            416,
            "text/plain",
            e.to_string().as_bytes(),
            None,
            head,
        ),
    }
}

/// Blocking server loop until `stop` is set. The CLI passes a never-set flag;
/// tests raise it after their requests.
pub fn serve(
    root: &Path,
    bind: &str,
    port: u16,
    stop: Option<Arc<AtomicBool>>,
) -> Result<()> {
    let addr = format!("{bind}:{port}");
    let listener = TcpListener::bind(&addr).map_err(|e| Error::Io(format!("{addr}: {e}")))?;
    let actual = listener
        .local_addr()
        .map_err(|e| Error::Io(format!("{addr}: {e}")))?;
    println!("http://{}/", actual);
    let _ = listener.set_nonblocking(true);
    loop {
        if let Some(s) = &stop {
            if s.load(Ordering::SeqCst) {
                break;
            }
        }
        match listener.accept() {
            Ok((stream, _)) => {
                let root = root.to_path_buf();
                let _ = stream.set_nonblocking(false);
                std::thread::spawn(move || {
                    let _ = serve_one(stream, &root);
                });
            }
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                std::thread::sleep(Duration::from_millis(10));
            }
            Err(e) => return Err(Error::Io(format!("accept: {e}"))),
        }
    }
    Ok(())
}

/* -------------------------------------------------------------------- open */

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Player {
    XdgOpen,
    Mpv,
}

impl Player {
    pub fn name(self) -> &'static str {
        match self {
            Player::XdgOpen => "xdg-open",
            Player::Mpv => "mpv",
        }
    }

    pub fn program(self) -> &'static str {
        match self {
            Player::XdgOpen => XDG_OPEN,
            Player::Mpv => MPV,
        }
    }

    pub fn args(self, target: &str) -> Vec<String> {
        match self {
            Player::XdgOpen => vec![target.to_string()],
            Player::Mpv => vec!["--force-window=yes".into(), target.to_string()],
        }
    }
}

impl fmt::Display for Player {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.name())
    }
}

impl FromStr for Player {
    type Err = Error;
    fn from_str(s: &str) -> Result<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "xdg-open" | "xdg" | "browser" => Ok(Player::XdgOpen),
            "mpv" | "player" => Ok(Player::Mpv),
            other => Err(Error::Spec(format!(
                "unknown player {other}: xdg-open or mpv"
            ))),
        }
    }
}

pub fn is_url(target: &str) -> bool {
    ["http://", "https://", "rtsp://", "rtmp://", "rtmps://", "srt://", "hls://"]
        .iter()
        .any(|p| target.starts_with(p))
}

/// Launch the selected player detached. A file must exist; a URL is passed
/// through. Nothing waits for the player, because the session keeps talking.
pub fn open_target(target: &str, player: Player) -> Result<()> {
    if target.trim().is_empty() {
        return Err(Error::Spec("nothing to open".into()));
    }
    if !is_url(target) && !Path::new(target).exists() {
        return Err(Error::Io(format!("no such file: {target}")));
    }
    let mut cmd = Command::new(player.program());
    cmd.args(player.args(target))
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    let child = cmd.spawn().map_err(|e| Error::Io(format!("{}: {e}", player.program())))?;
    std::mem::forget(child);
    Ok(())
}

pub fn url_for(bind: &str, port: u16, file: &str) -> String {
    let clean = file.trim_start_matches('/');
    if clean.is_empty() {
        format!("http://{bind}:{port}/")
    } else {
        format!("http://{bind}:{port}/{clean}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Read as _;

    fn temp_dir(tag: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "media-stream-{tag}-{}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn http_get(addr: &str, request: &str) -> String {
        let mut stream = TcpStream::connect(addr).unwrap();
        stream.write_all(request.as_bytes()).unwrap();
        stream.shutdown(std::net::Shutdown::Write).ok();
        let mut out = String::new();
        stream.read_to_string(&mut out).unwrap();
        out
    }

    #[test]
    fn input_classification_is_typed() {
        assert_eq!(classify_input("clip.mp4", false).is_ok(), Path::new("clip.mp4").exists());
        assert_eq!(classify_input("/dev/video0", false).unwrap(), InputKind::Camera);
        assert_eq!(classify_input("rtsp://cam/x", false).unwrap(), InputKind::Rtsp);
        assert_eq!(classify_input("rtmp://host/live", false).unwrap(), InputKind::Rtmp);
        assert_eq!(classify_input("srt://host:9000", false).unwrap(), InputKind::Srt);
        assert!(classify_input("ftp://host/x", false).is_err());
        assert!(classify_input("", false).is_err());
    }

    #[test]
    fn unsafe_paths_are_refused() {
        assert_eq!(safe_segments("/index.m3u8").unwrap(), vec!["index.m3u8"]);
        assert_eq!(
            safe_segments("/a/b.ts?token=1").unwrap(),
            vec!["a", "b.ts"]
        );
        assert!(safe_segments("/../Cargo.toml").is_err());
        assert!(safe_segments("/a/%2e%2e/b").is_err());
        assert!(safe_segments("/a\\b").is_err());
        assert!(safe_segments("relative").is_err());
    }

    #[test]
    fn ranges_clamp_and_parse() {
        assert_eq!(clip_range(100, 10, 999), (10, 99));
        assert_eq!(parse_range(100, None).unwrap(), None);
        assert_eq!(parse_range(100, Some("bytes=0-9")).unwrap(), Some((0, 9)));
        assert_eq!(parse_range(100, Some("bytes=90-")).unwrap(), Some((90, 99)));
        assert_eq!(parse_range(100, Some("bytes=-5")).unwrap(), Some((95, 99)));
        assert_eq!(parse_range(10, Some("bytes=5-999")).unwrap(), Some((5, 9)));
        assert!(parse_range(10, Some("bytes=10-20")).is_err());
        assert!(parse_range(10, Some("items=0-1")).is_err());
        assert!(parse_range(0, Some("bytes=0-0")).is_err());
    }

    #[test]
    fn players_have_typed_arguments() {
        assert_eq!("xdg-open".parse::<Player>().unwrap(), Player::XdgOpen);
        assert_eq!("mpv".parse::<Player>().unwrap(), Player::Mpv);
        assert!("vlc".parse::<Player>().is_err());
        assert_eq!(Player::Mpv.args("/a.mp4"), vec!["--force-window=yes", "/a.mp4"]);
        assert!(open_target("/definitely/not/here.mp4", Player::Mpv).is_err());
        assert!(is_url("https://example.com/a.m3u8"));
    }

    #[test]
    fn server_serves_files_ranges_heads_and_refuses_traversal() {
        let dir = temp_dir("serve");
        fs::write(dir.join("hello.txt"), b"0123456789").unwrap();
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap().to_string();
        let stop = Arc::new(AtomicBool::new(false));
        let stop2 = stop.clone();
        let root = dir.clone();
        let handle = std::thread::spawn(move || {
            let listener = listener;
            let _ = listener.set_nonblocking(true);
            while !stop2.load(Ordering::SeqCst) {
                match listener.accept() {
                    Ok((stream, _)) => {
                        let root = root.clone();
                        let _ = stream.set_nonblocking(false);
                        std::thread::spawn(move || {
                            let _ = serve_one(stream, &root);
                        });
                    }
                    Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                        std::thread::sleep(Duration::from_millis(5));
                    }
                    Err(_) => break,
                }
            }
        });
        let get = http_get(
            &addr,
            "GET /hello.txt HTTP/1.1\r\nHost: x\r\nConnection: close\r\n\r\n",
        );
        assert!(get.starts_with("HTTP/1.1 200 OK"));
        assert!(get.ends_with("0123456789"));
        let range = http_get(
            &addr,
            "GET /hello.txt HTTP/1.1\r\nHost: x\r\nRange: bytes=2-4\r\nConnection: close\r\n\r\n",
        );
        assert!(range.starts_with("HTTP/1.1 206 Partial Content"));
        assert!(range.contains("Content-Range: bytes 2-4/10"));
        assert!(range.ends_with("234"));
        let head = http_get(
            &addr,
            "HEAD /hello.txt HTTP/1.1\r\nHost: x\r\nConnection: close\r\n\r\n",
        );
        assert!(head.starts_with("HTTP/1.1 200 OK"));
        assert!(head.contains("Content-Length: 10"));
        assert!(!head.ends_with("0123456789"));
        let bad = http_get(
            &addr,
            "GET /../Cargo.toml HTTP/1.1\r\nHost: x\r\nConnection: close\r\n\r\n",
        );
        assert!(bad.starts_with("HTTP/1.1 400 Bad Request"));
        assert!(!bad.contains("587"));
        stop.store(true, Ordering::SeqCst);
        let _ = handle.join();
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn ingest_config_validates_with_mediamtx() {
        let dir = temp_dir("ingest");
        let cfg = dir.join("mediamtx.yml");
        let ports = IngestPorts {
            bind: "127.0.0.1".into(),
            rtsp: 18554,
            rtmp: 11935,
            hls: 18888,
            webrtc: 18889,
            srt: 18890,
        };
        write_ingest_config(&ports, &cfg).unwrap();
        let text = fs::read_to_string(&cfg).unwrap();
        assert!(text.contains("rtspAddress: 127.0.0.1:18554"));
        assert!(text.contains("srtAddress: 127.0.0.1:18890"));
        assert!(text.contains("paths:\n  all_others:"));
        let out = Command::new(MEDIAMTX)
            .arg(format!("--validate-conf={}", cfg.display()))
            .output()
            .unwrap();
        assert!(
            out.status.success(),
            "mediamtx: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        assert_eq!(ports.endpoints().len(), 5);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn package_synthetic_clip_to_hls() {
        let dir = temp_dir("pkg");
        let src = dir.join("source.mp4");
        let out = dir.join("hls");
        let gen = Command::new(FFMPEG)
            .args([
                "-y",
                "-hide_banner",
                "-loglevel",
                "error",
                "-f",
                "lavfi",
                "-i",
                "testsrc2=size=160x90:rate=15",
                "-f",
                "lavfi",
                "-i",
                "sine=frequency=440:sample_rate=44100",
                "-t",
                "3",
                "-c:v",
                "libx264",
                "-preset",
                "ultrafast",
                "-pix_fmt",
                "yuv420p",
                "-c:a",
                "aac",
                src.to_string_lossy().as_ref(),
            ])
            .output()
            .unwrap();
        assert!(gen.status.success(), "{}", String::from_utf8_lossy(&gen.stderr));
        let res = package(
            src.to_string_lossy().as_ref(),
            false,
            &out,
            1,
            None,
        )
        .unwrap();
        assert_eq!(res.kind, InputKind::File);
        assert!(res.playlist.is_file());
        assert!(res.segments >= 2, "segments={}", res.segments);
        let playlist = fs::read_to_string(&res.playlist).unwrap();
        assert!(playlist.starts_with("#EXTM3U"));
        let first = out.join("seg-00000.ts");
        assert!(first.is_file());
        let probe = Command::new(FFPROBE)
            .args([
                "-v",
                "error",
                "-show_entries",
                "format=duration",
                "-of",
                "default=nw=1:nk=1",
            ])
            .arg(&first)
            .output()
            .unwrap();
        assert!(probe.status.success());
        let _ = fs::remove_dir_all(&dir);
    }
}
