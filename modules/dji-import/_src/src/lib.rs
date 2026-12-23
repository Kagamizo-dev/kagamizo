//! The DJI import's shared declarations (modules/dji-import): the
//! compiled-in declaration Nix bakes in (the card's mount, the Desktop
//! destination, the rclone remotes, the extension lists, the tools'
//! pinned paths), the file-selection rule the Lean `selected` states, the
//! manifest every copy ends with, and the secretspec / governance helpers.
//! Secrets are read by secretspec into this process and only ever written
//! to rclone's mode-600 config in the private directory; nothing prints.

use std::fs;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use anyhow::{bail, Context, Result};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use zeroize::Zeroizing;

pub const CARD: &str = env!("DJI_IMPORT_CARD");
pub const DEST: &str = env!("DJI_IMPORT_DEST");
pub const PRIVATE_DIR: &str = env!("DJI_IMPORT_PRIVATE_DIR");
pub const INCLUDE: &str = env!("DJI_IMPORT_INCLUDE");
pub const EXCLUDE: &str = env!("DJI_IMPORT_EXCLUDE");
pub const SOURCE_LABEL: &str = env!("DJI_IMPORT_LABEL");
pub const R2_ENDPOINT: &str = env!("DJI_IMPORT_R2_ENDPOINT");
pub const R2_BUCKET: &str = env!("DJI_IMPORT_R2_BUCKET");
pub const R2_PREFIX: &str = env!("DJI_IMPORT_R2_PREFIX");
pub const DRIVE_REMOTE: &str = env!("DJI_IMPORT_DRIVE_REMOTE");
pub const DRIVE_PATH: &str = env!("DJI_IMPORT_DRIVE_PATH");
pub const SECRETSPEC: &str = env!("DJI_IMPORT_SECRETSPEC");
pub const SECRETSPEC_FILE: &str = env!("DJI_IMPORT_SECRETSPEC_FILE");
pub const PROFILE: &str = env!("DJI_IMPORT_PROFILE");
pub const GOVERNANCE: &str = env!("DJI_IMPORT_GOVERNANCE");
pub const RCLONE: &str = env!("DJI_IMPORT_RCLONE");
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// The include and exclude extension lists, from the JSON Nix baked in.
pub fn include_list() -> Result<Vec<String>> {
    serde_json::from_str(INCLUDE).context("DJI_IMPORT_INCLUDE is not a JSON list")
}

pub fn exclude_list() -> Result<Vec<String>> {
    serde_json::from_str(EXCLUDE).context("DJI_IMPORT_EXCLUDE is not a JSON list")
}

/// The extension a path names, lowercased without its dot; empty when none.
pub fn extension(path: &Path) -> String {
    path.extension()
        .and_then(|e| e.to_str())
        .map(|s| s.to_ascii_lowercase())
        .unwrap_or_default()
}

/// The rule the Lean `selected` states: an included extension and not an
/// excluded one. Case is ignored, as a DJI card writes `.MP4`.
pub fn selected(include: &[String], exclude: &[String], path: &Path) -> bool {
    let ext = extension(path);
    include.iter().any(|x| x == &ext) && !exclude.iter().any(|x| x == &ext)
}

/// What a walk of the card finds: the selected files (relative path, then
/// path on the card), and the skipped ones with their bytes.
pub struct Found {
    pub files: Vec<(String, PathBuf)>,
    pub skipped: Vec<(String, u64)>,
}

fn walk(
    root: &Path,
    dir: &Path,
    include: &[String],
    exclude: &[String],
    out: &mut Found,
) -> Result<()> {
    let mut names: Vec<_> = fs::read_dir(dir)?.collect::<std::io::Result<_>>()?;
    names.sort_by_key(|e| e.file_name());
    for entry in names {
        let path = entry.path();
        let kind = entry.file_type()?;
        if kind.is_dir() {
            walk(root, &path, include, exclude, out)?;
        } else if kind.is_file() {
            let rel = path
                .strip_prefix(root)?
                .to_string_lossy()
                .replace('\\', "/");
            if selected(include, exclude, &path) {
                out.files.push((rel, path));
            } else {
                out.skipped.push((rel, entry.metadata()?.len()));
            }
        }
    }
    Ok(())
}

