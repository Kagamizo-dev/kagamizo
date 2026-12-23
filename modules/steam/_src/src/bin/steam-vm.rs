//! `steam-vm`: boot the optimized Steam profile in a QEMU window.
//!
//!   steam-vm                 a window, KVM when available, virtio-gl with a
//!                            virtio-vga fallback; asks governance and runs
//!                            under the `steam` secretspec profile so the
//!                            guest opens on the owner's Steam login
//!   steam-vm --no-login      the same VM without sign-in credentials
//!   steam-vm --boot-test     headless, prints the milliseconds to
//!                            graphical.target on stdout
//!   steam-vm --timeout SECS  how long --boot-test may take (default 180)
use std::time::Duration;

fn main() {
    let mut mode = steam_profile::Mode::Interactive;
    let mut timeout = steam_profile::default_timeout();
    let mut login = true;
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--boot-test" => {
                mode = steam_profile::Mode::BootTest;
                login = false;
            }
            "--no-login" => login = false,
            "--timeout" => {
                let raw = args.next().unwrap_or_default();
                timeout = match raw.parse::<u64>() {
                    Ok(s) if s > 0 => Duration::from_secs(s),
                    _ => {
                        eprintln!("steam-profile: --timeout needs a positive number of seconds");
                        std::process::exit(2);
                    }
                };
            }
            "--help" | "-h" => {
                eprintln!("usage: steam-vm [--no-login] [--boot-test] [--timeout SECONDS]");
                return;
            }
            other => {
                eprintln!("steam-profile: unknown argument {other:?}; try --help");
                std::process::exit(2);
            }
        }
    }
    std::process::exit(steam_profile::run(mode, timeout, login));
}
