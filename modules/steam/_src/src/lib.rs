//! The host side of the Steam profile VM: the QEMU arguments that boot the
//! declared NixOS profile directly (kernel and initrd, root in RAM, the host's
//! Nix store over 9p) and the boot-test loop that times it to graphical.target.
//!
//! What to run is fixed at build time by Nix (modules/steam/steam.nix): the
//! profile's toplevel, kernel, initrd, closure registration, memory, cores and
//! GPU mode are baked in as environment variables. Nothing is guessed and
//! nothing is fetched at runtime.
pub mod session;

use std::ffi::OsString;
use std::io::{Read, Write};
use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt};
use std::path::{Path, PathBuf};
use std::process::{Command, ExitStatus, Stdio};
use std::time::{Duration, Instant};

/// Which GPU device QEMU gives the guest. `Gl` asks for virtio-gpu with
/// virgl (host OpenGL); `Virtio` is the 2D virtio-vga fallback.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Gpu {
    Gl,
    Virtio,
}

impl Gpu {
    pub fn parse(text: &str) -> Result<Self, String> {
        match text.trim() {
            "virtio-gl" | "gl" => Ok(Self::Gl),
            "virtio" => Ok(Self::Virtio),
            other => Err(format!(
                "GPU mode {other:?} is not one of virtio-gl, virtio"
            )),
        }
    }
}

#[derive(Debug, Clone)]
pub struct Config {
    pub qemu: String,
    pub toplevel: String,
    pub initrd: String,
    pub reginfo: String,
    pub name: String,
    pub memory_mb: u32,
    pub cores: u32,
    pub gpu: Gpu,
    pub home_gb: u32,
    pub mkfs_ext4: String,
    pub secretspec: String,
    pub spec: String,
    pub governance: String,
    pub secret_profile: String,
    pub account: String,
}

// Baked in at build time by Nix (modules/steam/steam.nix). A runtime
// environment variable of the same name overrides it, which is useful for
// pointing a development binary at another build without rebuilding it.
const BAKED_QEMU: Option<&str> = option_env!("STEAM_VM_QEMU");
const BAKED_TOPLEVEL: Option<&str> = option_env!("STEAM_VM_TOPLEVEL");
const BAKED_INITRD: Option<&str> = option_env!("STEAM_VM_INITRD");
const BAKED_REGINFO: Option<&str> = option_env!("STEAM_VM_REGINFO");
const BAKED_NAME: Option<&str> = option_env!("STEAM_VM_NAME");
const BAKED_MEMORY_MB: Option<&str> = option_env!("STEAM_VM_MEMORY_MB");
const BAKED_CORES: Option<&str> = option_env!("STEAM_VM_CORES");
const BAKED_GPU: Option<&str> = option_env!("STEAM_VM_GPU");
const BAKED_HOME_GB: Option<&str> = option_env!("STEAM_VM_HOME_GB");
const BAKED_MKFS_EXT4: Option<&str> = option_env!("STEAM_VM_MKFS_EXT4");
const BAKED_SECRETSPEC: Option<&str> = option_env!("STEAM_VM_SECRETSPEC");
const BAKED_SPEC: Option<&str> = option_env!("STEAM_VM_SPEC");
const BAKED_GOVERNANCE: Option<&str> = option_env!("STEAM_VM_GOVERNANCE");
const BAKED_SECRET_PROFILE: Option<&str> = option_env!("STEAM_VM_SECRET_PROFILE");
const BAKED_ACCOUNT: Option<&str> = option_env!("STEAM_VM_ACCOUNT");

const BAKED_HOME_IMAGE: Option<&str> = option_env!("STEAM_VM_HOME_IMAGE");
const BAKED_WORK_DIR: Option<&str> = option_env!("STEAM_VM_WORK_DIR");
const BAKED_XCHG_DIR: Option<&str> = option_env!("STEAM_VM_XCHG_DIR");
const BAKED_SHARED_DIR: Option<&str> = option_env!("STEAM_VM_SHARED_DIR");
const BAKED_KVM: Option<&str> = option_env!("STEAM_KVM");

