//! image-publish: puts one file in the cache's bucket under a name, so it
//! has a plain address on our own domain (the owner, 2026-12-04: an image
//! is fetched from the domain, not from GitHub).
//!
//!   image-publish FILE NAME
//!
//! FILE goes to `NAME` in the bucket, and its SHA-256 beside it at
//! `NAME.sha256`; both are then read at https://<cache host>/NAME. NAME
//! must be under images/, so nothing of the build cache itself can be
//! written over.
//!
//! The bucket's keys are the cache profile's (R2_ACCESS_KEY_ID,
//! R2_SECRET_ACCESS_KEY). When they are not in the environment the program
//! starts itself again under `secretspec run --profile cache`, which reads
//! them from Proton Pass; they are never printed or written.
use rusty_s3::{Bucket, Credentials, S3Action, UrlStyle};
use sha2::{Digest, Sha256};
use std::io::Read;
use std::process::{Command, ExitCode};
use std::time::Duration;

/// Where the bucket is, fixed at build time (from Nix).
const ENDPOINT: &str = env!("PUBLISH_ENDPOINT");
const BUCKET: &str = env!("PUBLISH_BUCKET");
const HOST: &str = env!("PUBLISH_HOST");
const SPEC: &str = env!("PUBLISH_SPEC");

/// A name this program may write: under images/, plain, with no way up.
fn allowed(name: &str) -> bool {
    name.strip_prefix("images/").is_some_and(|rest| !rest.is_empty() && rest.split('/').all(|part| !part.is_empty() && part != "." && part != ".." && part.bytes().all(|b| b.is_ascii_alphanumeric() || b"-._".contains(&b))))
}

fn sha256(path: &str) -> Result<(String, u64), String> {
    let mut file = std::fs::File::open(path).map_err(|e| format!("{path}: {e}"))?;
    let (mut hash, mut buffer, mut size) = (Sha256::new(), vec![0u8; 1 << 20], 0u64);
    loop {
        let n = file.read(&mut buffer).map_err(|e| format!("{path}: {e}"))?;
        if n == 0 {
            break;
        }
        hash.update(&buffer[..n]);
        size += n as u64;
    }
    Ok((hash.finalize().iter().map(|b| format!("{b:02x}")).collect(), size))
}

fn put(bucket: &Bucket, keys: &Credentials, name: &str, kind: &str, size: u64, body: impl Read) -> Result<(), String> {
    let signed = bucket.put_object(Some(keys), name).sign(Duration::from_secs(3600));
    ureq::put(signed.as_str()).set("Content-Type", kind).set("Content-Length", &size.to_string()).send(body).map(drop).map_err(|e| match e {
        ureq::Error::Status(code, _) => format!("{name}: the bucket answered {code}"),
        ureq::Error::Transport(t) => format!("{name}: {t}"),
    })
}

fn run(args: &[String]) -> Result<(), String> {
    let [file, name] = args else {
        return Err("usage: image-publish FILE NAME".into());
    };
    if !allowed(name) {
        return Err(format!("{name} is not a name under images/"));
    }
    let (Ok(id), Ok(secret)) = (std::env::var("R2_ACCESS_KEY_ID"), std::env::var("R2_SECRET_ACCESS_KEY")) else {
        // Once more, with the keys from Proton Pass.
        if std::env::var_os("IMAGE_PUBLISH_AGAIN").is_some() {
            return Err("the cache profile gave no bucket keys".into());
        }
        let own = std::env::current_exe().map_err(|e| e.to_string())?;
        let status = Command::new("secretspec").args(["run", "--file", SPEC, "--profile", "cache", "--reason", "image-publish: publish an image on our domain", "--"]).arg(own).args(args).env("IMAGE_PUBLISH_AGAIN", "1").status().map_err(|e| format!("secretspec: {e}"))?;
        return if status.success() { Ok(()) } else { Err("publishing failed".into()) };
    };
    let bucket = Bucket::new(ENDPOINT.parse().map_err(|e| format!("{ENDPOINT}: {e}"))?, UrlStyle::Path, BUCKET, "auto").map_err(|e| e.to_string())?;
    let keys = Credentials::new(id, secret);
    let (digest, size) = sha256(file)?;
    put(&bucket, &keys, name, "application/octet-stream", size, std::fs::File::open(file).map_err(|e| format!("{file}: {e}"))?)?;
    let line = format!("{digest}  {}\n", name.rsplit('/').next().unwrap_or(name));
    put(&bucket, &keys, &format!("{name}.sha256"), "text/plain; charset=utf-8", line.len() as u64, line.as_bytes())?;
    println!("image-publish: https://{HOST}/{name} ({size} bytes, sha256 {digest})");
    Ok(())
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match run(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("image-publish: {e}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_plain_names_under_images_are_written() {
        for yes in ["images/yoga-installer.iso", "images/a/b.iso", "images/x.iso.sha256"] {
            assert!(allowed(yes), "{yes}");
        }
        for no in ["", "images/", "nar/abc.nar.zst", "images/../nar/x", "images//x", "/images/x", "images/x y", "nix-cache-info", "images/./x"] {
            assert!(!allowed(no), "{no}");
        }
    }

    #[test]
    fn a_files_digest_and_size_are_its_own() {
        let path = std::env::temp_dir().join(format!("image-publish-{}", std::process::id()));
        std::fs::write(&path, b"abc").unwrap();
        let (digest, size) = sha256(path.to_str().unwrap()).unwrap();
        assert_eq!((digest.as_str(), size), ("ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad", 3));
    }
}
