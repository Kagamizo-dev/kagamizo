//! tmux-session: `nix run .#tmux` starts a fresh, separate tmux server on the
//! `harness` socket with the updated harness config. It removes TMUX/TMUX_PANE
//! so it can also be launched from inside the current tmux session without
//! touching that server.
use std::env;
use std::process::{Command, ExitCode};

const TMUX: &str = env!("HARNESS_TMUX");
const CONF: &str = match option_env!("HARNESS_TMUX_CONF") {
    Some(conf) => conf,
    None => "",
};

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.iter().any(|a| a == "--print-config") {
        println!("{CONF}");
        return ExitCode::SUCCESS;
    }
    if CONF.is_empty() {
        eprintln!("tmux-session: built without a tmux config");
        return ExitCode::from(2);
    }
    let socket = env::var("HARNESS_TMUX_SOCKET").unwrap_or_else(|_| "harness".into());
    let cwd = env::current_dir()
        .map(|p| p.to_string_lossy().into_owned())
        .unwrap_or_else(|_| ".".into());
    let mut cmd = Command::new(TMUX);
    cmd.args([
        "-L",
        &socket,
        "-f",
        CONF,
        "new-session",
        "-A",
        "-s",
        "harness",
        "-c",
        &cwd,
    ]);
    cmd.env_remove("TMUX");
    cmd.env_remove("TMUX_PANE");
    match cmd.status() {
        Ok(status) if status.success() => ExitCode::SUCCESS,
        Ok(status) => ExitCode::from(status.code().unwrap_or(1) as u8),
        Err(e) => {
            eprintln!("tmux-session: {e}");
            ExitCode::from(1)
        }
    }
}
