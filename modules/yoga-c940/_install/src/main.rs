//! yoga-install: puts the workstation on a drive (./lib.rs).
//!
//! It runs by itself on the installer stick's first console and starts
//! with a choice. It erases nothing by itself.
//!
//!   1  Install on an external drive   beside whatever the laptop holds;
//!                                     the laptop's own drive is not
//!                                     opened, mounted or written
//!   2  Install inside the laptop      on the laptop's own drive, erasing it
//!   3  Look                           read only: drives, network, errors
//!   4  The hardware list              read only: what this laptop is made of
//!   5  A workspace                    tmux: a root terminal, a watch of
//!                                     the kernel and the drives, and
//!                                     these choices, each in a window
//!   6  The workspace with an agent    Proton Pass sign-in by a code the
//!                                     phone reads, then the harness with
//!                                     its key from Pass as the first
//!                                     window
//!
//! A drive is known by how it is attached (on USB, a card, inside the
//! laptop), as the kernel says, never by what it is called.
//!
//! Either install does, in order, saying each step: the drive, the
//! network (opening the Wi-Fi chooser if there is none), the word ERASE
//! typed whole for that drive, the layout (the drive's passphrase is asked
//! here, twice, by the disk tool itself, and is never seen by this
//! program), the pinned system from our cache, and a restart. Anything
//! that fails stops there with the reason; nothing is erased before the
//! word is typed.
use std::io::{BufRead, BufReader, Write};
use std::net::ToSocketAddrs;
use std::path::Path;
use std::process::{Command, ExitCode, Stdio};
use std::time::Duration;
use yoga_install::{chosen, confirmed, drives, externals, faulty, install, internals, link, raid_mode, stick, takes_writes, workspace, Drive, Install, Plan, ERASE, SESSION};

fn say(text: &str) {
    println!("\n== {text}");
}

fn line() -> String {
    let mut typed = String::new();
    let _ = std::io::stdout().flush();
    let _ = std::io::stdin().lock().read_line(&mut typed);
    typed
}

fn online(host: &str) -> bool {
    (host, 443).to_socket_addrs().ok().and_then(|mut a| a.next()).is_some_and(|a| std::net::TcpStream::connect_timeout(&a, Duration::from_secs(5)).is_ok())
}

fn ran(program: &str, args: &[String]) -> Result<(), String> {
    let status = Command::new(program).args(args).status().map_err(|e| format!("{program}: {e}"))?;
    if status.success() {
        Ok(())
    } else {
        Err(format!("{program} ended with {status}"))
    }
}

fn network(plan: &Plan) {
    say("the network");
    while !online(&plan.host) {
        println!("{} cannot be reached: the system is fetched from there, so a network is needed.", plan.host);
        println!("Either choose a Wi-Fi network in the screen that opens, then leave it with Quit;");
        println!("or plug a phone in by USB and turn on its USB tethering, then just Quit that screen.");
        println!("Press Enter to open it.");
        line();
        let _ = Command::new("nmtui").arg("connect").status();
        std::thread::sleep(Duration::from_secs(4));
    }
    println!("{} answers.", plan.host);
}

/// One of a list of drives, picked by its number.
fn pick(offered: &[Drive]) -> Result<&Drive, String> {
    for (i, d) in offered.iter().enumerate() {
        println!("  {}  {}  {}, {} GB, {}", i + 1, d.device, d.model, d.gigabytes, d.attached);
    }
    print!("Which one? Its number, then Enter: ");
    chosen(&line(), offered.len()).map(|at| &offered[at]).ok_or_else(|| "stopped: that is not a number on the list".to_owned())
}

/// The word, the layout, the system, the restart: the same for any drive.
/// `kept` says, in the same breath as what is erased, what is not touched.
fn onto(plan: &Plan, target: &Drive, how: &Install, kept: &str, after: &str, clear_marker: bool) -> Result<(), String> {
    network(plan);
    say("your word");
    println!("Everything on {} ({}, {} GB, {}) will be erased. This cannot be undone.", target.device, target.model, target.gigabytes, target.attached);
    println!("{kept}");
    print!("Type {ERASE} and press Enter to go on; anything else stops here: ");
    if !confirmed(&line()) {
        return Err("stopped: nothing was erased".into());
    }
    if clear_marker {
        // A drive that was half of an Intel RST pair still carries the
        // record of it, and the kernel holds such a drive. It is let go
        // and the record wiped, so the layout meets a free, plain drive.
        say("the old RAID record on the drive is cleared");
        let _ = Command::new("mdadm").args(["--stop", "--scan"]).status();
        ran("wipefs", &["--all".to_owned(), "--force".to_owned(), target.device.clone()])?;
    }
    say("the drive is cleared at both ends and asked to confirm it kept the writes");
    if let Err(why) = takes_writes(Path::new(&target.device)) {
        health();
        return Err(format!("{} refused to be written ({why}). Nothing was installed. A drive that reads but will not write has failed and needs replacing; the kernel's and the drive's own account is above", target.device));
    }
    // The layout writes to one fixed path, pointed here at the drive chosen.
    let _ = std::fs::remove_file(&how.target);
    std::os::unix::fs::symlink(&target.device, &how.target).map_err(|e| format!("{}: {e}", how.target))?;
    say("the drive is laid out");
    println!("You are now asked for the drive's passphrase, twice. You will type it at every power-on, so choose one you will keep.");
    if let Err(why) = ran(&how.layout, &[]) {
        health();
        return Err(format!("the layout of {} failed ({why}); the kernel's and the drive's own account is above", target.device));
    }
    say("the system is installed from our cache");
    let command = install(plan, &how.system);
    ran(&command[0], &command[1..])?;
    say("done");
    println!("{after}");
    line();
    ran("systemctl", &["reboot".to_owned()])
}

