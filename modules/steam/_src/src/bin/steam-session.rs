//! `steam-session`: the guest X-session entry point.
//!
//!   steam-session --store           oneshot: read the fw_cfg systemd
//!                                   credentials into /run/steam-login
//!   steam-session STEAM [ARGS...]   start Steam (with its delivered login
//!                                   if one was passed) as the session
use std::ffi::OsString;
use std::path::Path;

fn main() {
    let mut args = std::env::args_os().skip(1);
    match args.next() {
        Some(first) if first == "--store" => {
            if let Err(e) = steam_profile::session::store_credentials() {
                eprintln!("steam-session: {e}");
                std::process::exit(1);
            }
            std::process::exit(0);
        }
        Some(steam) => {
            if !Path::new(&steam).is_file() {
                eprintln!("steam-session: {steam:?} is not an executable");
                std::process::exit(2);
            }
            let rest: Vec<OsString> = args.collect();
            std::process::exit(steam_profile::session::run_session(&steam, &rest));
        }
        None => {
            eprintln!("usage: steam-session --store | steam-session STEAM [ARGS...]");
            std::process::exit(2);
        }
    }
}