/// A declared path from modules/steam/paths.nix, baked in by Nix. The
/// environment may override it (a development binary against another
/// build), but nothing defaults to a guessed directory.
fn declared(key: &str, baked: Option<&'static str>) -> String {
    std::env::var(key)
        .ok()
        .filter(|v| !v.is_empty())
        .or_else(|| baked.map(str::to_owned))
        .unwrap_or_default()
}

fn home_image() -> String {
    declared("STEAM_VM_HOME_IMAGE", BAKED_HOME_IMAGE)
}

fn work_root() -> String {
    declared("STEAM_VM_WORK_DIR", BAKED_WORK_DIR)
}

fn work_dir_name() -> String {
    Path::new(&work_root())
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default()
}

fn xchg_dir_name() -> String {
    Path::new(&declared("STEAM_VM_XCHG_DIR", BAKED_XCHG_DIR))
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default()
}

fn shared_dir_name() -> String {
    Path::new(&declared("STEAM_VM_SHARED_DIR", BAKED_SHARED_DIR))
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default()
}

fn kvm_path() -> String {
    declared("STEAM_KVM", BAKED_KVM)
}

fn value(key: &str, baked: Option<&'static str>) -> Result<String, String> {
    if let Ok(v) = std::env::var(key) {
        if !v.is_empty() {
            return Ok(v);
        }
    }
    baked
        .map(str::to_owned)
        .ok_or_else(|| format!("{key} is not set (baked in by Nix)"))
}