fn here() -> (Vec<Drive>, Option<String>) {
    let mounts = std::fs::read_to_string("/proc/mounts").unwrap_or_default();
    (drives(Path::new("/sys")), stick(&mounts))
}

fn outside(plan: &Plan) -> Result<(), String> {
    say("the external drive");
    let (all, stick) = here();
    let offered = externals(&all, stick.as_deref());
    if offered.is_empty() {
        return Err("no drive of 32 GB or more is plugged in besides this stick. Plug one in and choose again".into());
    }
    println!("Drives on USB or a card, besides this stick. Nothing inside the laptop is on this list.");
    let target = pick(&offered)?;
    onto(plan, target, &plan.portable, "Nothing inside the laptop is opened, mounted or written.", "The workstation is on the external drive. Press Enter, take this stick out when the screen goes dark, then hold F12 at the Lenovo logo and choose the external drive.", false)
}

/// What a command prints, or nothing if it cannot be run.
fn output(program: &str, args: &[&str]) -> String {
    Command::new(program).args(args).output().map(|o| String::from_utf8_lossy(&o.stdout).into_owned()).unwrap_or_default()
}

fn inside(plan: &Plan) -> Result<(), String> {
    say("a drive inside the laptop");
    let (all, _) = here();
    let errors = faulty(&output("dmesg", &["--nopager"]));
    let found = internals(&all, &errors);
    for (d, fit) in found.iter().filter(|(_, fit)| fit.is_err()) {
        println!("  -  {}  {}, {} GB: {}", d.device, d.model, d.gigabytes, fit.as_ref().unwrap_err());
    }
    let offered: Vec<Drive> = found.into_iter().filter(|(_, fit)| fit.is_ok()).map(|(d, _)| d).collect();
    if offered.is_empty() {
        return Err("this machine shows no drive inside it that the system can be put on".into());
    }
    println!("Drives inside the laptop that can take the system. Whatever is on the one you pick is lost: Windows, and every file on it.");
    let target = pick(&offered)?;
    if raid_mode(&output("lspci", &[])) {
        say("the firmware's storage mode");
        println!("This laptop's storage controller is in Intel RST (RAID) mode, which paired this drive with a cache part.");
        println!("If the laptop does not start from the drive after this install, open the firmware setup (F2 at the");
        println!("Lenovo logo), set the storage controller mode to AHCI, and save. It is safe to do that first.");
        print!("Type GO and press Enter to install now; anything else stops here so you can change it first: ");
        if line().trim() != "GO" {
            return Err("stopped: nothing was erased".into());
        }
    }
    onto(plan, target, &plan.inside, "Any other drive is left as it is.", "The workstation is installed. Press Enter, take the stick out when the screen goes dark, and it starts from its own drive.", true)
}

/// A command's output, shown; a missing command is said, not fatal.
fn show(title: &str, program: &str, args: &[&str]) {
    println!("\n-- {title}");
    if Command::new(program).args(args).status().is_err() {
        println!("({program} is not on this stick)");
    }
}

/// What the kernel last complained of, and each NVMe drive's own account
/// of its health (critical_warning other than 0, or media errors, mean
/// the drive is failing).
fn health() {
    show("the kernel's last errors", "dmesg", &["--level=err,crit,alert,emerg", "--ctime", "--nopager"]);
    let (all, _) = here();
    for d in all.iter().filter(|d| d.device.starts_with("/dev/nvme")) {
        show(&format!("{} ({}, {} GB), its own health record", d.device, d.model, d.gigabytes), "nvme", &["smart-log", &d.device]);
    }
}

