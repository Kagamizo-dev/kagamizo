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
    /// The install on a drive inside the laptop, and on one that travels.
    pub inside: Install,
    pub portable: Install,
    /// Our cache, as an address, and the key its paths are signed with.
    pub substituter: String,
    pub key: String,
    /// The cache's host, to see whether the network is up.
    pub host: String,
    /// The agent on this machine, as a whole command: the harness, started
    /// holding the one key it needs, read from Proton Pass.
    pub agent: Vec<String>,
}

/// One install: where its layout writes, the layout, the system.
#[derive(Deserialize, Debug, Clone)]
pub struct Install {
    /// The path disko's script writes to. No drive's name is built in: the
    /// installer points this path at the drive the owner picks.
    pub target: String,
    /// disko's script for the declared layout: it destroys what is on the
    /// drive, asks for the passphrase, formats and mounts at /mnt.
    pub layout: String,
    /// The workstation's system, as a store path in the cache.
    pub system: String,
}

/// The word that must be typed, whole, for a drive to be erased.
pub const ERASE: &str = "ERASE";

pub fn confirmed(typed: &str) -> bool {
    typed.trim() == ERASE
}

/// The smallest drive taken, in gigabytes: what is sold as 32 GB holds a
/// little under 30.
pub const SMALLEST: u64 = 28;

/// How a drive is attached, as the kernel's own tree of devices says. A
/// drive is never judged by what it is called.
#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum Attached {
    /// On a USB port: a stick, a drive in an enclosure, a card in a reader.
    Usb,
    /// A memory card in a slot of the laptop's own.
    Card,
    /// Inside the laptop.
    Inside,
}

impl std::fmt::Display for Attached {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Attached::Usb => "on USB",
            Attached::Card => "a card",
            Attached::Inside => "inside the laptop",
        })
    }
}

/// A drive this machine has.
#[derive(Debug, PartialEq, Eq, Clone)]
pub struct Drive {
    /// Its device path, /dev/sdb.
    pub device: String,
    pub model: String,
    /// In whole gigabytes (10^9 bytes).
    pub gigabytes: u64,
    pub attached: Attached,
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

/// Every real drive `sys` (the kernel's /sys) describes, with how each is
/// attached. /sys/block/<name> is a link into the tree of devices: a drive
/// reached through a USB controller has `usb` on that path, whatever kind
/// of drive it is and whatever it is called. Things that are not drives
/// (loops, compressed memory, optical) have no device behind them and are
/// left out.
pub fn drives(sys: &Path) -> Vec<Drive> {
    let mut found = Vec::new();
    let Ok(entries) = std::fs::read_dir(sys.join("block")) else {
        return found;
    };
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        let at = entry.path();
        if !at.join("device").exists() || name.starts_with("sr") || name.starts_with("fd") {
            continue;
        }
        let read = |file: &str| std::fs::read_to_string(at.join(file)).map(|s| s.trim().to_owned());
        let Some(sectors) = read("size").ok().and_then(|s| s.parse::<u64>().ok()).filter(|s| *s > 0) else {
            continue;
        };
        let path = std::fs::canonicalize(&at).unwrap_or(at.clone());
        let on_usb = path.components().any(|c| c.as_os_str().to_string_lossy().starts_with("usb"));
        let attached = if on_usb {
            Attached::Usb
        } else if name.starts_with("mmcblk") {
            Attached::Card
        } else {
            Attached::Inside
        };
        found.push(Drive { device: format!("/dev/{name}"), model: read("device/model").unwrap_or_default(), gigabytes: sectors * 512 / 1_000_000_000, attached });
    }
    found.sort_by(|a, b| a.device.cmp(&b.device));
    found
}

/// The drives the system may be put on outside the laptop: on USB or a
/// card, not the stick this runs from, and large enough. Nothing inside
/// the laptop is ever among them.
pub fn externals(all: &[Drive], stick: Option<&str>) -> Vec<Drive> {
    let stick = stick.map(|s| format!("/dev/{}", whole(s)));
    all.iter().filter(|d| d.attached != Attached::Inside && Some(&d.device) != stick.as_ref() && d.gigabytes >= SMALLEST).cloned().collect()
}

