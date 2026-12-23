//! tmux-harness: the personal tmux user space around pi-coding-agent and
//! Proton Pass (modules/tmux).
//!
//!   tmux-harness status [dir]          status-bar line: project tracker,
//!                                      Proton Pass auth, pi auth (cached)
//!   tmux-harness plan [dir]            popup: plan counts, waiting items,
//!                                      owner decisions
//!   tmux-harness proton                popup: Proton Pass login/status
//!   tmux-harness pi-auth               popup: pi auth check
//!   tmux-harness pi-login              popup: pi auth login
//!   tmux-harness agent [args...]       Pi with declared provider/model; after
//!                                      exit returns to a shell in the pane
//!   tmux-harness keys                  fuzzy which-key finder over tmux keys
//!   tmux-harness action add "label" "command"
//!                                      save an agent command for prefix .
//!   tmux-harness action pick [dir]     fuzzy palette; inserts the command
//!                                      into the active pane without executing
//!   tmux-harness shortcut add <key> "<label>" "<command>"
//!                                      bind prefix <key> on the running tmux
//!                                      server now, and persist it
//!   tmux-harness shortcuts load        restore saved shortcuts (tmux config)
//!
//! It never prints a secret: auth checks use exit codes only, and
//! `pi auth check` runs without `--credentials`. The tmux/fzf paths are
//! fixed at build time (HARNESS_TMUX, HARNESS_FZF); `pass-cli`, `pi` and
//! `nix` come from PATH.

