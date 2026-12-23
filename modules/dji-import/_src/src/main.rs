//! `dji-import`: the DJI drone card's files as a declared import
//! (modules/dji-import). The card's included files (by extension, less
//! the excluded ones) are copied to the declared Desktop destination,
//! held to their source SHA-256, written as manifest.json, and synced by
//! rclone to Proton Drive and the private R2 bucket `mirazo-media`, each
//! copy checked.
//!
//!   dji-import status
//!       the declared card, destination, extension lists and targets
//!   dji-import import [--no-drive] [--no-r2]
//!       copy, verify, manifest, upload and check
//!   dji-import upload [--no-drive] [--no-r2]
//!       verify the destination against its manifest, then upload and check
//!       (no card read: retry a failed upload without copying again)
//!   dji-import verify [DIR]
//!       hold DIR (default: the declared destination) to its manifest.json

mod rclone;

use std::fs;
use std::path::Path;

use anyhow::{bail, Context, Result};
use dji_import::{
    authorize, copy_one, exclude_list, include_list, verify, walk_selected, write_manifest, CARD,
    DEST, DRIVE_PATH, DRIVE_REMOTE, R2_BUCKET, R2_ENDPOINT, R2_PREFIX, SOURCE_LABEL, VERSION,
};

fn status() -> Result<()> {
    let include = include_list()?;
    let exclude = exclude_list()?;
    println!("card        {CARD} (label {SOURCE_LABEL})");
    println!("destination {DEST}");
    println!("include     {}", include.join(", "));
    println!("exclude     {}", exclude.join(", "));
    println!("drive       {DRIVE_REMOTE}:{DRIVE_PATH}");
    println!("r2          r2:{R2_BUCKET}/{R2_PREFIX} ({R2_ENDPOINT})");
    Ok(())
}

fn import(skip_drive: bool, skip_r2: bool) -> Result<()> {
    let include = include_list()?;
    let exclude = exclude_list()?;
    let card = Path::new(CARD);
    let found = walk_selected(card, &include, &exclude)?;
    if found.files.is_empty() {
        bail!("no selected files on the card at {CARD}");
    }
    let skipped_bytes: u64 = found.skipped.iter().map(|(_, b)| b).sum();
    let selected_bytes: u64 = found
        .files
        .iter()
        .map(|(_, p)| fs::metadata(p).map(|m| m.len()).unwrap_or(0))
        .sum();
    eprintln!(
        "dji-import: {} files selected ({} bytes), {} skipped ({} bytes)",
        found.files.len(),
        selected_bytes,
        found.skipped.len(),
        skipped_bytes
    );

    let dest = Path::new(DEST);
    fs::create_dir_all(dest)?;
    let mut bytes = 0u64;
    for (i, (rel, abs)) in found.files.iter().enumerate() {
        let dst = dest.join(rel);
        let entry = copy_one(rel, abs, &dst).with_context(|| format!("copying {rel}"))?;
        bytes += entry.bytes;
        eprintln!(
            "dji-import: [{}/{}] {rel} ({} bytes, sha256 {})",
            i + 1,
            found.files.len(),
            entry.bytes,
            &entry.sha256[..12]
        );
    }

    let source = serde_json::json!({
        "card": SOURCE_LABEL,
        "include": include,
        "exclude": exclude,
    });
    let tool = format!("dji-import {VERSION}");
    let manifest = write_manifest(dest, "dji-footage", &tool, source)?;
    if manifest.count != found.files.len() || manifest.bytes != bytes {
        bail!(
            "manifest lists {} files / {} bytes, the copy {} / {}",
            manifest.count,
            manifest.bytes,
            found.files.len(),
            bytes
        );
    }
    eprintln!(
        "dji-import: copied {} files ({} bytes) to {DEST}; manifest.json written",
        manifest.count, manifest.bytes
    );

    upload_targets(skip_drive, skip_r2)
}

/// Upload the destination (verified against its manifest) to the declared
/// targets, asking governance-authorize for each account before reaching it.
fn upload_targets(skip_drive: bool, skip_r2: bool) -> Result<()> {
    let dest = Path::new(DEST);
    check_verify(dest)?;
    if !skip_r2 {
        authorize("dji:import", "cloudflare")?;
        rclone::upload_r2(dest)?;
        eprintln!("dji-import: r2:{R2_BUCKET}/{R2_PREFIX} checked against {DEST}");
    }
    if !skip_drive {
        authorize("dji:import", "proton")?;
        rclone::upload_drive(dest)?;
        eprintln!("dji-import: {DRIVE_REMOTE}:{DRIVE_PATH} checked against {DEST}");
    }
    Ok(())
}

fn parse_flags(flags: &[String], usage: &str) -> Result<(bool, bool)> {
    let mut skip_drive = false;
    let mut skip_r2 = false;
    for a in flags {
        match a.as_str() {
            "--no-drive" => skip_drive = true,
            "--no-r2" => skip_r2 = true,
            _ => {
                eprintln!("{usage}");
                bail!("unknown flag {a}");
            }
        }
    }
    Ok((skip_drive, skip_r2))
}

fn check_verify(dir: &Path) -> Result<()> {
    let problems = verify(dir)?;
    for p in &problems {
        eprintln!("dji-import: {p}");
    }
    if !problems.is_empty() {
        bail!("{} problem(s) in {}", problems.len(), dir.display());
    }
    eprintln!("dji-import: {} matches its manifest", dir.display());
    Ok(())
}

fn main() -> Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let usage = "usage: dji-import status | import [--no-drive] [--no-r2] | upload [--no-drive] [--no-r2] | verify [DIR]";
    match args.first().map(String::as_str) {
        Some("status") if args.len() == 1 => status(),
        Some("import") => {
            let (skip_drive, skip_r2) = parse_flags(&args[1..], usage)?;
            import(skip_drive, skip_r2)
        }
        Some("upload") => {
            let (skip_drive, skip_r2) = parse_flags(&args[1..], usage)?;
            upload_targets(skip_drive, skip_r2)
        }
        Some("verify") => match args.len() {
            1 => check_verify(Path::new(DEST)),
            2 => check_verify(Path::new(&args[1])),
            _ => {
                eprintln!("{usage}");
                bail!("verify takes at most one directory");
            }
        },
        _ => {
            eprintln!("{usage}");
            bail!("unknown command");
        }
    }
}
