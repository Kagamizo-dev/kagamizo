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
    /// The same system for a drive that travels.
    pub portable: Portable,
}

#[derive(Deserialize, Debug, Clone)]
pub struct Portable {
    /// The path the layout writes to; the installer points it at the drive
    /// chosen.
    pub target: String,
    pub layout: String,
    pub system: String,
}

/// The smallest external drive taken, in gigabytes: what is sold as 32 GB
/// holds a little under 30.
pub const SMALLEST_EXTERNAL: u64 = 28;

/// A drive the system could be put on, outside the laptop.
#[derive(Debug, PartialEq, Eq, Clone)]
pub struct External {
    /// Its device path, /dev/sdb.
    pub device: String,
    pub model: String,
    pub gigabytes: u64,
}

/// The whole drive a partition or drive name belongs to: sda1 is on sda,
/// nvme0n1p2 on nvme0n1, mmcblk0p1 on mmcblk0.
pub fn whole(name: &str) -> &str {
    let name = name.strip_prefix("/dev/").unwrap_or(name);
    if name.starts_with("nvme") || name.starts_with("mmcblk") {
        match name.rfind('p') {
            Some(at) if at > 0 && name[at + 1..].chars().all(|c| c.is_ascii_digit()) && !name[at + 1..].is_empty() && name[..at].ends_with(|c: char| c.is_ascii_digit()) => &name[..at],
            _ => name,
        }
    } else {
        name.trim_end_matches(|c: char| c.is_ascii_digit())
    }
}

/// The drives the system may be put on outside the laptop: every real
/// drive `sys` describes, except the laptop's own (`internal`), the stick
/// this runs from (`stick`), and any too small. Never the internal drive,
/// whatever it is called, and never the stick.
pub fn externals(sys: &Path, internal: &str, stick: Option<&str>) -> Vec<External> {
    let internal = whole(internal).to_owned();
    let stick = stick.map(|s| whole(s).to_owned());
    let mut found = Vec::new();
    let Ok(entries) = std::fs::read_dir(sys.join("block")) else {
        return found;
    };
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        let real = ["sd", "nvme", "mmcblk", "vd"].iter().any(|p| name.starts_with(p));
        if !real || name == internal || Some(&name) == stick.as_ref() {
            continue;
        }
        let read = |file: &str| std::fs::read_to_string(entry.path().join(file)).map(|s| s.trim().to_owned());
        let Some(sectors) = read("size").ok().and_then(|s| s.parse::<u64>().ok()) else {
            continue;
        };
        let gigabytes = sectors * 512 / 1_000_000_000;
        if gigabytes < SMALLEST_EXTERNAL {
            continue;
        }
        found.push(External { device: format!("/dev/{name}"), model: read("device/model").unwrap_or_default(), gigabytes });
    }
    found.sort_by(|a, b| a.device.cmp(&b.device));
    found
}

/// The drive the running stick is on, from the mount table: whatever is
/// mounted at /iso.
pub fn stick(mounts: &str) -> Option<String> {
    mounts.lines().filter_map(|l| {
        let mut parts = l.split_whitespace();
        let (source, at) = (parts.next()?, parts.next()?);
        (at == "/iso").then(|| whole(source).to_owned())
    }).next()
}