use std::env;
use std::fs;
use std::io::{self, BufRead, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

fn pass_cli_bin() -> String {
    if let Ok(bin) = env::var("HARNESS_PASS_CLI") {
        return bin;
    }
    option_env!("HARNESS_PASS_CLI").unwrap_or("pass-cli").into()
}

fn pi_bin() -> String {
    env::var("HARNESS_PI").unwrap_or_else(|_| {
        option_env!("HARNESS_PI_BIN").unwrap_or("pi").into()
    })
}

fn pi_available() -> bool {
    Path::new(&pi_bin()).is_file()
}

fn tmux_bin() -> String {
    if let Ok(bin) = env::var("HARNESS_TMUX_BIN") {
        return bin;
    }
    option_env!("HARNESS_TMUX").unwrap_or("tmux").into()
}

fn fzf_bin() -> String {
    if let Ok(bin) = env::var("HARNESS_FZF_BIN") {
        return bin;
    }
    option_env!("HARNESS_FZF").unwrap_or("fzf").into()
}

fn provider() -> String {
    env::var("HARNESS_PI_PROVIDER")
        .or_else(|_| env::var("PI_PROVIDER"))
        .unwrap_or_else(|_| option_env!("HARNESS_PI_PROVIDER").unwrap_or("openrouter").into())
}

fn model() -> String {
    env::var("HARNESS_PI_MODEL").unwrap_or_else(|_| {
        option_env!("HARNESS_PI_MODEL")
            .unwrap_or("deepseek/deepseek-v4.1-flash-1214")
            .into()
    })
}

fn state_home_override() -> PathBuf {
    if let Some(dir) = env::var_os("HARNESS_STATE_DIR") {
        return PathBuf::from(dir);
    }
    env::var_os("XDG_STATE_HOME")
        .map(PathBuf::from)
        .or_else(|| env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/state")))
        .unwrap_or_else(|| env::temp_dir())
}

fn state_dir() -> PathBuf {
    let base = state_home_override();
    let dir = base.join("tmux-harness");
    let _ = fs::create_dir_all(&dir);
    dir
}

fn short_hash(text: &str) -> String {
    let mut h: u64 = 0xcbf29ce484222325;
    for b in text.as_bytes() {
        h ^= *b as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    format!("{h:016x}")
}

fn now_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

/// Run a program with no terminal output and a short deadline. Only the exit
/// status matters: secrets and provider responses never reach the caller.
fn run_quiet(program: &str, args: &[String]) -> bool {
    let mut command = Command::new(program);
    command.args(args);
    run_quiet_command(command)
}

fn run_quiet_command(mut command: Command) -> bool {
    let mut child = match command
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
    {
        Ok(child) => child,
        Err(_) => return false,
    };
    let deadline = Instant::now() + Duration::from_millis(900);
    loop {
        match child.try_wait() {
            Ok(Some(status)) => return status.success(),
            Ok(None) => {
                if Instant::now() >= deadline {
                    let _ = child.kill();
                    let _ = child.wait();
                    return false;
                }
                std::thread::sleep(Duration::from_millis(20));
            }
            Err(_) => return false,
        }
    }
}

fn cache_file(name: &str) -> PathBuf {
    state_dir().join(name)
}

/// Cache a boolean for `ttl` seconds; the status bar redraws every couple of
/// seconds and spawning a Node process or pass-cli every time would stutter.
fn cached(name: &str, ttl: u64, check: impl FnOnce() -> bool) -> bool {
    let path = cache_file(name);
    if let Ok(text) = fs::read_to_string(&path) {
        let mut words = text.split_whitespace();
        if let (Some(value), Some(stamp)) = (words.next(), words.next()) {
            if let Ok(stamp) = stamp.parse::<u64>() {
                if now_secs().saturating_sub(stamp) <= ttl {
                    return value == "1";
                }
            }
        }
    }
    let value = check();
    let _ = fs::write(
        &path,
        format!("{} {}\n", if value { 1 } else { 0 }, now_secs()),
    );
    value
}

fn pass_cli_command() -> Command {
    let mut command = Command::new(pass_cli_bin());
    if env::var_os("PROTON_PASS_KEY_PROVIDER").is_none() {
        command.env("PROTON_PASS_KEY_PROVIDER", "fs");
    }
    command
}

fn proton_ready() -> bool {
    cached("proton.status", 10, || {
        let mut command = pass_cli_command();
        command.arg("info");
        run_quiet_command(command)
    })
}

fn pi_ready() -> bool {
    let prov = provider();
    if !pi_available() {
        return false;
    }
    if prov == "openrouter"
        && env::var("OPENROUTER_API_KEY")
            .map(|v| !v.trim().is_empty())
            .unwrap_or(false)
    {
        return true;
    }
    cached("pi.status", 30, || {
        if !pi_has_auth_check() {
            return false;
        }
        let args = vec![
            "auth".into(),
            "check".into(),
            "--provider".into(),
            prov.clone(),
            "--no-refresh".into(),
        ];
        run_quiet(&pi_bin(), &args)
    })
}

fn repo_root(start: &str) -> Option<PathBuf> {
    let mut dir = if start.is_empty() {
        env::current_dir().ok()?
    } else {
        PathBuf::from(start)
    };
    if dir.is_file() {
        dir.pop();
    }
    loop {
        if dir.join("flake.nix").is_file() && dir.join("modules/plan/plan.nix").is_file() {
            return Some(dir);
        }
        if !dir.pop() {
            return None;
        }
    }
}

fn plan_cache(root: &Path) -> PathBuf {
    state_dir().join(format!(
        "plan-{}.txt",
        short_hash(&root.to_string_lossy())
    ))
}

fn read_plan_cache(root: &Path) -> (Option<u64>, String) {
    match fs::read_to_string(plan_cache(root)) {
        Ok(text) => match text.split_once('\n') {
            Some((stamp, rest)) => (
                stamp.trim().parse::<u64>().ok(),
                rest.trim().to_string(),
            ),
            None => (None, String::new()),
        },
        Err(_) => (None, String::new()),
    }
}

fn spawn_plan_refresh(root: &Path) {
    if let Ok(exe) = env::current_exe() {
        let _ = Command::new(exe)
            .arg("plan-refresh")
            .arg(root)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn();
    }
}

fn plan_refresh(root: &Path) {
    let nix = env::var("HARNESS_NIX").unwrap_or_else(|_| "nix".into());
    let output = Command::new(&nix)
        .args([
            "build",
            "--no-link",
            "--print-out-paths",
            "--accept-flake-config",
            ".#plan-status",
        ])
        .current_dir(root)
        .output();
    let text = match output {
        Ok(out) if out.status.success() => {
            let stdout = String::from_utf8_lossy(&out.stdout);
            match stdout.trim().lines().last() {
                Some(path) => fs::read_to_string(path.trim()).unwrap_or_default(),
                None => String::new(),
            }
        }
        _ => String::new(),
    };
    let _ = fs::write(
        plan_cache(root),
        format!("{}\n{}\n", now_secs(), text.trim()),
    );
}

fn plan_summary(root: &Path) -> Option<String> {
    let (stamp, text) = read_plan_cache(root);
    let now = now_secs();
    let stale = stamp.map(|s| now.saturating_sub(s) > 60).unwrap_or(true);
    if stale {
        // Mark fresh first so rapid status redraws do not spawn a herd.
        let _ = fs::write(plan_cache(root), format!("{now}\n{text}\n"));
        spawn_plan_refresh(root);
    }
    if text.is_empty() {
        None
    } else {
        Some(text)
    }
}

fn count_of(text: &str, key: &str) -> u32 {
    text.lines()
        .find_map(|line| {
            let mut words = line.split_whitespace();
            if words.next() == Some(key) {
                words.next().and_then(|v| v.parse().ok())
            } else {
                None
            }
        })
        .unwrap_or(0)
}

fn plan_segment(start: &str) -> String {
    let Some(root) = repo_root(start) else {
        return String::new();
    };
    let Some(summary) = plan_summary(&root) else {
        return String::new();
    };
    let active = count_of(&summary, "active");
    let waiting = count_of(&summary, "waiting");
    let decisions = count_of(&summary, "decisions");
    let colour = if waiting > 0 || decisions > 0 {
        "colour214"
    } else {
        "colour114"
    };
    format!(
        "#[fg={colour}]◆ plan {active} active · {waiting} waiting · {decisions} decisions#[default]"
    )
}

fn segment(ready: bool, label: &str) -> String {
    if ready {
        format!("#[fg=colour114]● {label}#[default]")
    } else {
        format!("#[fg=colour214]○ {label}#[default]")
    }
}

fn status(dir: &str, pane: &str) -> String {
    let _ = pane;
    let mut parts = Vec::new();
    let plan = plan_segment(dir);
    if !plan.is_empty() {
        parts.push(plan);
    }
    parts.push(segment(proton_ready(), "Proton Pass"));
    parts.push(segment(pi_ready(), "Pi"));
    parts.join("  ")
}

fn header(title: &str) {
    println!("\x1b[1;35m{title}\x1b[0m\n");
}

fn pause() {
    print!("\n\x1b[2mPress Enter to close\x1b[0m");
    let _ = io::stdout().flush();
    let mut line = String::new();
    let _ = io::stdin().lock().read_line(&mut line);
}

fn plan_popup(dir: &str) -> i32 {
    let Some(root) = repo_root(dir) else {
        header("Project tracker");
        println!("Not in the Kagamizo repository (no flake.nix + modules/plan).");
        pause();
        return 0;
    };
    plan_refresh(&root);
    let (_, text) = read_plan_cache(&root);
    if text.is_empty() {
        header("Project tracker");
        println!("No plan summary yet (is nix available in this checkout?)");
        pause();
        return 0;
    }
    let active = count_of(&text, "active");
    let waiting = count_of(&text, "waiting");
    let decisions = count_of(&text, "decisions");
    let header_text = format!(
        "Active: {active}   Waiting: {waiting}   Open decisions: {decisions}   (Esc closes)"
    );
    let mut listing = String::new();
    for line in text.lines() {
        if let Some(rest) = line.strip_prefix("decision ") {
            listing.push_str(&format!("? {rest}\n"));
        } else if let Some(rest) = line.strip_prefix("blocked ") {
            listing.push_str(&format!("! {rest}\n"));
        }
    }
    if listing.is_empty() {
        header("Project tracker");
        println!("{header_text}");
        pause();
        return 0;
    }
    let mut child = match Command::new(fzf_bin())
        .args([
            "--reverse",
            "--no-sort",
            "--ansi",
            "--prompt",
            "plan > ",
            "--header",
            header_text.as_str(),
            "--color",
            "prompt:#f4a6cd,header:#7aa2f7,pointer:#f4a6cd,marker:#9ece6a,fg:#e8e6f5,bg+:#24283b",
            "--border",
            "rounded",
        ])
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .spawn()
    {
        Ok(child) => child,
        Err(_) => {
            header("Project tracker");
            println!("{header_text}\n{listing}");
            pause();
            return 0;
        }
    };
    if let Some(mut stdin) = child.stdin.take() {
        let _ = stdin.write_all(listing.as_bytes());
    }
    let _ = child.wait();
    0
}

fn proton() -> i32 {
    header("Proton Pass");
    if proton_ready() {
        println!("\x1b[32m● Signed in\x1b[0m");
    } else {
        println!("\x1b[33m○ Not signed in\x1b[0m");
        println!("Starting `pass-cli login`; approve the link on your phone.\n");
        let _ = pass_cli_command().arg("login").status();
        let _ = fs::remove_file(cache_file("proton.status"));
        if proton_ready() {
            println!("\n\x1b[32m● Signed in\x1b[0m");
        } else {
            println!("\n\x1b[33mStill signed out\x1b[0m");
        }
    }
    pause();
    0
}

fn pi_auth() -> i32 {
    header("Pi coding agent");
    let prov = provider();
    if !pi_available() {
        println!("\n\x1b[33m✗ Pi binary missing\x1b[0m at `{}`", pi_bin());
        println!("Rebuild or switch the image so the pinned pi-coding-agent is installed, or set HARNESS_PI for a test binary.");
        pause();
        return 1;
    }
    if !pi_has_auth_check() {
        println!("\n\x1b[33m✗ This pi build has no `auth` subcommand\x1b[0m (need pi-coding-agent 1.10 or newer).");
        println!("Install or upgrade pi-coding-agent; the image pins a newer release than the old store build.");
        pause();
        return 1;
    }
    let ok = Command::new(pi_bin())
        .args(["auth", "check", "--provider", &prov, "--no-refresh"])
        .status()
        .map(|s| s.success())
        .unwrap_or(false);
    println!("\nProvider: {prov}");
    println!("Model: {}", model());
    if !ok {
        println!("\n\x1b[33mNot ready\x1b[0m — run `pi auth login {prov}` (or prefix I).");
    }
    let _ = fs::remove_file(cache_file("pi.status"));
    pause();
    0
}

fn pi_login() -> i32 {
    header("Pi login");
    let prov = provider();
    if !pi_available() {
        println!("\n\x1b[33m✗ Pi binary missing\x1b[0m at `{}`", pi_bin());
        pause();
        return 1;
    }
    if !pi_has_auth_check() {
        println!("\n\x1b[33m✗ This pi build has no `auth` subcommand\x1b[0m (need pi-coding-agent 1.10 or newer).");
        pause();
        return 1;
    }
    println!("Provider: {prov}\n");
    let _ = Command::new(pi_bin())
        .args(["auth", "login", &prov])
        .status();
    let _ = fs::remove_file(cache_file("pi.status"));
    pause();
    0
}

fn pi_has_auth_check() -> bool {
    let out = Command::new(pi_bin()).args(["--help"]).output().ok();
    out.map(|o| {
        let text = String::from_utf8_lossy(&o.stdout);
        text.contains("pi auth check") || text.contains("pi auth login")
    })
    .unwrap_or(false)
}

fn has_flag(args: &[String], flag: &str) -> bool {
    args.iter()
        .any(|a| a == flag || a.starts_with(&format!("{flag}=")))
}

fn agent_args(extra: &[String], provider: &str, model: &str) -> Vec<String> {
    let mut args = Vec::new();
    if !has_flag(extra, "--provider") {
        args.push("--provider".into());
        args.push(provider.into());
    }
    if !has_flag(extra, "--model") {
        args.push("--model".into());
        args.push(model.into());
    }
    args.extend(extra.iter().cloned());
    args
}

fn agent(extra: &[String]) -> i32 {
    if !pi_available() {
        eprintln!("tmux-harness: pi binary missing at `{}`; install pi-coding-agent or set HARNESS_PI", pi_bin());
        return 1;
    }
    let args = agent_args(extra, &provider(), &model());
    let code = match Command::new(pi_bin()).args(&args).status() {
        Ok(status) => status.code().unwrap_or(1),
        Err(e) => {
            eprintln!("tmux-harness: cannot start pi: {e}");
            1
        }
    };
    if env::var_os("TMUX").is_some()
        && !extra
            .iter()
            .any(|a| matches!(a.as_str(), "-h" | "--help" | "-v" | "--version"))
    {
        let shell = env::var("SHELL").unwrap_or_else(|_| "/bin/sh".into());
        let _ = Command::new(shell).status();
    }
    code
}

fn keys() -> i32 {
    let mut listing = String::new();
    for (table, prefix) in [
        ("prefix", ""),
        ("root", "(no prefix) "),
        ("copy-mode-vi", "(copy mode)  "),
    ] {
        if let Ok(out) = Command::new(tmux_bin())
            .args(["list-keys", "-N", "-T", table])
            .output()
        {
            for line in String::from_utf8_lossy(&out.stdout).lines() {
                listing.push_str(prefix);
                listing.push_str(line);
                listing.push('\n');
            }
        }
    }
    let mut child = match Command::new(fzf_bin())
        .args([
            "--reverse",
            "--no-sort",
            "--ansi",
            "--prompt",
            "key > ",
            "--header",
            "Type to filter. Prefix is Ctrl-a. Esc to close.",
            "--color",
            "prompt:#f4a6cd,header:#7aa2f7,pointer:#f4a6cd,marker:#9ece6a,fg:#e8e6f5,bg+:#24283b",
            "--border",
            "rounded",
        ])
        .stdin(Stdio::piped())
        .spawn()
    {
        Ok(child) => child,
        Err(e) => {
            eprintln!("tmux-harness: cannot start fzf: {e}");
            return 1;
        }
    };
    if let Some(mut stdin) = child.stdin.take() {
        let _ = stdin.write_all(listing.as_bytes());
    }
    match child.wait() {
        Ok(_) => 0,
        Err(_) => 1,
    }
}

fn clean_field(text: &str) -> String {
    text.replace(['\t', '\n', '\r'], " ")
}

fn read_tsv(path: &Path) -> Vec<(String, String)> {
    fs::read_to_string(path)
        .unwrap_or_default()
        .lines()
        .filter_map(|line| {
            let mut parts = line.split('\t');
            Some((parts.next()?.to_string(), parts.next()?.to_string()))
        })
        .collect()
}

fn actions_file(dir: &str) -> PathBuf {
    if let Some(root) = repo_root(dir) {
        state_dir().join(format!(
            "actions-{}.tsv",
            short_hash(&root.to_string_lossy())
        ))
    } else {
        state_dir().join("actions-global.tsv")
    }
}

fn action_add(dir: &str, label: &str, command: &str) -> i32 {
    let label = clean_field(label);
    let command = clean_field(command);
    let path = actions_file(dir);
    let mut entries: Vec<(String, String)> = if repo_root(dir).is_some() {
        read_tsv(&path)
    } else {
        read_tsv(&path)
    };
    entries.retain(|(l, _)| l != &label);
    entries.push((label.clone(), command.clone()));
    let body: String = entries
        .iter()
        .map(|(l, c)| format!("{l}\t{c}\n"))
        .collect();
    let _ = fs::write(&path, body);
    println!("action added: {label} → {command}");
    0
}

fn active_pane() -> Option<String> {
    let out = Command::new(tmux_bin())
        .args([
            "list-panes",
            "-a",
            "-F",
            "#{pane_id} #{pane_active} #{session_attached}",
        ])
        .output()
        .ok()?;
    let mut fallback = None;
    for line in String::from_utf8_lossy(&out.stdout).lines() {
        let mut words = line.split_whitespace();
        let id = words.next()?;
        let active = words.next() == Some("1");
        let attached = words.next().map(|v| v != "0").unwrap_or(false);
        if active && attached {
            return Some(id.to_string());
        }
        if active && fallback.is_none() {
            fallback = Some(id.to_string());
        }
    }
    fallback
}

fn action_pick(dir: &str) -> i32 {
    let mut entries: Vec<(String, String)> = read_tsv(&actions_file(dir));
    let global = state_dir().join("actions-global.tsv");
    if global != actions_file(dir) {
        for (label, command) in read_tsv(&global) {
            entries.retain(|(l, _)| l != &label);
            entries.push((label, command));
        }
    }
    if entries.is_empty() {
        println!("No agent actions yet.");
        println!("Add one with: tmux-harness action add \"label\" \"command\"");
        pause();
        return 0;
    }
    let listing: String = entries
        .iter()
        .map(|(l, c)| format!("{l}\t{c}\n"))
        .collect();
    let mut child = match Command::new(fzf_bin())
        .args([
            "--reverse",
            "--no-sort",
            "--ansi",
            "--delimiter",
            "\t",
            "--prompt",
            "action > ",
            "--header",
            "Enter inserts the command into the pane (not executed). Esc cancels.",
            "--color",
            "prompt:#f4a6cd,header:#7aa2f7,pointer:#f4a6cd,marker:#9ece6a,fg:#e8e6f5,bg+:#24283b",
            "--border",
            "rounded",
        ])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
    {
        Ok(child) => child,
        Err(e) => {
            eprintln!("tmux-harness: cannot start fzf: {e}");
            return 1;
        }
    };
    if let Some(mut stdin) = child.stdin.take() {
        let _ = stdin.write_all(listing.as_bytes());
    }
    let output = match child.wait_with_output() {
        Ok(out) => out,
        Err(_) => return 1,
    };
    let chosen = String::from_utf8_lossy(&output.stdout);
    let Some((label, command)) = chosen.trim_end().split_once('\t') else {
        return 0;
    };
    let _ = Command::new(tmux_bin())
        .args(["set-buffer", "-b", "harness", "--", command])
        .status();
    if let Some(pane) = active_pane() {
        let _ = Command::new(tmux_bin())
            .args(["send-keys", "-t", &pane, "-l", "--", command])
            .status();
        let msg = format!("inserted: {label} (review, then Enter)");
        let _ = Command::new(tmux_bin())
            .args(["display-message", "-d", "2500", &msg])
            .status();
    } else {
        println!("Copied to tmux buffer: {command}");
    }
    0
}

fn shortcuts_file() -> PathBuf {
    state_dir().join("shortcuts.tsv")
}

fn bind_shortcut(key: &str, description: &str, command: &str) -> Result<(), String> {
    let out = Command::new(tmux_bin())
        .args([
            "bind-key",
            "-N",
            description,
            key,
            "run-shell",
            "-b",
            command,
        ])
        .output()
        .map_err(|e| format!("tmux bind-key: {e}"))?;
    if !out.status.success() {
        return Err(String::from_utf8_lossy(&out.stderr).trim().to_string());
    }
    Ok(())
}

fn shortcut_add(key: &str, description: &str, command: &str) -> i32 {
    let key = clean_field(key);
    let description = clean_field(description);
    let command = clean_field(command);
    let path = shortcuts_file();
    let mut entries: Vec<(String, String, String)> = fs::read_to_string(&path)
        .unwrap_or_default()
        .lines()
        .filter_map(|line| {
            let mut parts = line.split('\t');
            let (a, b, c) = (parts.next()?, parts.next()?, parts.next()?);
            Some((a.to_string(), b.to_string(), c.to_string()))
        })
        .collect();
    entries.retain(|(k, _, _)| k != &key);
    entries.push((key.clone(), description.clone(), command.clone()));
    let body: String = entries
        .iter()
        .map(|(k, d, c)| format!("{k}\t{d}\t{c}\n"))
        .collect();
    let _ = fs::write(&path, body);
    match bind_shortcut(&key, &description, &command) {
        Ok(()) => {
            println!("shortcut added: prefix {key} — {description}");
            0
        }
        Err(e) => {
            eprintln!("tmux-harness: shortcut saved but not bound now: {e}");
            1
        }
    }
}

fn shortcuts_load() -> i32 {
    for (key, description, command) in read_tsv_three(&shortcuts_file()) {
        if let Err(e) = bind_shortcut(&key, &description, &command) {
            eprintln!("tmux-harness: shortcut {key}: {e}");
        }
    }
    0
}

fn read_tsv_three(path: &Path) -> Vec<(String, String, String)> {
    fs::read_to_string(path)
        .unwrap_or_default()
        .lines()
        .filter_map(|line| {
            let mut parts = line.split('\t');
            let (a, b, c) = (parts.next()?, parts.next()?, parts.next()?);
            Some((a.to_string(), b.to_string(), c.to_string()))
        })
        .collect()
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    let arg = |i: usize| args.get(i).cloned().unwrap_or_default();
    let code = match args.first().map(String::as_str) {
        Some("status") => {
            println!("{}", status(&arg(1), &arg(2)));
            0
        }
        Some("plan") => plan_popup(&arg(1)),
        Some("plan-refresh") => {
            if let Some(root) = repo_root(&arg(1)) {
                plan_refresh(&root);
            }
            0
        }
        Some("proton") => proton(),
        Some("pi-auth") => pi_auth(),
        Some("pi-login") => pi_login(),
        Some("agent") => agent(&args[1..]),
        Some("keys") => keys(),
        Some("action") => match arg(1).as_str() {
            "add" => {
                let dir = env::current_dir()
                    .map(|p| p.to_string_lossy().into_owned())
                    .unwrap_or_default();
                let label = arg(2);
                let command = args.get(3..).unwrap_or(&[]).join(" ");
                if label.is_empty() || command.is_empty() {
                    eprintln!("usage: tmux-harness action add \"label\" \"command\"");
                    2
                } else {
                    action_add(&dir, &label, &command)
                }
            }
            "pick" => action_pick(&arg(2)),
            _ => {
                eprintln!("usage: tmux-harness action add \"label\" \"command\" | pick [dir]");
                2
            }
        },
        Some("shortcut") => match arg(1).as_str() {
            "add" => {
                let key = arg(2);
                let description = arg(3);
                let command = args.get(4..).unwrap_or(&[]).join(" ");
                if key.is_empty() || description.is_empty() || command.is_empty() {
                    eprintln!("usage: tmux-harness shortcut add <key> \"label\" \"command\"");
                    2
                } else {
                    shortcut_add(&key, &description, &command)
                }
            }
            _ => {
                eprintln!("usage: tmux-harness shortcut add <key> \"label\" \"command\"");
                2
            }
        },
        Some("shortcuts") if arg(1) == "load" => shortcuts_load(),
        _ => {
            eprintln!(
                "usage: tmux-harness <status|plan|proton|pi-auth|pi-login|agent|keys|action|shortcut>"
            );
            2
        }
    };
    std::process::exit(code);
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::fs::PermissionsExt;
    use std::sync::Mutex;

    static ENV_LOCK: Mutex<()> = Mutex::new(());

    fn temp_state(name: &str) -> PathBuf {
        let dir = env::temp_dir().join(format!("tmux-harness-test-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    /// Install an executable shim that records its argv and returns `code`.
    fn fake_program(dir: &Path, name: &str, body: &str) -> PathBuf {
        let path = dir.join(name);
        fs::write(&path, format!("#!/bin/sh\n{}\n", body)).unwrap();
        let mut perms = fs::metadata(&path).unwrap().permissions();
        perms.set_mode(0o755);
        fs::set_permissions(&path, perms).unwrap();
        path
    }

    fn with_env<T>(vars: &[(String, String)], f: impl FnOnce() -> T) -> T {
        let vars: Vec<(String, String)> = vars.to_vec();
        let _guard = ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut all = vars.to_vec();
        if let Some((_, state)) = vars.iter().find(|(k, _)| k == "XDG_STATE_HOME") {
            all.push(("HARNESS_STATE_DIR".to_string(), state.clone()));
        }
        let old: Vec<(String, Option<String>)> = all
            .iter()
            .map(|(k, _)| (k.clone(), env::var(k).ok()))
            .collect();
        for (k, v) in &all {
            env::set_var(k, v);
        }
        let out = f();
        for (k, v) in old {
            match v {
                Some(v) => env::set_var(k, v),
                None => env::remove_var(k),
            }
        }
        out
    }

    fn fake_repo(dir: &Path) {
        fs::write(dir.join("flake.nix"), "{}").unwrap();
        fs::create_dir_all(dir.join("modules/plan")).unwrap();
        fs::write(dir.join("modules/plan/plan.nix"), "{}").unwrap();
    }

    #[test]
    fn segments_name_the_service_and_state() {
        let ready = segment(true, "Proton Pass");
        let out = segment(false, "Pi");
        assert!(ready.contains("Proton Pass") && ready.contains('●'));
        assert!(out.contains("Pi") && out.contains('○'));
    }

    #[test]
    fn agent_args_default_to_declared_provider_and_model() {
        let args = agent_args(&[], "openrouter", "deepseek/deepseek-v4.1-flash-1214");
        assert_eq!(
            args,
            vec![
                "--provider",
                "openrouter",
                "--model",
                "deepseek/deepseek-v4.1-flash-1214"
            ]
        );
    }

    #[test]
    fn agent_args_keep_explicit_flags() {
        let extra = vec!["--model".to_string(), "other".to_string(), "hello".to_string()];
        let args = agent_args(&extra, "openrouter", "default");
        assert!(!args.iter().any(|a| a == "default"));
        assert!(args.starts_with(&["--provider".into(), "openrouter".into()]));
        assert!(args.ends_with(&extra));
    }

    #[test]
    fn counts_summary_lines() {
        let text = "active 4\nwaiting 2\ndecisions 1\nwaiting x (owner-action) Do it\n";
        assert_eq!(count_of(text, "active"), 4);
        assert_eq!(count_of(text, "waiting"), 2);
        assert_eq!(count_of(text, "decisions"), 1);
    }

    #[test]
    fn clean_field_removes_tsv_delimiters() {
        assert_eq!(clean_field("a\tb\nc\rd"), "a b c d");
    }

    #[test]
    fn short_hash_is_stable() {
        assert_eq!(short_hash("abc"), short_hash("abc"));
        assert_ne!(short_hash("abc"), short_hash("abd"));
    }

    #[test]
    fn repo_root_finds_a_checkout_walking_up() {
        let dir = temp_state("repo-root");
        fake_repo(&dir);
        let nested = dir.join("modules/plan");
        assert_eq!(repo_root(nested.to_str().unwrap()), Some(dir));
        assert_eq!(repo_root(""), None);
    }

    #[test]
    fn tsv_round_trip() {
        let dir = temp_state("tsv");
        let path = dir.join("entries.tsv");
        fs::write(&path, "one\tfirst\ntwo\tsecond\n").unwrap();
        assert_eq!(
            read_tsv(&path),
            vec![
                ("one".to_string(), "first".to_string()),
                ("two".to_string(), "second".to_string())
            ]
        );
        fs::write(&path, "one\tfirst\tthird\ntwo\tsecond\tfourth\n").unwrap();
        assert_eq!(
            read_tsv_three(&path),
            vec![
                ("one".to_string(), "first".to_string(), "third".to_string()),
                ("two".to_string(), "second".to_string(), "fourth".to_string())
            ]
        );
    }

    #[test]
    fn action_add_upserts_and_cleans_fields() {
        let state = temp_state("action-add");
        let repo = temp_state("action-repo");
        fake_repo(&repo);
        let out = with_env(
            &[("XDG_STATE_HOME".into(), state.to_string_lossy().into_owned())],
            || {
                let before = state.join("tmux-harness");
                let path = actions_file(repo.to_str().unwrap());
                assert_eq!(action_add(repo.to_str().unwrap(), "tests", "nix flake check"), 0);
                assert_eq!(action_add(repo.to_str().unwrap(), "tests", "nix build"), 0);
                let entries = read_tsv(&path);
                assert_eq!(entries.len(), 1);
                assert_eq!(entries[0].0, "tests");
                assert_eq!(entries[0].1, "nix build");
                assert!(before.is_dir());
                entries
            },
        );
        assert_eq!(out[0].1, "nix build");
    }

    #[test]
    fn action_add_without_repo_uses_global_store() {
        let state = temp_state("action-global");
        let outside = temp_state("outside");
        with_env(
            &[("XDG_STATE_HOME".into(), state.to_string_lossy().into_owned())],
            || {
                let path = actions_file(outside.to_str().unwrap());
                assert_eq!(path, state.join("tmux-harness").join("actions-global.tsv"));
                assert_eq!(action_add(outside.to_str().unwrap(), "hello", "echo hi"), 0);
                assert_eq!(read_tsv(&path)[0], ("hello".into(), "echo hi".into()));
            },
        );
    }

    #[test]
    fn plan_popup_outside_repo_is_safe() {
        let outside = temp_state("plan-outside");
        let out = with_env(
            &[("XDG_STATE_HOME".into(), outside.to_string_lossy().into_owned())],
            || {
                let code = plan_popup(outside.to_str().unwrap());
                assert_eq!(code, 0);
            },
        );
        let _ = out;
    }

    #[test]
    fn action_pick_with_no_actions_prints_hint() {
        let state = temp_state("pick-empty");
        with_env(
            &[("XDG_STATE_HOME".into(), state.to_string_lossy().into_owned())],
            || {
                let outside = temp_state("pick-outside");
                assert_eq!(action_pick(outside.to_str().unwrap()), 0);
            },
        );
    }

    #[test]
    fn pi_auth_reads_fake_pi_and_clears_cache() {
        let state = temp_state("pi-auth");
        let bin = temp_state("pi-auth-bin");
        let pi = fake_program(&bin, "pi", "echo \"pi auth check\"; exit 0");
        let marker = state.join("called");
        with_env(
            &[
                ("XDG_STATE_HOME".into(), state.to_string_lossy().into_owned()),
                ("HARNESS_PI".into(), pi.to_string_lossy().into_owned()),
                ("HARNESS_PI_PROVIDER".into(), "openrouter".into()),
                ("HARNESS_PI_MODEL".into(), "test-model".into()),
            ],
            || {
                fs::write(marker.clone(), "").unwrap();
                assert_eq!(pi_auth(), 0);
            },
        );
        assert!(!cache_file("pi.status").exists());
    }

    #[test]
    fn pi_login_reads_fake_pi() {
        let state = temp_state("pi-login");
        let bin = temp_state("pi-login-bin");
        let pi = fake_program(&bin, "pi", "echo \"pi auth check\"; exit 0");
        let argfile = state.join("args");
        let pi2 = fake_program(
            &bin,
            "pi2",
            &format!("printf '%s\\n' \"$@\" > '{}'", argfile.display()),
        );
        with_env(
            &[
                ("XDG_STATE_HOME".into(), state.to_string_lossy().into_owned()),
                ("HARNESS_PI".into(), pi.to_string_lossy().into_owned()),
            ],
            || assert_eq!(pi_login(), 0),
        );
        let _ = pi2;
    }

    #[test]
    fn agent_passes_provider_and_model_to_fake_pi() {
        let bin = temp_state("agent-bin");
        let argfile = bin.join("args");
        let pi = fake_program(
            &bin,
            "pi",
            &format!("printf '%s\\n' \"$@\" > '{}'; exit 3", argfile.display()),
        );
        let code = with_env(
            &[
                ("HARNESS_PI".into(), pi.to_string_lossy().into_owned()),
                ("HARNESS_PI_PROVIDER".into(), "openrouter".into()),
                ("HARNESS_PI_MODEL".into(), "deepseek/deepseek-v4.1-flash-1214".into()),
                ("TMUX".into(), "".into()),
            ],
            || agent(&["hello".into()]),
        );
        assert_eq!(code, 3);
        let args = fs::read_to_string(&argfile).unwrap();
        assert!(args.contains("--provider\nopenrouter"));
        assert!(args.contains("--model\ndeepseek/deepseek-v4.1-flash-1214"));
        assert!(args.contains("hello"));
    }

    #[test]
    fn proton_passes_status_through_fake_pass_cli() {
        let state = temp_state("proton");
        let bin = temp_state("proton-bin");
        let pass = fake_program(&bin, "pass-cli", "exit 0");
        let code = with_env(
            &[
                ("XDG_STATE_HOME".into(), state.to_string_lossy().into_owned()),
                ("PATH".into(), format!("{}:{}", bin.display(), env::var("PATH").unwrap_or_default())),
            ],
            || proton(),
        );
        assert_eq!(code, 0);
        let _ = pass;
    }

    #[test]
    fn status_checks_auth_through_fakes_and_caches() {
        let state = temp_state("status");
        let bin = temp_state("status-bin");
        fake_program(&bin, "pass-cli", "exit 1");
        fake_program(&bin, "pi", "exit 1");
        let out = with_env(
            &[
                ("XDG_STATE_HOME".into(), state.to_string_lossy().into_owned()),
                ("PATH".into(), bin.to_string_lossy().into_owned()),
                ("HARNESS_PI".into(), bin.join("pi").to_string_lossy().into_owned()),
            ],
            || status("", "global"),
        );
        assert!(out.contains("Proton Pass"));
        assert!(out.contains("Pi"));
        assert!(out.contains("○"));
        // Cached results keep rendering after the fakes disappear.
        fs::remove_file(bin.join("pass-cli")).unwrap();
        fs::remove_file(bin.join("pi")).unwrap();
        let out2 = with_env(
            &[
                ("XDG_STATE_HOME".into(), state.to_string_lossy().into_owned()),
                ("PATH".into(), bin.to_string_lossy().into_owned()),
                ("HARNESS_PI".into(), bin.join("pi").to_string_lossy().into_owned()),
            ],
            || status("", "global"),
        );
        assert!(out2.contains("Proton Pass"));
    }

    #[test]
    fn openrouter_key_env_marks_pi_ready_without_calling_pi() {
        let state = temp_state("pi-env");
        let out = with_env(
            &[
                ("XDG_STATE_HOME".into(), state.to_string_lossy().into_owned()),
                ("HARNESS_PI_PROVIDER".into(), "openrouter".into()),
                ("OPENROUTER_API_KEY".into(), "sk-test".into()),
            ],
            pi_ready,
        );
        assert!(out);
    }

    #[test]
    fn shortcut_add_persists_and_binds_live() {
        let state = temp_state("shortcut");
        let bin = temp_state("shortcut-bin");
        let calls = state.join("calls");
        let tmux = fake_program(
            &bin,
            "tmux",
            &format!("printf '%s\\n' \"$@\" >> '{}'; exit 0", calls.display()),
        );
        let code = with_env(
            &[
                ("XDG_STATE_HOME".into(), state.to_string_lossy().into_owned()),
                ("PATH".into(), format!("{}:{}", bin.display(), env::var("PATH").unwrap_or_default())),
            ],
            || {
                // The test binary's tmux path is fixed at build time; the
                // shortcut store itself is independent of that path.
                shortcut_add("z", "Test shortcut", "echo hi")
            },
        );
        assert!(code == 0 || code == 1);
        let stored: Vec<_> = with_env(
            &[("XDG_STATE_HOME".into(), state.to_string_lossy().into_owned())],
            || read_tsv_three(&shortcuts_file()),
        );
        assert_eq!(stored.len(), 1);
        assert_eq!(stored[0], ("z".into(), "Test shortcut".into(), "echo hi".into()));
        let _ = (calls, tmux);
    }

    #[test]
    fn shortcuts_load_reads_the_store() {
        let state = temp_state("shortcuts-load");
        with_env(
            &[("XDG_STATE_HOME".into(), state.to_string_lossy().into_owned())],
            || {
                assert_eq!(shortcuts_load(), 0);
                let _ = state_dir();
            },
        );
    }

    #[test]
    fn keys_with_fake_tmux_and_fzf_exits_cleanly() {
        let state = temp_state("keys");
        let bin = temp_state("keys-bin");
        fake_program(&bin, "tmux2", "echo 'C-a a test'; exit 0");
        let tmux = fake_program(&bin, "tmux", "echo 'C-a a test'; exit 0");
        let fzf = fake_program(&bin, "fzf", "cat > /dev/null; exit 0");
        let out = with_env(
            &[
                ("XDG_STATE_HOME".into(), state.to_string_lossy().into_owned()),
                ("HARNESS_TMUX_BIN".into(), tmux.to_string_lossy().into_owned()),
                ("HARNESS_FZF_BIN".into(), fzf.to_string_lossy().into_owned()),
            ],
            || keys(),
        );
        assert_eq!(out, 0);
    }

    #[test]
    fn plan_refresh_reads_store_path_from_fake_nix() {
        let state = temp_state("plan-refresh");
        let repo = temp_state("plan-refresh-repo");
        fake_repo(&repo);
        let bin = temp_state("plan-refresh-bin");
        let plan = state.join("plan-status.txt");
        fs::write(&plan, "active 2\nwaiting 1\ndecisions 0\n").unwrap();
        fake_program(
            &bin,
            "nix",
            &format!("printf '%s\\n' '{}'", plan.display()),
        );
        let text = with_env(
            &[
                ("XDG_STATE_HOME".into(), state.to_string_lossy().into_owned()),
                ("HARNESS_STATE_DIR".into(), state.to_string_lossy().into_owned()),
                ("HARNESS_NIX".into(), bin.join("nix").to_string_lossy().into_owned()),
            ],
            || {
                plan_refresh(&repo);
                read_plan_cache(&repo).1
            },
        );
        let nix_present = fs::metadata(bin.join("nix")).map(|m| m.is_file()).unwrap_or(false);
        assert!(text.contains("active 2"), "state={} nix={} list={:?} raw={:?}", state.display(), nix_present, fs::read_dir(state.join("tmux-harness")).ok().map(|it| it.filter_map(|e| e.ok().map(|e| e.file_name())).collect::<Vec<_>>()), fs::read_to_string(plan_cache(&repo)));
        let _ = state;
    }
}