pub fn walk_selected(root: &Path, include: &[String], exclude: &[String]) -> Result<Found> {
    let mut found = Found {
        files: Vec::new(),
        skipped: Vec::new(),
    };
    if !root.is_dir() {
        bail!(
            "the card is not mounted at {} (is the USB SD adapter plugged in?)",
            root.display()
        );
    }
    walk(root, root, include, exclude, &mut found)?;
    Ok(found)
}

// --- manifests --------------------------------------------------------------

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Entry {
    pub path: String,
    pub bytes: u64,
    pub sha256: String,
}

/// What an import ends with, next to its files as manifest.json.
#[derive(Serialize, Deserialize)]
pub struct Manifest {
    pub class: String,
    pub tool: String,
    pub source: serde_json::Value,
    pub count: usize,
    pub bytes: u64,
    pub files: Vec<Entry>,
}

pub const MANIFEST: &str = "manifest.json";

pub fn sha256_of(path: &Path) -> Result<(u64, String)> {
    let mut file = fs::File::open(path).with_context(|| format!("opening {}", path.display()))?;
    let mut hasher = Sha256::new();
    let mut buf = vec![0u8; 1 << 20];
    let mut total = 0u64;
    loop {
        let n = file.read(&mut buf)?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
        total += n as u64;
    }
    Ok((total, format!("{:x}", hasher.finalize())))
}

fn walk_all(root: &Path, dir: &Path, found: &mut Vec<Entry>) -> Result<()> {
    let mut names: Vec<_> = fs::read_dir(dir)?.collect::<std::io::Result<_>>()?;
    names.sort_by_key(|e| e.file_name());
    for entry in names {
        let path = entry.path();
        let kind = entry.file_type()?;
        if kind.is_dir() {
            walk_all(root, &path, found)?;
        } else if kind.is_file() {
            let rel = path
                .strip_prefix(root)?
                .to_string_lossy()
                .replace('\\', "/");
            if rel == MANIFEST {
                continue;
            }
            let (bytes, sha256) = sha256_of(&path)?;
            found.push(Entry {
                path: rel,
                bytes,
                sha256,
            });
        }
    }
    Ok(())
}

/// Hash every file under `dir` and write the manifest beside them.
pub fn write_manifest(
    dir: &Path,
    class: &str,
    tool: &str,
    source: serde_json::Value,
) -> Result<Manifest> {
    let mut files = Vec::new();
    walk_all(dir, dir, &mut files)?;
    let manifest = Manifest {
        class: class.to_owned(),
        tool: tool.to_owned(),
        source,
        count: files.len(),
        bytes: files.iter().map(|f| f.bytes).sum(),
        files,
    };
    fs::write(dir.join(MANIFEST), serde_json::to_vec_pretty(&manifest)?)?;
    Ok(manifest)
}

/// Every file in the manifest is there with its size and hash, and nothing
/// else is: the problems found, empty when the copy is whole.
pub fn verify(dir: &Path) -> Result<Vec<String>> {
    let manifest: Manifest =
        serde_json::from_slice(&fs::read(dir.join(MANIFEST)).context("no manifest.json")?)?;
    let mut problems = Vec::new();
    let mut present = Vec::new();
    walk_all(dir, dir, &mut present)?;
    let expected: std::collections::BTreeMap<_, _> =
        manifest.files.iter().map(|f| (f.path.as_str(), f)).collect();
    for have in &present {
        match expected.get(have.path.as_str()) {
            None => problems.push(format!("{}: not in the manifest", have.path)),
            Some(want) if want.sha256 != have.sha256 || want.bytes != have.bytes => {
                problems.push(format!("{}: differs from the manifest", have.path))
            }
            Some(_) => {}
        }
    }
    let have: std::collections::BTreeSet<_> = present.iter().map(|f| f.path.as_str()).collect();
    for want in expected.keys() {
        if !have.contains(want) {
            problems.push(format!("{want}: missing"));
        }
    }
    if manifest.count != manifest.files.len() {
        problems.push("manifest count does not match its own list".to_owned());
    }
    Ok(problems)
}

// --- copying ----------------------------------------------------------------

/// The suffix of a file being written; renamed over the destination only
/// after it hashes the same as the source, so an interrupted copy leaves
/// no half file that looks complete.
const PART: &str = ".dji-import-part";