/// Opens the tmux workspace on this console, making it if it is not
/// there. Leaving it (Ctrl-a d) returns to the choices; it keeps running.
fn open(agent: Option<&[String]>) -> Result<(), String> {
    let tmux = |args: &[String]| Command::new("tmux").args(args).status().is_ok_and(|s| s.success());
    let exists = Command::new("tmux").args(["has-session", "-t", SESSION]).stderr(Stdio::null()).status().is_ok_and(|s| s.success());
    if exists && agent.is_some() {
        // A workspace made without the agent gains it as a window.
        let mut add = vec!["new-window".to_owned(), "-t".to_owned(), SESSION.to_owned(), "-n".to_owned(), "agent".to_owned()];
        add.extend(agent.unwrap_or_default().iter().cloned());
        let _ = tmux(&add);
    } else if !exists {
        for command in workspace(agent) {
            if !tmux(&command) {
                return Err(format!("tmux {} failed", command.join(" ")));
            }
        }
    }
    ran("tmux", &["attach-session".to_owned(), "-t".to_owned(), SESSION.to_owned()])
}

/// The workspace without the agent: a terminal, the watch, the choices.
fn terminal() -> Result<(), String> {
    say("the workspace (Ctrl-a d comes back to the choices; Shift-Left and Shift-Right change window)");
    open(None)
}

/// Signs this stick in to Proton Pass if it is not, drawing the sign-in
/// link as a code the phone reads, so nothing is typed.
fn signed_in() -> Result<(), String> {
    let quiet = |c: &mut Command| c.stdout(Stdio::null()).stderr(Stdio::null()).status().is_ok_and(|s| s.success());
    if quiet(Command::new("pass-cli").arg("info")) {
        return Ok(());
    }
    say("Proton Pass: point the phone's camera at the code and approve");
    let mut login = Command::new("pass-cli").arg("login").stdout(Stdio::piped()).spawn().map_err(|e| format!("pass-cli: {e}"))?;
    if let Some(out) = login.stdout.take() {
        for printed in BufReader::new(out).lines().map_while(Result::ok) {
            println!("{printed}");
            if let Some(address) = link(&printed) {
                let _ = Command::new("qrencode").args(["--type", "UTF8", "--margin", "2", address]).status();
            }
        }
    }
    match login.wait() {
        Ok(status) if status.success() => Ok(()),
        Ok(status) => Err(format!("the Proton Pass sign-in ended with {status}")),
        Err(e) => Err(format!("pass-cli: {e}")),
    }
}

/// The agent, here on the laptop, with this machine in its hands, in
/// the first window of the workspace.
fn agent(plan: &Plan) -> Result<(), String> {
    network(plan);
    signed_in()?;
    say("the workspace, with the agent (Ctrl-a d comes back to the choices)");
    open(Some(&plan.agent))
}

fn look() -> Result<(), String> {
    say("what this machine has (nothing is changed)");
    let (all, stick) = here();
    for d in &all {
        let this = if stick.as_deref().map(|s| format!("/dev/{s}")) == Some(d.device.clone()) { "  <- this stick" } else { "" };
        println!("  {}  {}, {} GB, {}{this}", d.device, d.model, d.gigabytes, d.attached);
    }
    show("partitions (BitLocker under FSTYPE means locked: it needs its 48-digit recovery key)", "lsblk", &["-o", "NAME,TRAN,SIZE,TYPE,FSTYPE,LABEL"]);
    show("network devices", "nmcli", &["device", "status"]);
    show("radios (blocked: yes means switched off)", "rfkill", &["list"]);
    health();
    Ok(())
}

fn hardware() -> Result<(), String> {
    say("this laptop's own list of hardware (for a photo; nothing is changed)");
    show("on the PCI bus", "lspci", &["-nn"]);
    println!("\nPress Enter for the USB list.");
    line();
    show("on USB", "lsusb", &[]);
    Ok(())
}

fn run() -> Result<(), String> {
    let plan: Plan = serde_json::from_str(include_str!(env!("YOGA_INSTALL"))).map_err(|e| format!("the plan does not read: {e}"))?;
    loop {
        println!("\n  1  Install on an external drive (nothing inside the laptop is touched)");
        println!("  2  Install inside the laptop (erases the internal drive you pick)");
        println!("  3  Look: drives, network, errors (changes nothing)");
        println!("  4  This laptop's hardware list (changes nothing)");
        println!("  5  A workspace: terminal, watch and these choices, in tmux");
        println!("  6  The workspace with an agent (Proton Pass sign-in, then the harness)");
        print!("Which? 1 to 6, then Enter: ");
        let outcome = match chosen(&line(), 6) {
            Some(0) => outside(&plan),
            Some(1) => inside(&plan),
            Some(2) => look(),
            Some(3) => hardware(),
            Some(4) => terminal(),
            Some(5) => agent(&plan),
            _ => {
                println!("That is not a number from 1 to 6.");
                continue;
            }
        };
        if let Err(why) = outcome {
            println!("\nyoga-install: {why}.");
        }
    }
}

fn main() -> ExitCode {
    println!("The Yoga's installer. It erases nothing until you choose a drive and type the word.");
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            println!("\nyoga-install: {e}");
            println!("For a terminal press Ctrl-Alt-F2; `sudo yoga-install` there starts again.");
            ExitCode::FAILURE
        }
    }
}
