//! The `sandbox-browser` command line: typed arguments only, no shell.
//!
//!   sandbox-browser fetch <url> [--dump markdown|html|semantic_tree_text|structured_data]
//!                              [--host PATTERN]...
//!   sandbox-browser run <flow.txt | ->
//!   sandbox-browser check <flow.txt | ->
//!
//! `fetch` is one bounded page load; `run` drives the MCP tool surface with a
//! line-oriented flow; `check` parses a flow without starting a browser.

use std::io::Read;

use sandbox_browser::{fetch, lightpanda_bin, policy, run_flow};

const USAGE: &str = "\
sandbox-browser — a host-bounded Lightpanda browser

  sandbox-browser fetch <url> [--dump markdown|html|semantic_tree_text|structured_data]
                             [--host PATTERN]... [--lightpanda PATH]
  sandbox-browser run <flow.txt | -> [--lightpanda PATH]
  sandbox-browser check <flow.txt | ->

A fetch must name at least one --host it is allowed to visit. A flow declares
its hosts with `host <pattern>` lines before its first step; see
modules/lightpanda/_src/src/policy.rs for the typed step list.";

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let code = match args.first().map(String::as_str) {
        Some("fetch") => cmd_fetch(&args[1..]),
        Some("run") => cmd_run(&args[1..]),
        Some("check") => cmd_check(&args[1..]),
        Some("-h" | "--help") => {
            println!("{USAGE}");
            0
        }
        Some(other) => {
            eprintln!("unknown command {other:?}\n\n{USAGE}");
            2
        }
        None => {
            println!("{USAGE}");
            2
        }
    };
    std::process::exit(code);
}

fn cmd_fetch(args: &[String]) -> i32 {
    let mut url: Option<String> = None;
    let mut hosts: Vec<String> = Vec::new();
    let mut dump = "markdown".to_string();
    let mut bin = lightpanda_bin();
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--host" => {
                i += 1;
                match args.get(i) {
                    Some(h) => hosts.push(h.clone()),
                    None => return usage("--host needs a pattern"),
                }
            }
            "--dump" => {
                i += 1;
                match args.get(i).map(String::as_str) {
                    Some(
                        d @ ("markdown" | "html" | "semantic_tree_text" | "structured_data"),
                    ) => dump = d.to_string(),
                    Some(other) => {
                        return usage(&format!(
                            "unknown dump mode {other:?}; expected markdown, html, semantic_tree_text or structured_data"
                        ))
                    }
                    None => return usage("--dump needs a mode"),
                }
            }
            "--lightpanda" => {
                i += 1;
                match args.get(i) {
                    Some(p) => bin = p.clone(),
                    None => return usage("--lightpanda needs a path"),
                }
            }
            other if other.starts_with("--") => {
                return usage(&format!("unknown flag {other:?}"));
            }
            other => {
                if url.is_some() {
                    return usage("fetch takes exactly one URL");
                }
                url = Some(other.to_string());
            }
        }
        i += 1;
    }
    let Some(url) = url else {
        return usage("fetch needs a URL");
    };
    if hosts.is_empty() {
        return usage("fetch needs at least one --host pattern");
    }
    match fetch(&bin, &url, &hosts, &dump) {
        Ok(page) => {
            println!("{}", page.content);
            eprintln!(
                "sandbox-browser: {} HTTP {} ({})",
                page.url, page.status, page.title
            );
            0
        }
        Err(e) => {
            eprintln!("sandbox-browser: {e}");
            1
        }
    }
}

fn read_flow(path: &str) -> Result<String, String> {
    if path == "-" {
        let mut text = String::new();
        std::io::stdin()
            .read_to_string(&mut text)
            .map_err(|e| format!("cannot read stdin: {e}"))?;
        Ok(text)
    } else {
        std::fs::read_to_string(path).map_err(|e| format!("cannot read {path}: {e}"))
    }
}

fn cmd_run(args: &[String]) -> i32 {
    let mut path: Option<String> = None;
    let mut bin = lightpanda_bin();
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--lightpanda" => {
                i += 1;
                match args.get(i) {
                    Some(p) => bin = p.clone(),
                    None => return usage("--lightpanda needs a path"),
                }
            }
            other if other.starts_with("--") => {
                return usage(&format!("unknown flag {other:?}"));
            }
            other => {
                if path.is_some() {
                    return usage("run takes exactly one flow path (or -)");
                }
                path = Some(other.to_string());
            }
        }
        i += 1;
    }
    let Some(path) = path else {
        return usage("run needs a flow path (or -)");
    };
    let text = match read_flow(&path) {
        Ok(t) => t,
        Err(e) => {
            eprintln!("sandbox-browser: {e}");
            return 1;
        }
    };
    match run_flow(&text, &bin) {
        Ok(outcomes) => {
            for o in &outcomes {
                println!("== {} ==", o.step);
                println!("{}", o.output);
            }
            eprintln!(
                "sandbox-browser: {} steps done",
                outcomes.len()
            );
            0
        }
        Err(e) => {
            eprintln!("sandbox-browser: {e}");
            1
        }
    }
}

fn cmd_check(args: &[String]) -> i32 {
    let Some(path) = args.first() else {
        return usage("check needs a flow path (or -)");
    };
    if args.len() > 1 {
        return usage("check takes one flow path");
    }
    let text = match read_flow(path) {
        Ok(t) => t,
        Err(e) => {
            eprintln!("sandbox-browser: {e}");
            return 1;
        }
    };
    match policy::parse_flow(&text) {
        Ok(flow) => {
            println!("ok: {}", flow.summary());
            0
        }
        Err(e) => {
            eprintln!("sandbox-browser: {e}");
            1
        }
    }
}

fn usage(message: &str) -> i32 {
    eprintln!("sandbox-browser: {message}\n\n{USAGE}");
    2
}