/// Copy one card file to the destination and hold the copy to the source's
/// SHA-256. A file already at the destination with the same size is
/// verified instead of rewritten, so an interrupted import resumes.
pub fn copy_one(rel: &str, src: &Path, dst: &Path) -> Result<Entry> {
    if let Some(parent) = dst.parent() {
        fs::create_dir_all(parent)?;
    }
    let src_len = fs::metadata(src)?.len();
    if let Ok(m) = fs::metadata(dst) {
        if m.len() == src_len {
            let (bytes, src_sha) = sha256_of(src)?;
            let (_, dst_sha) = sha256_of(dst)?;
            if src_sha == dst_sha {
                return Ok(Entry {
                    path: rel.to_owned(),
                    bytes,
                    sha256: src_sha,
                });
            }
        }
    }
    let part = PathBuf::from(format!("{}{}", dst.display(), PART));
    let mut input = fs::File::open(src).with_context(|| format!("opening {}", src.display()))?;
    let mut tmp = fs::File::create(&part).with_context(|| format!("creating {}", part.display()))?;
    let mut hasher = Sha256::new();
    let mut buf = vec![0u8; 1 << 20];
    let mut total = 0u64;
    loop {
        let n = input.read(&mut buf)?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
        tmp.write_all(&buf[..n])?;
        total += n as u64;
    }
    tmp.flush()?;
    drop(tmp);
    let src_sha = format!("{:x}", hasher.finalize());
    let (_, dst_sha) = sha256_of(&part)?;
    if dst_sha != src_sha {
        let _ = fs::remove_file(&part);
        bail!("{rel}: the copy hashed {dst_sha}, the card {src_sha}");
    }
    fs::rename(&part, dst)?;
    Ok(Entry {
        path: rel.to_owned(),
        bytes: total,
        sha256: src_sha,
    })
}

// --- secrets and governance ------------------------------------------------

fn secretspec(args: &[&str]) -> Result<Command> {
    let mut cmd = Command::new(SECRETSPEC);
    cmd.args(args)
        .args(["--file", SECRETSPEC_FILE, "--profile", PROFILE])
        .stdin(Stdio::null())
        .stderr(Stdio::piped());
    Ok(cmd)
}

/// `secretspec get NAME`: the value, never printed; any failure is an error.
pub fn get_secret(name: &str, reason: &str) -> Result<Zeroizing<String>> {
    let out = secretspec(&["get", name, "--reason", reason])?
        .output()
        .context("running secretspec")?;
    if !out.status.success() {
        let err = String::from_utf8_lossy(&out.stderr);
        let first = err.lines().next().unwrap_or("").to_owned();
        bail!("secretspec get {name} failed: {first}");
    }
    let mut text = Zeroizing::new(
        String::from_utf8(out.stdout).context("secretspec output is not UTF-8")?,
    );
    while text.ends_with('\n') || text.ends_with('\r') {
        text.pop();
    }
    if text.is_empty() {
        bail!("{name} is empty in Proton Pass");
    }
    Ok(text)
}

/// `secretspec set NAME --from-file PATH`: store the value the file holds
/// (a rotated session config) back in Proton Pass; the value is never read
/// by this process or printed.
pub fn set_secret_from_file(name: &str, path: &Path, reason: &str) -> Result<()> {
    let path_s = path.to_str().context("secret path is not UTF-8")?;
    let out = secretspec(&["set", name, "--from-file", path_s, "--reason", reason])?
        .output()
        .context("running secretspec")?;
    if !out.status.success() {
        let err = String::from_utf8_lossy(&out.stderr);
        let first = err.lines().next().unwrap_or("").to_owned();
        bail!("secretspec set {name} failed: {first}");
    }
    Ok(())
}

/// `governance-authorize ACTION ACCOUNT`: exits non-zero and says why when
/// the caller may not do it.
pub fn authorize(action: &str, account: &str) -> Result<()> {
    let status = Command::new(GOVERNANCE)
        .args([action, account])
        .stdin(Stdio::null())
        .stderr(Stdio::inherit())
        .status()
        .context("running governance-authorize")?;
    if !status.success() {
        bail!("governance-authorize refused {action} on {account}");
    }
    Ok(())
}
