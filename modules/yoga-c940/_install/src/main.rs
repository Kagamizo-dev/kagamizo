//! yoga-install: puts the workstation on the Yoga's own drive (./lib.rs).
//!
//! It runs by itself on the installer stick's first console and does, in
//! order, saying each step as it goes:
//!
//!   1. finds the laptop's drive and refuses anything else;
//!   2. waits for the network, opening the Wi-Fi chooser if there is none;
//!   3. asks for the word ERASE, typed whole;
//!   4. lays the drive out (the passphrase for the drive is asked here,
//!      twice, by the disk tool itself, and is never seen by this program);
//!   5. installs the pinned system from our cache;
//!   6. waits for Enter, then restarts into it.
//!
//! Anything that fails stops it there with the reason; nothing is erased
//! before step 4. `yoga-install --look` does steps 1 and 2 only.
use std::io::{BufRead, Write};
use std::net::ToSocketAddrs;
use std::path::Path;
use std::process::{Command, ExitCode};
use std::time::Duration;
use yoga_install::{confirmed, drive, install, Plan, ERASE};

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

fn run(look: bool) -> Result<(), String> {
    let plan: Plan = serde_json::from_str(include_str!(env!("YOGA_INSTALL"))).map_err(|e| format!("the plan does not read: {e}"))?;

    say("1 of 6: the drive");
    let found = drive(Path::new("/sys"), &plan.disk)?;
    println!("{}: {} ({} GB). This is the drive that will be erased.", plan.disk, found.model, found.gigabytes);

    say("2 of 6: the network");
    while !online(&plan.host) {
        println!("{} cannot be reached. Choose a Wi-Fi network in the screen that opens, then leave it.", plan.host);
        println!("Press Enter to open it.");
        line();
        let _ = Command::new("nmtui").arg("connect").status();
        std::thread::sleep(Duration::from_secs(4));
    }
    println!("{} answers.", plan.host);
    if look {
        println!("\nLooked only: nothing was changed.");
        return Ok(());
    }

    say("3 of 6: your word");
    println!("Everything on {} will be erased: Windows and every file on it. This cannot be undone.", plan.disk);
    print!("Type {ERASE} and press Enter to go on; anything else stops here: ");
    if !confirmed(&line()) {
        return Err("stopped: nothing was erased".into());
    }

    say("4 of 6: the drive is laid out");
    println!("You are now asked for the drive's passphrase, twice. You will type it at every power-on, so choose one you will keep.");
    ran(&plan.layout, &[])?;

    say("5 of 6: the system is installed from our cache");
    let command = install(&plan);
    ran(&command[0], &command[1..])?;

    say("6 of 6: done");
    println!("The workstation is installed. Press Enter, take the stick out when the screen goes dark, and it starts from its own drive.");
    line();
    ran("systemctl", &["reboot".to_owned()])
}

fn main() -> ExitCode {
    let look = std::env::args().nth(1).as_deref() == Some("--look");
    println!("The Yoga's installer. It installs the Kagamizo workstation on this laptop's own drive.");
    match run(look) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            println!("\nyoga-install: {e}");
            println!("Nothing more is done. For a terminal press Ctrl-Alt-F2; `sudo yoga-install` there starts again.");
            ExitCode::FAILURE
        }
    }
}
