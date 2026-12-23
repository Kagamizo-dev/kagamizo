//! sandbox-browser — a typed, host-bounded wrapper around Lightpanda.
//!
//! Lightpanda is a headless browser built for agents: a separate process with
//! its own profile, CDP/BiDi and MCP servers, and optional session isolation.
//! This crate does not reimplement the browser. It supplies the boundary the
//! repository's modules are held to:
//!
//!   policy  the host allowlist, private-network rule and typed flow language
//!   json    a reader/writer small enough to keep the crate dependency-free
//!   mcp     a stdio JSON-RPC client for `lightpanda mcp`
//!
//! `fetch` runs one bounded page fetch through Lightpanda's own `fetch`
//! command; `run_flow` drives the MCP tool surface (goto, tree, click, fill,
//! press, evaluate, markdown, ...) and re-checks the page host after every
//! step that can navigate.

pub mod json;
pub mod mcp;
pub mod policy;

use std::process::Command;

use json::Json;
use mcp::Client;
use policy::{Flow, Policy, Step};

/// The Lightpanda binary pinned by Nix, else whatever PATH has so local
/// `cargo test` works outside a module build.
pub fn lightpanda_bin() -> String {
    option_env!("SANDBOX_LIGHTPANDA")
        .unwrap_or("lightpanda")
        .to_string()
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Outcome {
    pub step: String,
    pub output: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Fetched {
    pub url: String,
    pub status: u16,
    pub title: String,
    pub content: String,
}

/// Build the common sandbox flags for direct fetch invocations. Kept in one
/// place so the CLI fetch and the MCP server cannot drift apart on the policy.
pub fn apply_policy_flags(cmd: &mut Command, policy: &Policy) {
    cmd.arg("--obey-robots")
        .arg("--block-private-networks")
        .arg("--http-timeout")
        .arg("15000")
        .arg("--http-max-response-size")
        .arg("4194304");
    if policy.loopback_allowed() {
        cmd.arg("--block-cidrs").arg("-127.0.0.1/32");
        if policy.allows_host("::1") {
            cmd.arg("--block-cidrs").arg("-::1/128");
        }
    }
}

/// Run a typed flow against the MCP server. Every navigation is checked
/// before it is sent and the resulting URL is checked afterwards, so a
/// redirect or script-driven navigation cannot leave the declared hosts.
pub fn run_flow(text: &str, bin: &str) -> Result<Vec<Outcome>, String> {
    let flow: Flow = policy::parse_flow(text)?;
    let policy = flow.policy(true)?;
    let mut client = Client::start(bin, policy.clone())?;
    let mut outcomes = Vec::new();
    for (i, step) in flow.steps.iter().enumerate() {
        let label = format!("{}: {}", i + 1, step.label());
        let output = match step {
            Step::Goto(url) => {
                policy.check_url(url)?;
                let r = client.call("goto", &[("url", url)])?;
                stay(&mut client, &policy)?;
                r
            }
            Step::Click(selector) => {
                let r = client.call("click", &[("selector", selector)])?;
                stay(&mut client, &policy)?;
                r
            }
            Step::Fill(selector, value) => client.call(
                "fill",
                &[("selector", selector), ("value", value)],
            )?,
            Step::Press(key) => {
                let r = client.call("press", &[("key", key)])?;
                stay(&mut client, &policy)?;
                r
            }
            Step::Tree => client.call("tree", &[])?,
            Step::Markdown => client.call("markdown", &[])?,
            Step::Html => client.call("html", &[])?,
            Step::Links => client.call("links", &[])?,
            Step::StructuredData => client.call("structuredData", &[])?,
            Step::Evaluate(script) => client.call("evaluate", &[("script", script)])?,
            Step::WaitForSelector(selector) => {
                client.call("waitForSelector", &[("selector", selector)])?
            }
            Step::WaitForScript(script) => client.call("waitForScript", &[("script", script)])?,
            Step::GetUrl => client.call("getUrl", &[])?,
        };
        outcomes.push(Outcome { step: label, output });
    }
    client.close();
    Ok(outcomes)
}

fn stay(client: &mut Client, policy: &Policy) -> Result<(), String> {
    let current = client.call("getUrl", &[])?;
    let url = current.trim();
    if url.is_empty() {
        return Err("the browser reported no current URL".into());
    }
    policy
        .check_url(url)
        .map_err(|e| format!("the flow left its declared hosts at {url:?}: {e}"))?;
    Ok(())
}

/// Fetch one URL through Lightpanda's direct fetch command, under the same
/// host and private-network policy as a flow.
pub fn fetch(
    bin: &str,
    url: &str,
    hosts: &[String],
    dump: &str,
) -> Result<Fetched, String> {
    let policy = Policy::new(hosts, true)?;
    policy.check_url(url)?;
    let mut cmd = Command::new(bin);
    cmd.arg("fetch");
    apply_policy_flags(&mut cmd, &policy);
    cmd.arg("--json").arg("--dump").arg(dump).arg(url);
    let output = cmd
        .output()
        .map_err(|e| format!("cannot run {bin} fetch: {e}"))?;
    let stdout = String::from_utf8_lossy(&output.stdout);
    let line = stdout
        .lines()
        .find(|l| l.trim_start().starts_with('{'))
        .ok_or_else(|| {
            let stderr = String::from_utf8_lossy(&output.stderr);
            format!("lightpanda fetch printed no JSON: {stdout}{stderr}")
        })?;
    let value = Json::parse(line.trim())
        .map_err(|e| format!("lightpanda fetch JSON: {e}"))?;
    if let Some(error) = value.get("error").and_then(|e| e.as_str()) {
        if !error.is_empty() {
            return Err(format!("fetch failed on {url}: {error}"));
        }
    }
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(format!(
            "lightpanda fetch exited {}: {stderr}",
            output.status
        ));
    }
    Ok(Fetched {
        url: value
            .get("url")
            .and_then(|v| v.as_str())
            .unwrap_or(url)
            .to_string(),
        status: value
            .get("http_status")
            .and_then(|v| v.as_f64())
            .unwrap_or(0.0) as u16,
        title: value
            .get("title")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string(),
        content: value
            .get("content")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string(),
    })
}