impl Config {
    /// Reads the declaration baked in by Nix.
    pub fn from_env() -> Result<Self, String> {
        let need = |key: &str, baked: Option<&'static str>| value(key, baked);
        let number = |key: &str, baked: Option<&'static str>| -> Result<u32, String> {
            let raw = need(key, baked)?;
            raw.trim()
                .parse::<u32>()
                .map_err(|e| format!("{key}={raw:?}: {e}"))
        };
        Ok(Self {
            qemu: need("STEAM_VM_QEMU", BAKED_QEMU)?,
            toplevel: need("STEAM_VM_TOPLEVEL", BAKED_TOPLEVEL)?,
            initrd: need("STEAM_VM_INITRD", BAKED_INITRD)?,
            reginfo: need("STEAM_VM_REGINFO", BAKED_REGINFO)?,
            name: need("STEAM_VM_NAME", BAKED_NAME)?,
            memory_mb: number("STEAM_VM_MEMORY_MB", BAKED_MEMORY_MB)?,
            cores: number("STEAM_VM_CORES", BAKED_CORES)?,
            gpu: Gpu::parse(&need("STEAM_VM_GPU", BAKED_GPU)?)?,
            home_gb: number("STEAM_VM_HOME_GB", BAKED_HOME_GB)?,
            mkfs_ext4: need("STEAM_VM_MKFS_EXT4", BAKED_MKFS_EXT4)?,
            secretspec: need("STEAM_VM_SECRETSPEC", BAKED_SECRETSPEC)?,
            spec: need("STEAM_VM_SPEC", BAKED_SPEC)?,
            governance: need("STEAM_VM_GOVERNANCE", BAKED_GOVERNANCE)?,
            secret_profile: need("STEAM_VM_SECRET_PROFILE", BAKED_SECRET_PROFILE)?,
            account: need("STEAM_VM_ACCOUNT", BAKED_ACCOUNT)?,
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Interactive,
    BootTest,
}

/// Whether the host can run KVM; without it QEMU falls back to TCG.
pub fn kvm_available(dev_kvm: &Path) -> bool {
    std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .open(dev_kvm)
        .is_ok()
}

/// The shared directories the profile's fstab expects (`nix-store` is the
/// host store itself, read-only from the guest's point of view because the
/// guest bind-mounts it; `xchg` and `shared` are temporary).
pub fn prepare_workdir(base: &Path) -> Result<(PathBuf, PathBuf, PathBuf, PathBuf), String> {
    let dir = base.join(format!("{}-{}", work_dir_name(), std::process::id()));
    let xchg = dir.join(xchg_dir_name());
    let shared = dir.join(shared_dir_name());
    let serial = dir.join("serial.log");
    std::fs::create_dir_all(&xchg)
        .and_then(|_| std::fs::create_dir_all(&shared))
        .map_err(|e| format!("{}: {e}", dir.display()))?;
    Ok((dir, xchg, shared, serial))
}

/// The persistent ext4 home image an interactive launch attaches as
/// `virtio-steam-home` and mounts at the declared `/home`: a sparse real
/// filesystem (modules/steam/paths.nix, `steam-home-image`), so Steam's
/// update, `steamwebhelper` and downloads have fast POSIX semantics and
/// survive the VM's tmpfs root. The path is baked in by Nix; nothing reads
/// an environment variable for it. The boot test uses a temporary image.
pub fn persistent_home_image() -> Result<PathBuf, String> {
    let image = PathBuf::from(home_image());
    if let Some(dir) = image.parent() {
        std::fs::DirBuilder::new()
            .recursive(true)
            .mode(0o700)
            .create(dir)
            .map_err(|e| format!("{}: {e}", dir.display()))?;
    }
    Ok(image)
}

/// Creates the sparse ext4 image if it does not exist yet.
pub fn ensure_home_image(path: &Path, gigabytes: u32, mkfs_ext4: &str) -> Result<(), String> {
    if path.exists() {
        return Ok(());
    }
    if let Some(parent) = path.parent() {
        std::fs::DirBuilder::new()
            .recursive(true)
            .mode(0o700)
            .create(parent)
            .map_err(|e| format!("{}: {e}", parent.display()))?;
    }
    let bytes = u64::from(gigabytes) * 1024 * 1024 * 1024;
    let file = std::fs::OpenOptions::new()
        .create_new(true)
        .write(true)
        .mode(0o600)
        .open(path)
        .map_err(|e| format!("{}: {e}", path.display()))?;
    file.set_len(bytes)
        .map_err(|e| format!("{}: {e}", path.display()))?;
    drop(file);
    let status = Command::new(mkfs_ext4)
        .args(["-F", "-q", "-L", "steam-home"])
        .arg(path)
        .status()
        .map_err(|e| format!("{mkfs_ext4}: {e}"))?;
    if !status.success() {
        let _ = std::fs::remove_file(path);
        return Err(format!("{mkfs_ext4} failed with {status}"));
    }
    Ok(())
}

/// The QEMU arguments for the real ext4 home disk (guest sees it at
/// `/dev/disk/by-id/virtio-steam-home`).
pub fn home_drive_args(image: &Path) -> Vec<String> {
    vec![
        "-drive".into(),
        format!(
            "file={},if=none,id=steam-home,format=raw,cache=writeback",
            image.display()
        ),
        "-device".into(),
        "virtio-blk-pci,drive=steam-home,serial=steam-home".into(),
    ]
}

/// Writes a 0600 file (a credential handed to QEMU's fw_cfg; never in argv).
pub fn write_secret_file(path: &Path, value: &[u8]) -> Result<(), String> {
    let mut f = std::fs::OpenOptions::new()
        .create(true)
        .truncate(true)
        .write(true)
        .mode(0o600)
        .open(path)
        .map_err(|e| format!("{}: {e}", path.display()))?;
    f.write_all(value)
        .map_err(|e| format!("{}: {e}", path.display()))?;
    f.sync_all()
        .map_err(|e| format!("{}: {e}", path.display()))
}

/// The QEMU arguments that pass the two fields as systemd system credentials
/// through fw_cfg (`opt/io.systemd.credentials/<name>`); only the temporary
/// file paths appear on QEMU's command line.
pub fn credential_args(account: &Path, password: &Path) -> Vec<String> {
    vec![
        "-fw_cfg".into(),
        format!(
            "name=opt/io.systemd.credentials/steam-account,file={}",
            account.display()
        ),
        "-fw_cfg".into(),
        format!(
            "name=opt/io.systemd.credentials/steam-password,file={}",
            password.display()
        ),
    ]
}

/// The two values secretspec puts in the environment when the launcher is
/// re-executed under `secretspec run --profile steam`.
pub fn credentials_from_env() -> Option<(String, String)> {
    let account = std::env::var("STEAM_ACCOUNT").ok()?;
    let password = std::env::var("STEAM_PASSWORD").ok()?;
    if account.is_empty() || password.is_empty() {
        None
    } else {
        Some((account, password))
    }
}

/// Asks governance for `steam:sign-in` on the declared account, then re-runs
/// this binary under `secretspec run --profile steam`, which puts the two
/// mapped login fields into the environment for the child. Values are never
/// printed or passed as arguments to QEMU.
pub fn login_reexec(c: &Config) -> Result<i32, String> {
    let gov = Command::new(&c.governance)
        .args(["steam:sign-in", &c.account])
        .status()
        .map_err(|e| format!("{}: {e}", c.governance))?;
    if !gov.success() {
        return Err(format!(
            "governance-authorize refused steam:sign-in on {}",
            c.account
        ));
    }
    let exe = std::env::current_exe().map_err(|e| format!("current_exe: {e}"))?;
    let args: Vec<OsString> = std::env::args_os().skip(1).collect();
    let provider = std::env::var("PROTON_PASS_KEY_PROVIDER").unwrap_or_else(|_| "fs".into());
    let status = Command::new(&c.secretspec)
        .args([
            "run",
            "--file",
            &c.spec,
            "--profile",
            &c.secret_profile,
            "--reason",
            "steam-vm: sign in as steam-mirazo with the Proton Pass login",
            "--",
        ])
        .arg(&exe)
        .args(&args)
        .env("STEAM_VM_SECRETS_ACTIVE", "1")
        .env("PROTON_PASS_KEY_PROVIDER", provider)
        .status()
        .map_err(|e| format!("{}: {e}", c.secretspec))?;
    Ok(status.code().unwrap_or(1))
}

/// The exact QEMU argv, minus the executable itself. `interactive` gives a
/// window and keeps `/dev/console` on tty0; the boot test has no display and
/// puts `systemd.show_status` on the serial log so the marker can be read.
pub fn qemu_args(
    c: &Config,
    mode: Mode,
    fallback_gpu: Gpu,
    kvm: bool,
    xchg: &Path,
    shared: &Path,
    serial: &Path,
) -> Result<Vec<String>, String> {
    let kernel_params_path = Path::new(&c.toplevel).join("kernel-params");
    let mut kernel_params = std::fs::read_to_string(&kernel_params_path)
        .map_err(|e| format!("{}: {e}", kernel_params_path.display()))?;
    kernel_params = kernel_params.trim().to_string();
    let gpu = if mode == Mode::BootTest { Gpu::Virtio } else { fallback_gpu };

    let consoles = match mode {
        Mode::Interactive => "console=ttyS0,115200n8 console=tty0",
        Mode::BootTest => "console=tty0 console=ttyS0,115200n8 systemd.show_status=yes",
    };
    let append = format!(
        "{kernel_params} init={}/init regInfo={}/registration {consoles}",
        c.toplevel, c.reginfo
    );

    let accel = if kvm { "kvm" } else { "tcg" };
    let cpu = if kvm { "host" } else { "max" };

    let mut a = vec![
        "-name".into(),
        c.name.clone(),
        "-machine".into(),
        format!("q35,accel={accel}"),
        "-cpu".into(),
        cpu.into(),
        "-m".into(),
        c.memory_mb.to_string(),
        "-smp".into(),
        c.cores.to_string(),
        "-device".into(),
        "virtio-rng-pci".into(),
        "-device".into(),
        "virtio-net-pci,netdev=net0".into(),
        "-netdev".into(),
        "user,id=net0".into(),
        "-device".into(),
        "virtio-keyboard".into(),
        "-usb".into(),
        "-device".into(),
        "usb-tablet,bus=usb-bus.0".into(),
        "-virtfs".into(),
        "local,path=/nix/store,security_model=none,mount_tag=nix-store".into(),
        "-virtfs".into(),
        format!(
            "local,path={},security_model=none,mount_tag=xchg",
            xchg.display()
        ),
        "-virtfs".into(),
        format!(
            "local,path={},security_model=none,mount_tag=shared",
            shared.display()
        ),
        "-kernel".into(),
        format!("{}/kernel", c.toplevel),
        "-initrd".into(),
        c.initrd.clone(),
        "-append".into(),
        append,
        "-serial".into(),
        format!("file:{}", serial.display()),
        "-monitor".into(),
        "none".into(),
    ];

    match (mode, gpu) {
        (Mode::Interactive, Gpu::Gl) => {
            a.extend(["-vga", "none", "-device", "virtio-vga-gl", "-display", "gtk,gl=on"].map(String::from));
        }
        (Mode::Interactive, Gpu::Virtio) => {
            a.extend(["-vga", "none", "-device", "virtio-vga", "-display", "gtk"].map(String::from));
        }
        (Mode::BootTest, _) => {
            a.extend(["-vga", "none", "-device", "virtio-vga", "-display", "none", "-no-reboot"].map(String::from));
        }
    }
    Ok(a)
}

/// systemd colours its console output with ANSI escapes and OSC sequences,
/// which split words on the serial log. Strip them so the boot marker is one
/// plain string.
pub fn plain(log: &str) -> String {
    let mut out = String::new();
    let mut chars = log.chars();
    while let Some(c) = chars.next() {
        if c != '\x1b' {
            out.push(c);
            continue;
        }
        match chars.next() {
            Some('[') => {
                for n in chars.by_ref() {
                    if n.is_ascii_alphabetic() || n == '\\' {
                        break;
                    }
                }
            }
            Some(']') => {
                while let Some(n) = chars.next() {
                    if n == '\x07' {
                        break;
                    }
                    if n == '\x1b' {
                        if chars.as_str().starts_with('\\') {
                            let _ = chars.next();
                        }
                        break;
                    }
                }
            }
            _ => {}
        }
    }
    out
}

/// The serial marker systemd prints when the declared graphical target is
/// reached; the same marker modules/yoga-c940/_scripts/boot-iso.sh watches,
/// plus the display manager's own unit starting.
pub fn boot_reached(log: &str) -> bool {
    let p = plain(log);
    p.contains("Reached target Graphical Interface")
        || p.contains("Reached target graphical.target")
        || p.contains("Started Display Manager")
        || p.contains("Started Light Display Manager")
}

/// QEMU must not inherit the secretspec variables; the guest gets the two
/// values only from fw_cfg credentials.
pub fn scrub_secret_env(cmd: &mut Command) -> &mut Command {
    cmd.env_remove("STEAM_ACCOUNT")
        .env_remove("STEAM_PASSWORD")
        .env_remove("STEAM_VM_SECRETS_ACTIVE")
}

/// Reads as much of the serial log as exists, never failing on a partial line.
pub fn read_log(path: &Path) -> String {
    let mut out = String::new();
    if let Ok(mut f) = std::fs::File::open(path) {
        let _ = f.read_to_string(&mut out);
    }
    out
}

fn run_interactive(
    c: &Config,
    kvm: bool,
    work: &Path,
    xchg: &Path,
    shared: &Path,
    home_image: &Path,
    serial: &Path,
    cred_files: Option<&(PathBuf, PathBuf)>,
) -> i32 {
    let attempts: &[Gpu] = match c.gpu {
        Gpu::Gl => &[Gpu::Gl, Gpu::Virtio],
        Gpu::Virtio => &[Gpu::Virtio],
    };
    eprintln!(
        "steam-profile: booting {} ({} MB, {} cores, {}, {}{})",
        c.name,
        c.memory_mb,
        c.cores,
        if kvm { "KVM" } else { "TCG (no /dev/kvm)" },
        match c.gpu {
            Gpu::Gl => "virtio-gl",
            Gpu::Virtio => "virtio",
        },
        if cred_files.is_some() { ", Steam login supplied" } else { "" }
    );
    for (i, &gpu) in attempts.iter().enumerate() {
        let mut args = match qemu_args(c, Mode::Interactive, gpu, kvm, xchg, shared, serial) {
            Ok(a) => a,
            Err(e) => {
                eprintln!("steam-profile: {e}");
                return 1;
            }
        };
        args.extend(home_drive_args(home_image));
        if let Some((account, password)) = cred_files {
            args.extend(credential_args(account, password));
        }
        let started = Instant::now();
        let mut cmd = Command::new(&c.qemu);
        cmd.args(&args)
            .stdin(Stdio::null())
            .stdout(Stdio::inherit())
            .stderr(Stdio::inherit());
        scrub_secret_env(&mut cmd);
        let status: Result<ExitStatus, std::io::Error> = cmd.status();
        match status {
            Ok(s) if s.success() => return 0,
            Ok(s) => {
                let fast_failure = started.elapsed() < Duration::from_secs(8);
                if i + 1 < attempts.len() && fast_failure {
                    eprintln!(
                        "steam-profile: QEMU exited with {s} before booting; retrying without OpenGL"
                    );
                    continue;
                }
                eprintln!("steam-profile: QEMU exited with {s}");
                return s.code().unwrap_or(1);
            }
            Err(e) => {
                eprintln!("steam-profile: {}: {e}", c.qemu);
                if i + 1 < attempts.len() {
                    continue;
                }
                return 1;
            }
        }
    }
    let _ = work;
    1
}

fn run_boot_test(
    c: &Config,
    kvm: bool,
    timeout: Duration,
    work: &Path,
    xchg: &Path,
    shared: &Path,
    home_image: &Path,
    serial: &Path,
) -> i32 {
    if serial.exists() {
        let _ = std::fs::remove_file(serial);
    }
    let mut args = match qemu_args(c, Mode::BootTest, Gpu::Virtio, kvm, xchg, shared, serial) {
        Ok(a) => a,
        Err(e) => {
            eprintln!("steam-profile: {e}");
            return 1;
        }
    };
    args.extend(home_drive_args(home_image));
    let started = Instant::now();
    let mut child = match Command::new(&c.qemu)
        .args(&args)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::inherit())
        .spawn()
    {
        Ok(child) => child,
        Err(e) => {
            eprintln!("steam-profile: {}: {e}", c.qemu);
            return 1;
        }
    };
    let deadline = started + timeout;
    loop {
        if let Ok(Some(status)) = child.try_wait() {
            eprintln!("steam-profile: QEMU exited before the boot marker: {status}");
            let log = read_log(serial);
            let tail: String = log.chars().rev().take(1500).collect::<String>().chars().rev().collect();
            eprintln!("{tail}");
            let _ = std::fs::remove_dir_all(work);
            return 1;
        }
        let log = read_log(serial);
        if boot_reached(&log) {
            let ms = started.elapsed().as_millis();
            let _ = child.kill();
            let _ = child.wait();
            let _ = std::fs::remove_dir_all(work);
            println!("{ms}");
            return 0;
        }
        if Instant::now() >= deadline {
            eprintln!("steam-profile: timed out after {}s waiting for graphical.target", timeout.as_secs());
            let tail: String = log.chars().rev().take(1500).collect::<String>().chars().rev().collect();
            eprintln!("{tail}");
            let _ = child.kill();
            let _ = child.wait();
            let _ = std::fs::remove_dir_all(work);
            return 1;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
}

/// Runs the VM. `BootTest` prints only the milliseconds to stdout (diagnostics
/// go to stderr) so `nix run .#steam-vm-boot` can be a perf target.
pub fn run(mode: Mode, timeout: Duration, use_login: bool) -> i32 {
    let c = match Config::from_env() {
        Ok(c) => c,
        Err(e) => {
            eprintln!("steam-profile: {e}");
            return 1;
        }
    };
    let mut credentials: Option<(String, String)> = None;
    if mode == Mode::Interactive && use_login {
        if let Some(pair) = credentials_from_env() {
            credentials = Some(pair);
        } else if std::env::var("STEAM_VM_SECRETS_ACTIVE").ok().as_deref() == Some("1") {
            eprintln!("steam-profile: secretspec did not provide STEAM_ACCOUNT and STEAM_PASSWORD");
            return 1;
        } else {
            match login_reexec(&c) {
                Ok(code) => return code,
                Err(e) => {
                    eprintln!("steam-profile: {e}");
                    return 1;
                }
            }
        }
    }
    let kvm = kvm_available(Path::new(&kvm_path()));
    let work_base = Path::new(&work_root())
        .parent()
        .map(Path::to_path_buf)
        .unwrap_or_else(std::env::temp_dir);
    let (work, xchg, shared, serial) = match prepare_workdir(&work_base) {
        Ok(v) => v,
        Err(e) => {
            eprintln!("steam-profile: {e}");
            return 1;
        }
    };
    let home_image = if mode == Mode::Interactive {
        match persistent_home_image() {
            Ok(p) => p,
            Err(e) => {
                eprintln!("steam-profile: {e}");
                let _ = std::fs::remove_dir_all(&work);
                return 1;
            }
        }
    } else {
        work.join("home.img")
    };
    // The boot benchmark only needs the mount to exist and come up, so its
    // temporary image is small; an interactive launch uses the declared size.
    let image_gb = if mode == Mode::BootTest { c.home_gb.min(4) } else { c.home_gb };
    if let Err(e) = ensure_home_image(&home_image, image_gb, &c.mkfs_ext4) {
        eprintln!("steam-profile: {e}");
        let _ = std::fs::remove_dir_all(&work);
        return 1;
    }
    let cred_files = match (mode, &credentials) {
        (Mode::Interactive, Some((account, password))) => {
            let account_path = work.join("steam-account");
            let password_path = work.join("steam-password");
            if let Err(e) = write_secret_file(&account_path, account.as_bytes())
                .and_then(|_| write_secret_file(&password_path, password.as_bytes()))
            {
                eprintln!("steam-profile: {e}");
                let _ = std::fs::remove_dir_all(&work);
                return 1;
            }
            Some((account_path, password_path))
        }
        _ => None,
    };
    let code = match mode {
        Mode::Interactive => run_interactive(
            &c,
            kvm,
            &work,
            &xchg,
            &shared,
            &home_image,
            &serial,
            cred_files.as_ref(),
        ),
        Mode::BootTest => {
            run_boot_test(&c, kvm, timeout, &work, &xchg, &shared, &home_image, &serial)
        }
    };
    let _ = std::fs::remove_dir_all(&work);
    code
}

pub fn default_timeout() -> Duration {
    Duration::from_secs(180)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gpu_modes_are_closed() {
        assert_eq!(Gpu::parse("virtio-gl").unwrap(), Gpu::Gl);
        assert_eq!(Gpu::parse("virtio").unwrap(), Gpu::Virtio);
        assert!(Gpu::parse("none").is_err());
        assert!(Gpu::parse("glsl").is_err());
    }

    #[test]
    fn boot_marker_reads_only_the_target() {
        assert!(boot_reached("... Reached target Graphical Interface.\n"));
        assert!(boot_reached("Started Light Display Manager.\n"));
        assert!(!boot_reached("Reached target Multi-User System.\n"));
        assert!(!boot_reached(""));
    }

    #[test]
    fn boot_marker_ignores_systemd_ansi_colours() {
        let log = "[\x1b[0;32m  OK  \x1b[0m] Reached target \x1b[0;1;39mGraphical Interface\x1b[0m.\n";
        assert!(boot_reached(log));
        assert!(plain(log).contains("Reached target Graphical Interface"));
    }

    #[test]
    fn workdir_has_the_three_shares() {
        let base = std::env::temp_dir().join(format!("steam-profile-test-{}", std::process::id()));
        let (work, xchg, shared, serial) = prepare_workdir(&base).unwrap();
        assert!(xchg.is_dir());
        assert!(shared.is_dir());
        assert_eq!(serial.file_name().unwrap(), "serial.log");
        let _ = std::fs::remove_dir_all(&work);
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn qemu_args_boot_directly_with_kvm_and_a_headless_test() {
        let toplevel = std::env::temp_dir().join(format!("steam-profile-toplevel-{}", std::process::id()));
        std::fs::create_dir_all(&toplevel).unwrap();
        std::fs::write(toplevel.join("kernel-params"), "split_lock_detect=off\n").unwrap();
        let c = Config {
            qemu: "qemu-system-x86_64".into(),
            toplevel: toplevel.to_string_lossy().into_owned(),
            initrd: "/initrd".into(),
            reginfo: "/reginfo".into(),
            name: "steam-vm".into(),
            memory_mb: 8192,
            cores: 4,
            gpu: Gpu::Gl,
            home_gb: 32,
            mkfs_ext4: "mkfs.ext4".into(),
            secretspec: "secretspec".into(),
            spec: "/spec.toml".into(),
            governance: "governance-authorize".into(),
            secret_profile: "steam".into(),
            account: "steam-mirazo".into(),
        };
        let args = qemu_args(
            &c,
            Mode::BootTest,
            Gpu::Gl,
            true,
            Path::new("/xchg"),
            Path::new("/shared"),
            Path::new("/serial.log"),
        )
        .unwrap();
        assert!(args.windows(2).any(|w| w == ["-machine", "q35,accel=kvm"]));
        assert!(args.windows(2).any(|w| w == ["-cpu", "host"]));
        assert!(args.windows(2).any(|w| w == ["-m", "8192"]));
        assert!(args.windows(2).any(|w| w == ["-smp", "4"]));
        assert!(args.iter().any(|a| a == "local,path=/nix/store,security_model=none,mount_tag=nix-store"));
        assert!(args.windows(2).any(|w| w == ["-display", "none"]));
        assert!(args.windows(2).any(|w| w == ["-device", "virtio-vga"]));
        let append = args.iter().position(|a| a == "-append").map(|i| &args[i + 1]).unwrap();
        assert!(append.contains(&format!("init={}/init", c.toplevel)));
        assert!(append.contains("regInfo=/reginfo/registration"));
        assert!(append.contains("systemd.show_status=yes"));
        let _ = std::fs::remove_file(toplevel.join("kernel-params"));
        let _ = std::fs::remove_dir_all(&toplevel);
    }

    #[test]
    fn interactive_gl_uses_a_window_and_fallback_does_not() {
        let toplevel = std::env::temp_dir().join(format!("steam-profile-toplevel2-{}", std::process::id()));
        std::fs::create_dir_all(&toplevel).unwrap();
        std::fs::write(toplevel.join("kernel-params"), "").unwrap();
        let c = Config {
            qemu: "qemu-system-x86_64".into(),
            toplevel: toplevel.to_string_lossy().into_owned(),
            initrd: "/initrd".into(),
            reginfo: "/reginfo".into(),
            name: "steam-vm".into(),
            memory_mb: 8192,
            cores: 4,
            gpu: Gpu::Gl,
            home_gb: 32,
            mkfs_ext4: "mkfs.ext4".into(),
            secretspec: "secretspec".into(),
            spec: "/spec.toml".into(),
            governance: "governance-authorize".into(),
            secret_profile: "steam".into(),
            account: "steam-mirazo".into(),
        };
        let gl = qemu_args(&c, Mode::Interactive, Gpu::Gl, true, Path::new("/x"), Path::new("/s"), Path::new("/l")).unwrap();
        assert!(gl.windows(2).any(|w| w == ["-device", "virtio-vga-gl"]));
        assert!(gl.windows(2).any(|w| w == ["-display", "gtk,gl=on"]));
        let fallback = qemu_args(&c, Mode::Interactive, Gpu::Virtio, false, Path::new("/x"), Path::new("/s"), Path::new("/l")).unwrap();
        assert!(fallback.windows(2).any(|w| w == ["-machine", "q35,accel=tcg"]));
        assert!(fallback.windows(2).any(|w| w == ["-cpu", "max"]));
        assert!(fallback.windows(2).any(|w| w == ["-display", "gtk"]));
        assert!(!fallback.iter().any(|a| a == "virtio-vga-gl"));
        let _ = std::fs::remove_file(toplevel.join("kernel-params"));
        let _ = std::fs::remove_dir_all(&toplevel);
    }
}