/// The choice typed at a numbered list: a whole number from 1 to `count`.
pub fn chosen(typed: &str, count: usize) -> Option<usize> {
    typed.trim().parse::<usize>().ok().filter(|n| (1..=count).contains(n)).map(|n| n - 1)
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
pub fn install(plan: &Plan, system: &str) -> Vec<String> {
    ["nixos-install", "--system", system, "--root", "/mnt", "--no-root-passwd", "--no-channel-copy", "--option", "extra-substituters", &plan.substituter, "--option", "extra-trusted-public-keys", &plan.key]
        .iter()
        .map(|s| (*s).to_owned())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sys(name: &str, size: &str, removable: &str) -> std::path::PathBuf {
        // Its own directory each time: the tests run side by side.
        static NEXT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        let n = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let root = std::env::temp_dir().join(format!("yoga-install-{}-{n}-{name}-{removable}-{size}", std::process::id()));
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

    fn machine() -> std::path::PathBuf {
        static NEXT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        let n = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let root = std::env::temp_dir().join(format!("yoga-install-{}-machine-{n}", std::process::id()));
        // The laptop's drive, the stick, a 64 GB SSD, a 16 GB stick, an SD
        // card, and things that are not drives.
        for (name, sectors) in [("nvme0n1", "1000215216"), ("sda", "30000000"), ("sdb", "125045424"), ("sdc", "31000000"), ("mmcblk0", "124735488"), ("loop0", "9000000"), ("zram0", "16000000"), ("sr0", "2000000")] {
            let at = root.join("block").join(name);
            std::fs::create_dir_all(at.join("device")).unwrap();
            std::fs::write(at.join("size"), sectors).unwrap();
            std::fs::write(at.join("device/model"), format!("model of {name}\n")).unwrap();
        }
        root
    }

    #[test]
    fn the_laptops_own_drive_and_the_stick_are_never_offered() {
        let offered: Vec<String> = externals(&machine(), "/dev/nvme0n1", Some("sda")).into_iter().map(|e| e.device).collect();
        assert_eq!(offered, ["/dev/mmcblk0", "/dev/sdb"]);
        // Whatever the stick is called, and with no stick known at all, the
        // internal drive is still never there.
        for stick in [None, Some("sdb"), Some("/dev/sdb1"), Some("nvme0n1p1")] {
            assert!(externals(&machine(), "/dev/nvme0n1", stick).iter().all(|e| e.device != "/dev/nvme0n1"), "{stick:?}");
        }
        assert!(externals(&machine(), "/dev/nvme0n1", Some("/dev/sdb1")).iter().all(|e| e.device != "/dev/sdb"));
    }

    #[test]
    fn a_drive_too_small_and_a_thing_that_is_no_drive_are_not_offered() {
        let offered = externals(&machine(), "/dev/nvme0n1", None);
        assert!(offered.iter().all(|e| !["/dev/sdc", "/dev/loop0", "/dev/zram0", "/dev/sr0", "/dev/sda"].contains(&e.device.as_str())));
        assert_eq!(offered.iter().find(|e| e.device == "/dev/sdb").map(|e| (e.gigabytes, e.model.as_str())), Some((64, "model of sdb")));
    }

    #[test]
    fn a_partition_names_its_whole_drive() {
        for (part, drive) in [("sda1", "sda"), ("/dev/sdb12", "sdb"), ("nvme0n1p2", "nvme0n1"), ("nvme0n1", "nvme0n1"), ("mmcblk0p1", "mmcblk0"), ("mmcblk0", "mmcblk0"), ("sdc", "sdc")] {
            assert_eq!(whole(part), drive, "{part}");
        }
    }

    #[test]
    fn the_stick_is_what_is_mounted_at_iso() {
        let mounts = "tmpfs / tmpfs rw 0 0\n/dev/sda1 /iso iso9660 ro 0 0\n/dev/loop0 /nix/.ro-store squashfs ro 0 0\n";
        assert_eq!(stick(mounts).as_deref(), Some("sda"));
        assert_eq!(stick("tmpfs / tmpfs rw 0 0\n"), None);
    }

    #[test]
    fn a_choice_is_a_number_on_the_list() {
        assert_eq!((chosen("1", 3), chosen(" 3\n", 3)), (Some(0), Some(2)));
        for no in ["0", "4", "", "one", "-1", "1.5"] {
            assert_eq!(chosen(no, 3), None, "{no:?}");
        }
    }

    #[test]
    fn the_install_is_the_pinned_system_from_our_cache() {
        let portable = Portable { target: "/dev/yoga-target".into(), layout: "/pl".into(), system: "/nix/store/def-nixos-system-yoga".into() };
        let plan = Plan { disk: "/dev/nvme0n1".into(), layout: "/l".into(), system: "/nix/store/abc-nixos-system-yoga".into(), substituter: "https://cache.example".into(), key: "cache.example:KEY=".into(), host: "cache.example".into(), portable };
        assert_eq!(install(&plan, &plan.portable.system)[2], "/nix/store/def-nixos-system-yoga");
        let c = install(&plan, &plan.system);
        assert_eq!(c[..5], ["nixos-install", "--system", "/nix/store/abc-nixos-system-yoga", "--root", "/mnt"]);
        assert!(c.contains(&"--no-root-passwd".to_owned()) && c.contains(&"https://cache.example".to_owned()) && c.contains(&"cache.example:KEY=".to_owned()));
    }
}
