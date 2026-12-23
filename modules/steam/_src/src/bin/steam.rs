//! `steam`: Steam as an app on a host that imports modules/steam — no VM, no
//! passthrough. It asks governance for `steam:sign-in`, runs itself under the
//! `steam` secretspec profile so the login comes from Proton Pass, and starts
//! the host's Steam client with `-login`.
//!
//! The host's own graphics are used: the profile that carries this app also
//! enables 32-bit graphics and the gaming tuning (modules/steam/_nixos.nix).
use std::ffi::OsString;
use std::process::Command;

const CLIENT: &str = env!("STEAM_CLIENT");
const GOVERNANCE: &str = env!("STEAM_GOVERNANCE");
const SECRETSPEC: &str = env!("STEAM_SECRETSPEC");
const SPEC: &str = env!("STEAM_SPEC");
const PROFILE: &str = env!("STEAM_SECRET_PROFILE");
const ACCOUNT: &str = env!("STEAM_ACCOUNT");

fn login() -> Option<(String, String)> {
    let account = std::env::var("STEAM_ACCOUNT").ok().filter(|v| !v.is_empty())?;
    let password = std::env::var("STEAM_PASSWORD").ok().filter(|v| !v.is_empty())?;
    Some((account, password))
}

fn main() {
    let args: Vec<OsString> = std::env::args_os().skip(1).collect();
    let credentials = match login() {
        Some(pair) => pair,
        None if std::env::var("STEAM_SECRETS_ACTIVE").ok().as_deref() == Some("1") => {
            eprintln!("steam: secretspec did not provide STEAM_ACCOUNT and STEAM_PASSWORD");
            std::process::exit(1);
        }
        None => {
            let status = Command::new(GOVERNANCE)
                .arg("steam:sign-in")
                .arg(ACCOUNT)
                .status();
            if !status.map(|s| s.success()).unwrap_or(false) {
                eprintln!("steam: governance refused steam:sign-in on {ACCOUNT}");
                std::process::exit(3);
            }
            let exe = match std::env::current_exe() {
                Ok(e) => e,
                Err(e) => {
                    eprintln!("steam: current_exe: {e}");
                    std::process::exit(1);
                }
            };
            let provider = std::env::var("PROTON_PASS_KEY_PROVIDER").unwrap_or_else(|_| "fs".into());
            let status = Command::new(SECRETSPEC)
                .args([
                    "run",
                    "--file",
                    SPEC,
                    "--profile",
                    PROFILE,
                    "--reason",
                    "steam: sign in as steam-mirazo with the Proton Pass login",
                    "--",
                ])
                .arg(exe)
                .args(&args)
                .env("STEAM_SECRETS_ACTIVE", "1")
                .env("PROTON_PASS_KEY_PROVIDER", provider)
                .status();
            std::process::exit(match status {
                Ok(s) => s.code().unwrap_or(1),
                Err(e) => {
                    eprintln!("steam: {SECRETSPEC}: {e}");
                    1
                }
            });
        }
    };

    let mut command = Command::new(CLIENT);
    command
        .arg("-login")
        .arg(&credentials.0)
        .arg(&credentials.1);
    if args.is_empty() {
        command.args(["-tenfoot", "-pipewire-dmabuf"]);
    } else {
        command.args(&args);
    }
    let status = command.status();
    std::process::exit(match status {
        Ok(s) if s.success() => 0,
        Ok(s) => s.code().unwrap_or(1),
        Err(e) => {
            eprintln!("steam: {CLIENT}: {e}");
            1
        }
    });
}
