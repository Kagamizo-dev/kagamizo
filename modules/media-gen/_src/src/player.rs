//! Player control over mpv's JSON IPC (modules/media-gen): the device half of
//! the module, so that a person can say show me this and an agent can open,
//! play, seek, pause, close the real player rather than describing it.
//!
//! One process at a time, addressed by a socket. mpv is pinned by Nix and its
//! path baked in (`MPV`), the same way the module bakes in ffmpeg and curl. The
//! property names and command names are mpv's, not invented here: they are the
//! ones its manual documents (see the paper's citation).
//!
//! `MEDIA_GEN_MPV_ARGS` sets extra arguments, which is how a headless host runs
//! it: `--vo=null --ao=null` plays without a display or a sound card, and the
//! same code drives a workstation's window when the variable is unset.

use crate::{Error, Result};
use serde_json::{json, Value};
use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

pub const MPV: &str = env!("MPV");

pub fn socket_path() -> PathBuf {
    if let Ok(p) = std::env::var("MEDIA_GEN_MPV_SOCKET") {
        return PathBuf::from(p);
    }
    let dir = std::env::var("XDG_RUNTIME_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|_| std::env::temp_dir());
    dir.join("media-gen-mpv.sock")
}

fn extra_args() -> Vec<String> {
    std::env::var("MEDIA_GEN_MPV_ARGS")
        .map(|s| s.split_whitespace().map(str::to_string).collect())
        .unwrap_or_default()
}

/// Send one command and read mpv's one-line answer. A command that mpv rejects
/// answers with a non-null `error` field, which is a real error here.
pub fn command(args: &[Value]) -> Result<Value> {
    let sock = socket_path();
    let mut stream = UnixStream::connect(&sock).map_err(|e| {
        Error::Io(format!(
            "no player at {} ({e}); open a file first",
            sock.display()
        ))
    })?;
    stream
        .set_read_timeout(Some(Duration::from_secs(10)))
        .map_err(|e| Error::Io(format!("socket timeout: {e}")))?;
    let request = json!({ "command": args });
    writeln!(stream, "{request}").map_err(|e| Error::Io(format!("player write: {e}")))?;
    let mut line = String::new();
    BufReader::new(stream)
        .read_line(&mut line)
        .map_err(|e| Error::Io(format!("player read: {e}")))?;
    let reply: Value = serde_json::from_str(&line)
        .map_err(|e| Error::Shape(format!("player reply: {e}: {}", line.trim())))?;
    match reply.get("error").and_then(Value::as_str) {
        Some("success") | None => Ok(reply),
        Some(err) => Err(Error::Io(format!("player refused: {err}"))),
    }
}

/// Is a player running? A socket that answers `get_property` is one.
pub fn running() -> bool {
    command(&[json!("get_property"), json!("idle-active")])
        .map(|v| v.get("data").is_some())
        .unwrap_or(false)
}

/// Start a player if none is running, then load `file`.
///
/// The process is detached: it outlives the call, because the point is that the
/// next sentence can talk to it. Nothing is spawned if the socket already
/// answers, so a second `show me` reuses the window instead of stacking them.
pub fn open(file: &Path) -> Result<Value> {
    if !file.exists() {
        return Err(Error::Io(format!("no such file: {}", file.display())));
    }
    if !running() {
        let sock = socket_path();
        let _ = std::fs::remove_file(&sock);
        let mut cmd = Command::new(MPV);
        cmd.args(["--idle", "--no-terminal", "--force-window=yes"])
            .arg(format!("--input-ipc-server={}", sock.display()))
            .args(extra_args())
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        let child = cmd
            .spawn()
            .map_err(|e| Error::Io(format!("mpv: {e}")))?;
        // Detach: the player is the session's, not this call's.
        std::mem::forget(child);

        let deadline = Instant::now() + Duration::from_secs(10);
        while Instant::now() < deadline {
            if running() {
                break;
            }
            std::thread::sleep(Duration::from_millis(50));
        }
        if !running() {
            return Err(Error::Io(format!(
                "player did not come up on {}",
                sock.display()
            )));
        }
    }
    command(&[json!("loadfile"), json!(file.to_string_lossy())])?;
    status()
}

/// What the player is doing: the properties a person would ask about.
pub fn status() -> Result<Value> {
    let get = |prop: &str| -> Value {
        command(&[json!("get_property"), json!(prop)])
            .ok()
            .and_then(|v| v.get("data").cloned())
            .unwrap_or(Value::Null)
    };
    Ok(json!({
        "file": get("filename"),
        "path": get("path"),
        "position": get("time-pos"),
        "duration": get("duration"),
        "paused": get("pause"),
        "volume": get("volume"),
        "idle": get("idle-active"),
    }))
}

/// One typed action, the verbs a person says: play, pause, resume, seek, volume,
/// status, close.
pub fn control(action: &str, value: Option<f64>) -> Result<Value> {
    match action {
        "status" => status(),
        "play" => {
            command(&[json!("set_property"), json!("pause"), json!(false)])?;
            status()
        }
        "pause" => {
            command(&[json!("set_property"), json!("pause"), json!(true)])?;
            status()
        }
        "seek" => {
            let to = value.ok_or_else(|| Error::Io("seek needs a position".into()))?;
            // absolute+exact: a seek to a time, not a skip forward.
            command(&[
                json!("seek"),
                json!(to),
                json!("absolute+exact"),
            ])?;
            status()
        }
        "volume" => {
            let level = value.unwrap_or(100.0).clamp(0.0, 130.0);
            command(&[json!("set_property"), json!("volume"), json!(level)])?;
            status()
        }
        "close" => {
            command(&[json!("quit")])?;
            let _ = std::fs::remove_file(socket_path());
            Ok(json!({ "closed": true }))
        }
        other => Err(Error::Io(format!(
            "unknown player action {other}: play, pause, seek, volume, status, close"
        ))),
    }
}