/// The smallest internal drive the system is put on, in gigabytes. A
/// cache part beside the main drive (an Optane module) is far below it.
pub const SMALLEST_INSIDE: u64 = 100;

/// The drives the kernel has logged read or write errors on since it
/// started, by device name, from its own messages. A drive that fails to
/// read is not one to put a system on.
pub fn faulty(messages: &str) -> std::collections::BTreeSet<String> {
    let mut found = std::collections::BTreeSet::new();
    for line in messages.lines().filter(|l| l.contains("I/O error") || l.contains("I/O Error") || l.contains("medium error")) {
        // "… critical medium error, dev nvme0n1, sector …", "Buffer I/O
        // error on dev nvme0n1, logical block …", "nvme0n1: I/O Cmd(0x2) …".
        if let Some(at) = line.find("dev ") {
            let name: String = line[at + 4..].chars().take_while(|c| c.is_ascii_alphanumeric()).collect();
            if !name.is_empty() {
                found.insert(whole(&name).to_owned());
            }
        }
        for word in line.split_whitespace() {
            if let Some(name) = word.strip_suffix(':') {
                if (name.starts_with("nvme") || name.starts_with("sd") || name.starts_with("mmcblk")) && name.chars().all(|c| c.is_ascii_alphanumeric()) {
                    found.insert(whole(name).to_owned());
                }
            }
        }
    }
    found
}

/// The drives inside the laptop, each with whether the system may be put
/// on it: large enough, and with no error logged against it.
pub fn internals(all: &[Drive], faulty: &std::collections::BTreeSet<String>) -> Vec<(Drive, Result<(), String>)> {
    all.iter()
        .filter(|d| d.attached == Attached::Inside)
        .map(|d| {
            let name = d.device.trim_start_matches("/dev/");
            let fit = if faulty.contains(name) {
                Err("reporting read errors, not used".to_owned())
            } else if d.gigabytes < SMALLEST_INSIDE {
                Err(format!("under {SMALLEST_INSIDE} GB, not a main drive"))
            } else {
                Ok(())
            };
            (d.clone(), fit)
        })
        .collect()
}

/// How much of each end of a drive is cleared and tested: the partition
/// tables, old and new, live there.
pub const ENDS: u64 = 1 << 20;

/// Clears both ends of a drive and has the drive confirm it kept the
/// writes. A drive that has failed into read-only, or cannot write where
/// the partition table goes, fails here, with the kernel's own reason,
/// before any layout is tried. It also removes every old partition table.
pub fn takes_writes(device: &Path) -> std::io::Result<()> {
    use std::io::{Seek, SeekFrom, Write};
    let mut drive = std::fs::OpenOptions::new().write(true).open(device)?;
    let size = drive.seek(SeekFrom::End(0))?;
    let span = ENDS.min(size);
    let blank = vec![0u8; span as usize];
    drive.seek(SeekFrom::Start(0))?;
    drive.write_all(&blank)?;
    drive.seek(SeekFrom::Start(size - span))?;
    drive.write_all(&blank)?;
    drive.sync_all()
}

/// The name of the one tmux session the stick keeps.
pub const SESSION: &str = "yoga";

/// The workspace, as the tmux commands that make it, in order: four
/// windows in one session. With an agent, the first window is the agent
/// and is the one shown; without, the terminal is.
///
///   agent     the harness, holding its key (only with an agent)
///   watch     two panes: the kernel's messages as they come, and the
///             drives, redrawn every five seconds
///   terminal  a root shell, to probe and to check what the agent says
///   install   this installer's own choices
pub fn workspace(agent: Option<&[String]>) -> Vec<Vec<String>> {
    let words = |w: &[&str]| w.iter().map(|s| (*s).to_owned()).collect::<Vec<String>>();
    let mut made = Vec::new();
    let first = match agent {
        Some(command) => {
            let mut new = words(&["new-session", "-d", "-s", SESSION, "-n", "agent"]);
            new.extend(command.iter().cloned());
            made.push(new);
            made.push(words(&["new-window", "-t", SESSION, "-n", "watch", "dmesg", "--follow", "--ctime"]));
            "agent"
        }
        None => {
            made.push(words(&["new-session", "-d", "-s", SESSION, "-n", "watch", "dmesg", "--follow", "--ctime"]));
            "terminal"
        }
    };
    made.push(words(&["split-window", "-h", "-t", &format!("{SESSION}:watch"), "watch", "--interval", "5", "lsblk", "-o", "NAME,TRAN,SIZE,TYPE,FSTYPE,MOUNTPOINTS"]));
    made.push(words(&["new-window", "-t", SESSION, "-n", "terminal"]));
    made.push(words(&["new-window", "-t", SESSION, "-n", "install", "yoga-install"]));
    made.push(words(&["select-window", "-t", &format!("{SESSION}:{first}")]));
    made
}

