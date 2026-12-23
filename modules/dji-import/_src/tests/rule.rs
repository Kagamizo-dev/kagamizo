//! The crate's tests: the file-selection rule against the same cases the
//! Lean `selected` decides, the manifest's round trip, and the copy's
//! verification and resume. They use only the temporary directory, touch
//! no card and read no secret.

use std::fs;
use std::path::{Path, PathBuf};

use dji_import::{copy_one, extension, selected, verify, write_manifest};

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("dji-import-test-{}-{name}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn lists() -> (Vec<String>, Vec<String>) {
    let inc = ["mp4", "jpg", "thm", "scr", "db"]
        .iter()
        .map(|s| s.to_string())
        .collect();
    let exc = ["lrf"].iter().map(|s| s.to_string()).collect();
    (inc, exc)
}

#[test]
fn selection_rule() {
    let (inc, exc) = lists();
    let s = |p: &str| selected(&inc, &exc, Path::new(p));
    assert!(s("DCIM/DJI_001/DJI_20261129075903_0001_D.MP4"));
    assert!(s("DCIM/DJI_001/DJI_20261202074225_0042_D.JPG"));
    assert!(s("MISC/THM/DJI_001/DJI_20261129075903_0001_D.THM"));
    assert!(s("MISC/AC006.db"));
    assert!(!s("DCIM/DJI_001/DJI_20261129075903_0001_D.LRF"));
    assert!(!s("DCIM/DJI_001/notes.txt"));
    assert_eq!(extension(Path::new("a/b.c.MP4")), "mp4");
    assert_eq!(extension(Path::new("noext")), "");
    assert_eq!(extension(Path::new("MISC/AC006.db")), "db");
}

#[test]
fn manifest_round_trip() {
    let dir = scratch("manifest");
    fs::create_dir_all(dir.join("DCIM")).unwrap();
    fs::write(dir.join("DCIM/a.MP4"), b"payload").unwrap();
    let m = write_manifest(
        &dir,
        "dji-footage",
        "dji-import test",
        serde_json::json!({ "card": "test" }),
    )
    .unwrap();
    assert_eq!(m.count, 1);
    assert_eq!(m.bytes, 7);
    assert_eq!(m.files[0].sha256.len(), 64);
    assert!(verify(&dir).unwrap().is_empty());

    fs::write(dir.join("DCIM/a.MP4"), b"tampered").unwrap();
    let problems = verify(&dir).unwrap();
    assert_eq!(problems.len(), 1, "{problems:?}");
    assert!(problems[0].contains("a.MP4"));

    fs::write(dir.join("DCIM/a.MP4"), b"payload").unwrap();
    fs::write(dir.join("stray.bin"), b"x").unwrap();
    let problems = verify(&dir).unwrap();
    assert!(problems.iter().any(|p| p.contains("stray.bin")), "{problems:?}");
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn copy_verifies_and_resumes() {
    let dir = scratch("copy");
    let src = dir.join("src.bin");
    let dst = dir.join("out/nested/dst.bin");
    fs::write(&src, b"hello world").unwrap();

    let first = copy_one("nested/dst.bin", &src, &dst).unwrap();
    assert_eq!(fs::read(&dst).unwrap(), b"hello world");
    assert_eq!(first.bytes, 11);

    // A second run with the same copy verifies instead of rewriting.
    let again = copy_one("nested/dst.bin", &src, &dst).unwrap();
    assert_eq!(again.sha256, first.sha256);

    // A corrupt copy of the same size is rewritten from the source.
    fs::write(&dst, b"HELLO WORLD").unwrap();
    let fixed = copy_one("nested/dst.bin", &src, &dst).unwrap();
    assert_eq!(fs::read(&dst).unwrap(), b"hello world");
    assert_eq!(fixed.sha256, first.sha256);
    assert!(!dir.join("out/nested/dst.bin.dji-import-part").exists());
    let _ = fs::remove_dir_all(&dir);
}
