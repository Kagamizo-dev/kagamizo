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
use std::io::{BufRead, Write};
use std::net::ToSocketAddrs;
use std::path::Path;
use std::process::{Command, ExitCode};
use std::time::Duration;
use yoga_install::{chosen, confirmed, drives, externals, install, internals, stick, Drive, Install, Plan, ERASE};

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
fn onto(plan: &Plan, target: &Drive, how: &Install, kept: &str, after: &str) -> Result<(), String> {
    network(plan);
    say("your word");
    println!("Everything on {} ({}, {} GB, {}) will be erased. This cannot be undone.", target.device, target.model, target.gigabytes, target.attached);
    println!("{kept}");
    print!("Type {ERASE} and press Enter to go on; anything else stops here: ");
    if !confirmed(&line()) {
        return Err("stopped: nothing was erased".into());
    }
    // The layout writes to one fixed path, pointed here at the drive chosen.
    let _ = std::fs::remove_file(&how.target);
    std::os::unix::fs::symlink(&target.device, &how.target).map_err(|e| format!("{}: {e}", how.target))?;
    say("the drive is laid out");
    println!("You are now asked for the drive's passphrase, twice. You will type it at every power-on, so choose one you will keep.");
    ran(&how.layout, &[])?;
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
    onto(plan, target, &plan.portable, "Nothing inside the laptop is opened, mounted or written.", "The workstation is on the external drive. Press Enter, take this stick out when the screen goes dark, then hold F12 at the Lenovo logo and choose the external drive.")
}

fn inside(plan: &Plan) -> Result<(), String> {
    say("a drive inside the laptop");
    let (all, _) = here();
    let offered = internals(&all);
    if offered.is_empty() {
        return Err("this machine shows no drive inside it of 32 GB or more".into());
    }
    println!("Drives inside the laptop. Whatever is on the one you pick is lost: Windows, and every file on it.");
    let target = pick(&offered)?;
    onto(plan, target, &plan.inside, "Any other drive is left as it is.", "The workstation is installed. Press Enter, take the stick out when the screen goes dark, and it starts from its own drive.")
}

/// A command's output, shown; a missing command is said, not fatal.
fn show(title: &str, program: &str, args: &[&str]) {
    println!("\n-- {title}");
    if Command::new(program).args(args).status().is_err() {
        println!("({program} is not on this stick)");
    }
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
    show("the kernel's last errors", "dmesg", &["--level=err,crit,alert,emerg", "--ctime", "--nopager"]);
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
        print!("Which? 1 to 4, then Enter: ");
        let outcome = match chosen(&line(), 4) {
            Some(0) => outside(&plan),
            Some(1) => inside(&plan),
            Some(2) => look(),
            Some(3) => hardware(),
            _ => {
                println!("That is not 1, 2, 3 or 4.");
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
