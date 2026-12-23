//! rclone (pinned; ../../../catalog/_json/rclone.json) uploads the
//! destination folder to the two declared targets: the private R2 bucket
//! (`mirazo-media`, S3 API with the derived R2 keys) and Proton Drive
//! (`proton-drive:<path>`, the owner's rclone session). The config lives
//! only in the mode-700 private directory for the run and is removed on
//! drop; the secret values are read by secretspec and written nowhere else.

use std::fs;
use std::io::Write;
use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use anyhow::{bail, Context, Result};

use dji_import::{
    get_secret, set_secret_from_file, DRIVE_PATH, DRIVE_REMOTE, PRIVATE_DIR, R2_BUCKET,
    R2_ENDPOINT, R2_PREFIX, RCLONE,
};

/// The private directory, made mode 700 and removed when dropped.
struct Private {
    dir: PathBuf,
}

impl Private {
    fn new(kind: &str) -> Result<Self> {
        // Each upload gets its own subdirectory so a Drive run never touches
        // the R2 run's config (or its cleanup), even when both run at once.
        let dir = PathBuf::from(PRIVATE_DIR).join(kind);
        let _ = fs::remove_dir_all(&dir);
        fs::DirBuilder::new()
            .recursive(true)
            .mode(0o700)
            .create(&dir)
            .with_context(|| format!("creating {}", dir.display()))?;
        Ok(Self { dir })
    }
}

impl Drop for Private {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.dir);
    }
}

/// Write rclone.conf in the private directory (mode 600): the Proton Drive
/// remote's stored config when Drive is a target, and a `[r2]` S3 remote
/// with the derived R2 keys when R2 is.
fn write_config(private: &Private, drive: bool, r2: bool) -> Result<PathBuf> {
    let file = private.dir.join("rclone.conf");
    let mut text = String::new();
    if drive {
        let cfg = get_secret(
            "RCLONE_PROTON_DRIVE_CONFIG",
            "dji-import: rclone's Proton Drive remote",
        )?;
        text.push_str(cfg.as_str());
        if !text.ends_with('\n') {
            text.push('\n');
        }
    }
    if r2 {
        let id = get_secret("R2_ACCESS_KEY_ID", "dji-import: R2 access key id")?;
        let secret = get_secret("R2_SECRET_ACCESS_KEY", "dji-import: R2 secret access key")?;
        text.push_str("[r2]\n");
        text.push_str("type = s3\n");
        text.push_str("provider = Cloudflare\n");
        text.push_str(&format!("endpoint = {R2_ENDPOINT}\n"));
        text.push_str(&format!("access_key_id = {}\n", id.as_str()));
        text.push_str(&format!("secret_access_key = {}\n", secret.as_str()));
    }
    let mut f = fs::OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .mode(0o600)
        .open(&file)
        .with_context(|| format!("creating {}", file.display()))?;
    f.write_all(text.as_bytes())?;
    f.flush()?;
    Ok(file)
}

fn run(config: &Path, args: &[&str]) -> Result<()> {
    eprintln!(
        "dji-import: rclone {} {}",
        args.first().copied().unwrap_or(""),
        args.get(1).copied().unwrap_or("")
    );
    let status = Command::new(RCLONE)
        .arg("--config")
        .arg(config)
        .args(args)
        .stdin(Stdio::null())
        .stderr(Stdio::inherit())
        .status()
        .context("running rclone")?;
    if !status.success() {
        bail!("rclone {} failed ({status})", args.first().copied().unwrap_or(""));
    }
    Ok(())
}

/// Copy the destination folder to r2:<bucket>/<prefix> and check it.
pub fn upload_r2(dest: &Path) -> Result<()> {
    let private = Private::new("r2")?;
    let config = write_config(&private, false, true)?;
    let dest_s = dest.to_str().context("destination path is not UTF-8")?;
    let target = format!("r2:{R2_BUCKET}/{R2_PREFIX}");
    run(
        &config,
        &[
            "copy",
            dest_s,
            &target,
            "--checksum",
            "--transfers",
            "4",
            "--checkers",
            "8",
            "--s3-chunk-size",
            "64M",
            "--s3-upload-concurrency",
            "4",
            "--stats-one-line",
            "--stats",
            "1m",
        ],
    )?;
    run(&config, &["check", dest_s, &target, "--one-way"])?;
    Ok(())
}

/// Copy the destination folder to <remote>:<path> on Proton Drive and check it.
pub fn upload_drive(dest: &Path) -> Result<()> {
    let private = Private::new("drive")?;
    let config = write_config(&private, true, false)?;
    let before = fs::read_to_string(&config)?;
    let dest_s = dest.to_str().context("destination path is not UTF-8")?;
    let target = format!("{DRIVE_REMOTE}:{DRIVE_PATH}");
    let result = (|| {
        run(
            &config,
            &[
                "copy",
                dest_s,
                &target,
                "--checksum",
                "--transfers",
                "4",
                "--checkers",
                "8",
                "--stats-one-line",
                "--stats",
                "1m",
            ],
        )?;
        run(&config, &["check", dest_s, &target, "--one-way"])
    })();
    // rclone may rotate the refresh token while it runs and writes the new
    // config back to the file; keep it in Proton Pass so the session is not
    // lost when the private directory goes away, even on a failed upload.
    let after = fs::read_to_string(&config).unwrap_or_default();
    if after.trim() != before.trim() {
        match set_secret_from_file(
            "RCLONE_PROTON_DRIVE_CONFIG",
            &config,
            "dji-import: keep rclone's rotated Proton Drive session",
        ) {
            Ok(()) => eprintln!("dji-import: rotated Proton Drive session stored in Proton Pass"),
            Err(e) => {
                // The pass-cli session may have expired during a long upload:
                // keep the mode-700 directory and its mode-600 config so the
                // owner can store it after a fresh sign-in, never print it.
                eprintln!(
                    "dji-import: could not store the rotated Proton Drive session ({e}); kept at {}",
                    config.display()
                );
                std::mem::forget(private);
            }
        }
    }
    result
}
