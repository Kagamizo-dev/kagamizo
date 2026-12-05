//! What the installer decides, apart from what it runs: whether the drive
//! named is the laptop's own, whether the owner really said to erase it,
//! and the exact commands. These are functions of their inputs, so they are
//! tested without a drive (below); ./main.rs asks, runs and reports.
//!
//! The plan it follows is fixed at build time (YOGA_INSTALL, from Nix): the
//! one drive, the script that lays it out (disko's, from the workstation's
//! own declaration), the system to install, by its store path, and our
//! cache to fetch it from. It installs that system and no other.
use serde::Deserialize;
use std::path::Path;

#[derive(Deserialize, Debug, Clone)]
pub struct Plan {
    /// The drive erased, as a device path: /dev/nvme0n1.
    pub disk: String,
    /// disko's script for the declared layout: it destroys what is on the
    /// drive, asks for the passphrase, formats and mounts at /mnt.
    pub layout: String,
    /// The workstation's system, as a store path in the cache.
    pub system: String,
    /// Our cache, as an address, and the key its paths are signed with.
    pub substituter: String,
    pub key: String,
    /// The cache's host, to see whether the network is up.
    pub host: String,
}

/// The word that must be typed, whole, for the drive to be erased.
pub const ERASE: &str = "ERASE";

pub fn confirmed(typed: &str) -> bool {
    typed.trim() == ERASE
}

/// What is known of a drive, read from the kernel's own description of it.
#[derive(Debug, PartialEq, Eq)]
pub struct Drive {
    pub model: String,
    /// In whole gigabytes (10^9 bytes).
    pub gigabytes: u64,
    pub removable: bool,
}

/// The drive at `device`, as `sys` (the kernel's /sys) describes it, or why
/// it cannot be the one to install on.
pub fn drive(sys: &Path, device: &str) -> Result<Drive, String> {
    let name = device.strip_prefix("/dev/").ok_or(format!("{device} is not a device path"))?;
    let at = sys.join("block").join(name);
    let read = |file: &str| std::fs::read_to_string(at.join(file)).map(|s| s.trim().to_owned());
    let sectors: u64 = read("size").map_err(|_| format!("there is no drive {device} in this machine"))?.parse().map_err(|_| format!("{device} has no size"))?;
    let found = Drive { model: read("device/model").unwrap_or_default(), gigabytes: sectors * 512 / 1_000_000_000, removable: read("removable").map(|r| r == "1").unwrap_or(false) };
    if found.removable {
        return Err(format!("{device} is a removable drive, not the laptop's own"));
    }
    if found.gigabytes < 64 {
        return Err(format!("{device} is {} GB, too small to be the laptop's drive", found.gigabytes));
    }
    Ok(found)
}

/// The install command, whole: the pinned system into /mnt, from our cache,
/// with no root password asked for and no channel copied.
pub fn install(plan: &Plan) -> Vec<String> {
    ["nixos-install", "--system", &plan.system, "--root", "/mnt", "--no-root-passwd", "--no-channel-copy", "--option", "extra-substituters", &plan.substituter, "--option", "extra-trusted-public-keys", &plan.key]
        .iter()
        .map(|s| (*s).to_owned())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sys(name: &str, size: &str, removable: &str) -> std::path::PathBuf {
        let root = std::env::temp_dir().join(format!("yoga-install-{}-{name}-{removable}-{size}", std::process::id()));
        let at = root.join("block").join(name);
        std::fs::create_dir_all(at.join("device")).unwrap();
        std::fs::write(at.join("size"), size).unwrap();
        std::fs::write(at.join("removable"), removable).unwrap();
        std::fs::write(at.join("device/model"), "TEST NVMe  \n").unwrap();
        root
    }

    #[test]
    fn only_the_whole_word_erases() {
        assert!(confirmed("ERASE") && confirmed(" ERASE\n"));
        for no in ["", "erase", "yes", "y", "ERASE it", "ERAS"] {
            assert!(!confirmed(no), "{no:?}");
        }
    }

    #[test]
    fn the_laptops_own_drive_is_described() {
        // 512 GB in 512-byte sectors.
        let root = sys("nvme0n1", "1000215216", "0");
        assert_eq!(drive(&root, "/dev/nvme0n1"), Ok(Drive { model: "TEST NVMe".into(), gigabytes: 512, removable: false }));
    }

    #[test]
    fn a_stick_a_small_drive_and_a_missing_one_are_refused() {
        assert!(drive(&sys("sda", "1000215216", "1"), "/dev/sda").unwrap_err().contains("removable"));
        assert!(drive(&sys("nvme0n1", "60000000", "0"), "/dev/nvme0n1").unwrap_err().contains("too small"));
        assert!(drive(&sys("nvme0n1", "1000215216", "0"), "/dev/nvme1n1").unwrap_err().contains("no drive"));
        assert!(drive(Path::new("/nonexistent"), "nvme0n1").unwrap_err().contains("not a device path"));
    }

    #[test]
    fn the_install_is_the_pinned_system_from_our_cache() {
        let plan = Plan { disk: "/dev/nvme0n1".into(), layout: "/l".into(), system: "/nix/store/abc-nixos-system-yoga".into(), substituter: "https://cache.example".into(), key: "cache.example:KEY=".into(), host: "cache.example".into() };
        let c = install(&plan);
        assert_eq!(c[..5], ["nixos-install", "--system", "/nix/store/abc-nixos-system-yoga", "--root", "/mnt"]);
        assert!(c.contains(&"--no-root-passwd".to_owned()) && c.contains(&"https://cache.example".to_owned()) && c.contains(&"cache.example:KEY=".to_owned()));
    }
}