/// The first address in what a program printed, if there is one: the
/// sign-in link, to be drawn as a code a phone can read.
pub fn link(printed: &str) -> Option<&str> {
    printed.split_whitespace().find(|w| w.starts_with("https://"))
}

/// Whether the storage controller is in Intel's RAID (RST) mode, from the
/// machine's own list of PCI devices.
pub fn raid_mode(pci: &str) -> bool {
    pci.lines().any(|l| l.contains("RAID bus controller") || l.contains("[RAID mode]"))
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

    /// A machine as the kernel would describe it: each drive a link from
    /// block/<name> into a tree of devices, as on the real thing.
    fn machine(drives: &[(&str, &str, &str)]) -> std::path::PathBuf {
        static NEXT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        let n = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let root = std::env::temp_dir().join(format!("yoga-install-{}-{n}", std::process::id()));
        std::fs::create_dir_all(root.join("block")).unwrap();
        for (name, behind, sectors) in drives {
            let real = root.join("devices").join(behind).join("block").join(name);
            std::fs::create_dir_all(&real).unwrap();
            std::fs::write(real.join("size"), sectors).unwrap();
            if !behind.starts_with("virtual") {
                std::fs::create_dir_all(real.join("device")).unwrap();
                std::fs::write(real.join("device/model"), format!("model of {name}\n")).unwrap();
            }
            std::os::unix::fs::symlink(&real, root.join("block").join(name)).unwrap();
        }
        root
    }

    /// The owner's laptop as it showed itself: two drives inside, the
    /// stick and a drive on USB, and things that are not drives.
    fn yoga() -> std::path::PathBuf {
        machine(&[
            ("nvme0n1", "pci0000:00/0000:00:1d.0/0000:3d:00.0/nvme/nvme0", "1000215216"),
            ("nvme1n1", "pci0000:00/0000:00:1d.4/0000:3e:00.0/nvme/nvme1", "62533296"),
            ("sda", "pci0000:00/0000:00:14.0/usb1/1-1/1-1:1.0/host0/target0:0:0/0:0:0:0", "30000000"),
            ("sdb", "pci0000:00/0000:00:14.0/usb2/2-2/2-2:1.0/host1/target1:0:0/1:0:0:0", "125045424"),
            ("loop0", "virtual", "9000000"),
            ("zram0", "virtual", "16000000"),
        ])
    }

    fn names(drives: &[Drive]) -> Vec<&str> {
        drives.iter().map(|d| d.device.as_str()).collect()
    }

    #[test]
    fn only_the_whole_word_erases() {
        assert!(confirmed("ERASE") && confirmed(" ERASE\n"));
        for no in ["", "erase", "yes", "y", "ERASE it", "ERAS"] {
            assert!(!confirmed(no), "{no:?}");
        }
    }

    #[test]
    fn a_drive_is_known_by_how_it_is_attached() {
        let all = drives(&yoga());
        let how: Vec<(&str, Attached)> = all.iter().map(|d| (d.device.as_str(), d.attached)).collect();
        assert_eq!(how, [("/dev/nvme0n1", Attached::Inside), ("/dev/nvme1n1", Attached::Inside), ("/dev/sda", Attached::Usb), ("/dev/sdb", Attached::Usb)]);
        assert_eq!(all[3], Drive { device: "/dev/sdb".into(), model: "model of sdb".into(), gigabytes: 64, attached: Attached::Usb });
    }

    #[test]
    fn nothing_inside_the_laptop_is_ever_offered_as_external() {
        let all = drives(&yoga());
        // Both internal drives stay out, with the stick known or not.
        for stick in [Some("sda"), Some("/dev/sda1"), None, Some("nvme1n1p1")] {
            let offered = externals(&all, stick);
            assert!(offered.iter().all(|d| d.attached != Attached::Inside), "{stick:?}");
        }
        assert_eq!(names(&externals(&all, Some("sda"))), ["/dev/sdb"]);
    }

    #[test]
    fn the_name_decides_nothing() {
        // An NVMe drive in a USB enclosure is external; a drive called sdX
        // on the laptop's own controller is inside.
        let root = machine(&[
            ("nvme0n1", "pci0000:00/0000:00:0d.0/usb4/4-1/4-1:1.0/nvme/nvme0", "500118192"),
            ("sda", "pci0000:00/0000:00:17.0/ata1/host0/target0:0:0/0:0:0:0", "500118192"),
        ]);
        let all = drives(&root);
        assert_eq!(names(&externals(&all, None)), ["/dev/nvme0n1"]);
        let inside = internals(&all, &Default::default());
        assert_eq!((inside.len(), inside[0].0.device.as_str(), inside[0].1.is_ok()), (1, "/dev/sda", true));
    }

    #[test]
    fn the_stick_a_small_drive_and_a_card_are_each_handled() {
        let root = machine(&[
            ("sda", "pci0000:00/0000:00:14.0/usb1/1-1/host0", "30000000"),
            ("sdb", "pci0000:00/0000:00:14.0/usb1/1-2/host1", "31000000"),
            ("sdc", "pci0000:00/0000:00:14.0/usb1/1-3/host2", "125045424"),
            ("mmcblk0", "pci0000:00/0000:00:1c.0/0000:02:00.0/rtsx_pci/mmc_host/mmc0", "124735488"),
        ]);
        let all = drives(&root);
        // sda is the stick, sdb is 15 GB; the 64 GB drive and the card remain.
        assert_eq!(names(&externals(&all, Some("sda1"))), ["/dev/mmcblk0", "/dev/sdc"]);
        assert!(externals(&drives(&machine(&[("sda", "pci0000:00/usb1/1-1", "30000000")])), Some("sda")).is_empty());
        assert!(internals(&all, &Default::default()).is_empty());
    }

    /// The kernel's errors as the owner's laptop printed them, 2026-12-07.
    const ERRORS: &str = "[Sun Dec  6 20:52:42 2026] nvme0n1: I/O Cmd(0x2) @ LBA 57149432, 8 blocks, I/O Error (sct 0x2 / sc 0x81) MORE DNR\n[Sun Dec  6 20:52:42 2026] critical medium error, dev nvme0n1, sector 57149432 op 0x0:(READ) flags 0x80700 phys_seg 1 prio class 2\n[Sun Dec  6 20:52:42 2026] Buffer I/O error on dev nvme0n1, logical block 7143679, async page read\n";

    #[test]
    fn the_drive_the_kernel_could_not_read_is_named() {
        assert_eq!(faulty(ERRORS).into_iter().collect::<Vec<_>>(), ["nvme0n1"]);
        assert!(faulty("[ 1.0] usb 1-1: new high-speed USB device\n[ 2.0] EXT4-fs (dm-0): mounted\n").is_empty());
        assert_eq!(faulty("Buffer I/O error on dev sdb1, logical block 3, async page read\n").into_iter().collect::<Vec<_>>(), ["sdb"]);
    }

    #[test]
    fn the_failing_cache_part_cannot_be_installed_on_and_the_main_drive_can() {
        // The owner's laptop on its second start: the 29 GB part is nvme0n1
        // and is the one with errors; the 512 GB drive is nvme1n1.
        let root = machine(&[
            ("nvme0n1", "pci0000:00/0000:00:1d.0/0000:55:00.0/nvme/nvme0", "57149440"),
            ("nvme1n1", "pci0000:00/0000:00:1d.4/0000:56:00.0/nvme/nvme1", "1000215216"),
            ("sda", "pci0000:00/0000:00:14.0/usb3/3-4/host0", "244277248"),
        ]);
        let inside = internals(&drives(&root), &faulty(ERRORS));
        let fits: Vec<(&str, bool)> = inside.iter().map(|(d, fit)| (d.device.as_str(), fit.is_ok())).collect();
        assert_eq!(fits, [("/dev/nvme0n1", false), ("/dev/nvme1n1", true)]);
        assert!(inside[0].1.as_ref().unwrap_err().contains("read errors"));
        // With no error logged, the small part is still not a main drive.
        let quiet = internals(&drives(&root), &Default::default());
        assert!(quiet[0].1.as_ref().unwrap_err().contains("not a main drive"));
        // And if the names swap, as they did between two starts, the fault
        // follows the drive that has it, not the name.
        let swapped = "critical medium error, dev nvme1n1, sector 57149432 op 0x0:(READ)\n";
        let other = internals(&drives(&root), &faulty(swapped));
        assert!(other.iter().all(|(_, fit)| fit.is_err()));
    }

    #[test]
    fn the_controllers_raid_mode_is_read_from_the_hardware_list() {
        assert!(raid_mode("00:17.0 RAID bus controller [0104]: Intel Corporation 82801 Mobile SATA Controller [RAID mode] [8086:282a] (rev 30)\n"));
        assert!(!raid_mode("00:17.0 SATA controller [0106]: Intel Corporation Ice Lake-LP SATA Controller [AHCI mode] [8086:34d3] (rev 30)\n"));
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
    fn both_ends_of_a_drive_are_cleared_and_the_middle_is_left() {
        let at = std::env::temp_dir().join(format!("yoga-drive-{}", std::process::id()));
        std::fs::write(&at, vec![7u8; 3 * ENDS as usize]).unwrap();
        takes_writes(&at).unwrap();
        let now = std::fs::read(&at).unwrap();
        let end = ENDS as usize;
        assert!(now[..end].iter().all(|b| *b == 0));
        assert!(now[end..2 * end].iter().all(|b| *b == 7));
        assert!(now[2 * end..].iter().all(|b| *b == 0));
        std::fs::remove_file(&at).unwrap();
    }

    #[test]
    fn a_drive_that_refuses_writes_is_said_before_any_layout() {
        let at = std::env::temp_dir().join(format!("yoga-none-{}", std::process::id()));
        assert!(takes_writes(&at.join("absent")).is_err());
    }

    #[test]
    fn the_workspace_is_four_windows_with_the_agent_shown() {
        let agent = vec!["secretspec".to_owned(), "run".to_owned(), "--".to_owned(), "opencode".to_owned()];
        let made = workspace(Some(&agent));
        let windows: Vec<&str> = made.iter().filter(|c| c[0] == "new-session" || c[0] == "new-window").map(|c| c[c.iter().position(|w| w == "-n").unwrap() + 1].as_str()).collect();
        assert_eq!(windows, ["agent", "watch", "terminal", "install"]);
        assert!(made[0].ends_with(&agent));
        assert_eq!(made.iter().filter(|c| c[0] == "split-window").count(), 1);
        assert_eq!(made.last().unwrap()[2], "yoga:agent");
    }

    #[test]
    fn without_an_agent_the_workspace_opens_on_the_terminal() {
        let made = workspace(None);
        assert!(made.iter().all(|c| !c.contains(&"agent".to_owned())));
        assert_eq!(made.last().unwrap()[2], "yoga:terminal");
    }

    #[test]
    fn the_sign_in_link_is_found_in_what_was_printed() {
        assert_eq!(link("Please open the following URL:\n\nhttps://account.proton.me/x?y=1\n\nWaiting"), Some("https://account.proton.me/x?y=1"));
        assert_eq!(link("Waiting for authentication"), None);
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
        let one = |system: &str| Install { target: "/dev/t".into(), layout: "/l".into(), system: system.into() };
        let plan = Plan { inside: one("/nix/store/abc-nixos-system-yoga"), portable: one("/nix/store/def-nixos-system-yoga"), substituter: "https://cache.example".into(), key: "cache.example:KEY=".into(), host: "cache.example".into(), agent: vec![] };
        assert_eq!(install(&plan, &plan.portable.system)[2], "/nix/store/def-nixos-system-yoga");
        let c = install(&plan, &plan.inside.system);
        assert_eq!(c[..5], ["nixos-install", "--system", "/nix/store/abc-nixos-system-yoga", "--root", "/mnt"]);
        assert!(c.contains(&"--no-root-passwd".to_owned()) && c.contains(&"https://cache.example".to_owned()) && c.contains(&"cache.example:KEY=".to_owned()));
    }
}
