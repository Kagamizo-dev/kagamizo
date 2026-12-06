//! yoga-install: puts the workstation on a drive (./lib.rs).
//!
//! It runs by itself on the installer stick's first console and starts
//! with a choice. It erases nothing by itself.
//!
//!   1  Install on an external drive   beside whatever the laptop holds;
//!                                     the laptop's own drive is not
//!                                     opened, mounted or written
//!   2  Install inside the laptop      on the laptop's own drive, erasing it
//!   3  Look                           read only: the drives this machine has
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
use yoga_install::{chosen, confirmed, drive, externals, install, stick, Plan, ERASE};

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
        println!("{} cannot be reached. Choose a Wi-Fi network in the screen that opens, then leave it.", plan.host);
        println!("Press Enter to open it.");
        line();
        let _ = Command::new("nmtui").arg("connect").status();
        std::thread::sleep(Duration::from_secs(4));
    }
    println!("{} answers.", plan.host);
}

/// The word, the layout, the system, the restart: the same for any drive.
fn onto(plan: &Plan, device: &str, what_is_lost: &str, layout: &str, system: &str, after: &str) -> Result<(), String> {
    say("your word");
    println!("Everything on {device} will be erased: {what_is_lost}. This cannot be undone.");
    print!("Type {ERASE} and press Enter to go on; anything else stops here: ");
    if !confirmed(&line()) {
        return Err("stopped: nothing was erased".into());
    }
    say("the drive is laid out");
    println!("You are now asked for the drive's passphrase, twice. You will type it at every power-on, so choose one you will keep.");
    ran(layout, &[])?;
    say("the system is installed from our cache");
    let command = install(plan, system);
    ran(&command[0], &command[1..])?;
    say("done");
    println!("{after}");
    line();
    ran("systemctl", &["reboot".to_owned()])
}

fn inside(plan: &Plan) -> Result<(), String> {
    say("the laptop's own drive");
    let found = drive(Path::new("/sys"), &plan.disk)?;
    println!("{}: {} ({} GB).", plan.disk, found.model, found.gigabytes);
    network(plan);
    onto(plan, &plan.disk, "Windows and every file on it", &plan.layout, &plan.system, "The workstation is installed. Press Enter, take the stick out when the screen goes dark, and it starts from its own drive.")
}

fn outside(plan: &Plan) -> Result<(), String> {
    say("the external drive");
    let mounts = std::fs::read_to_string("/proc/mounts").unwrap_or_default();
    let offered = externals(Path::new("/sys"), &plan.disk, stick(&mounts).as_deref());
    if offered.is_empty() {
        return Err("no external drive of 32 GB or more is plugged in besides this stick. Plug one in and choose again".into());
    }
    for (i, e) in offered.iter().enumerate() {
        println!("  {}  {}  {} ({} GB)", i + 1, e.device, e.model, e.gigabytes);
    }
    println!("The laptop's own drive ({}) is not on this list and is not touched.", plan.disk);
    print!("Which one? Its number, then Enter: ");
    let Some(pick) = chosen(&line(), offered.len()) else {
        return Err("stopped: that is not a number on the list".into());
    };
    let target = &offered[pick];
    // The layout writes to one fixed path; it is pointed at the drive chosen.
    let _ = std::fs::remove_file(&plan.portable.target);
    std::os::unix::fs::symlink(&target.device, &plan.portable.target).map_err(|e| format!("{}: {e}", plan.portable.target))?;
    network(plan);
    onto(
        plan,
        &format!("{} ({}, {} GB)", target.device, target.model, target.gigabytes),
        "every file on that external drive",
        &plan.portable.layout,
        &plan.portable.system,
        "The workstation is on the external drive. Press Enter, take this stick out when the screen goes dark, then hold F12 at the Lenovo logo and choose the external drive.",
    )
}

fn look(plan: &Plan) -> Result<(), String> {
    say("what this machine has (nothing is changed)");
    match drive(Path::new("/sys"), &plan.disk) {
        Ok(found) => println!("The laptop's own drive, {}: {} ({} GB). It is seen.", plan.disk, found.model, found.gigabytes),
        Err(why) => println!("The laptop's own drive: {why}."),
    }
    let _ = Command::new("lsblk").args(["-o", "NAME,SIZE,TYPE,FSTYPE,LABEL,MODEL"]).status();
    println!("\nA partition whose FSTYPE reads BitLocker is locked: it needs its 48-digit recovery key to be read.");
    Ok(())
}

fn run() -> Result<(), String> {
    let plan: Plan = serde_json::from_str(include_str!(env!("YOGA_INSTALL"))).map_err(|e| format!("the plan does not read: {e}"))?;
    loop {
        println!("\n  1  Install on an external drive (the laptop's own drive is not touched)");
        println!("  2  Install inside the laptop (erases the laptop's own drive)");
        println!("  3  Look at the drives (changes nothing)");
        print!("Which? 1, 2 or 3, then Enter: ");
        let outcome = match chosen(&line(), 3) {
            Some(0) => outside(&plan),
            Some(1) => inside(&plan),
            Some(2) => look(&plan),
            _ => {
                println!("That is not 1, 2 or 3.");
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
