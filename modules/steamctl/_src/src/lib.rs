//! `steamctl`: the Steam lifecycle as one typed, agent-friendly CLI
//! (modules/steamctl). Every command is one row of the declared action table
//! (`steamctl.actions` in steamctl.nix): a name, an effect, whether it needs
//! the account's Web API key, and the endpoint it reads. Nix bakes that table
//! in, so the CLI, the governance actions and the Lean model cannot drift.
//!
//! Public store reads (search, app, deals, featured) need no account and no
//! key. Library and player reads need the Web API key and the SteamID, which
//! live in Proton Pass under the `steam` secretspec profile; the binary
//! re-executes itself under `secretspec run` for them, after governance.
//!
//! Transport is curl, pinned by Nix and baked in (CURL). Answers are parsed by
//! the crate's own JSON reader into typed records (./model.rs), so the shape
//! an agent indexes is ours, not Steam's.

pub mod api;
pub mod html;
pub mod json;
pub mod model;

use std::ffi::OsString;
use std::process::{Command, Stdio};

pub const TABLE: &str = env!("STEAMCTL_TABLE");
pub const CURL: &str = env!("STEAMCTL_CURL");
pub const GOVERNANCE: &str = env!("STEAMCTL_GOVERNANCE");
pub const SECRETSPEC: &str = env!("STEAMCTL_SECRETSPEC");
pub const SPEC: &str = env!("STEAMCTL_SPEC");
pub const PROFILE: &str = env!("STEAMCTL_PROFILE");
pub const ACCOUNT: &str = env!("STEAMCTL_ACCOUNT");

/// One declared action, as Nix renders it.
#[derive(Debug, Clone, PartialEq)]
pub struct Action {
    pub name: String,
    pub effect: String,
    pub needs_key: bool,
    pub endpoint: String,
    pub description: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Table {
    pub actions: Vec<Action>,
    pub endpoints: Vec<(String, String)>,
    /// The countries `regions` prices, declared in Nix.
    pub regions: Vec<String>,
}

impl Table {
    pub fn action(&self, name: &str) -> Option<&Action> {
        self.actions.iter().find(|a| a.name == name)
    }

    pub fn endpoint(&self, name: &str) -> Option<&str> {
        self.endpoints.iter().find(|(n, _)| n == name).map(|(_, u)| u.as_str())
    }

    /// The table as JSON, for `steamctl schema`.
    pub fn to_value(&self) -> json::Value {
        use json::*;
        obj(vec![
            (
                "actions",
                Value::Arr(
                    self.actions
                        .iter()
                        .map(|a| {
                            obj(vec![
                                ("name", s(&a.name)),
                                ("effect", s(&a.effect)),
                                ("needsKey", b(a.needs_key)),
                                ("endpoint", s(&a.endpoint)),
                                ("description", s(&a.description)),
                            ])
                        })
                        .collect(),
                ),
            ),
            (
                "endpoints",
                Value::Arr(
                    self.endpoints
                        .iter()
                        .map(|(n, u)| obj(vec![("name", s(n)), ("url", s(u))]))
                        .collect(),
                ),
            ),
        ])
    }
}

pub fn load_table() -> Result<Table, String> {
    let text = std::fs::read_to_string(TABLE).map_err(|e| format!("{TABLE}: {e}"))?;
    let v = json::parse(&text)?;
    let actions = v
        .get("actions")
        .and_then(json::Value::as_arr)
        .ok_or("steamctl table: no actions")?
        .iter()
        .map(|a| Action {
            name: a.get("name").map(json::Value::text).unwrap_or_default(),
            effect: a.get("effect").map(json::Value::text).unwrap_or_default(),
            needs_key: a.get("needsKey").and_then(json::Value::as_bool).unwrap_or(false),
            endpoint: a.get("endpoint").map(json::Value::text).unwrap_or_default(),
            description: a.get("description").map(json::Value::text).unwrap_or_default(),
        })
        .collect();
    let endpoints = v
        .get("endpoints")
        .and_then(json::Value::as_arr)
        .map(|items| {
            items
                .iter()
                .map(|e| {
                    (
                        e.get("name").map(json::Value::text).unwrap_or_default(),
                        e.get("url").map(json::Value::text).unwrap_or_default(),
                    )
                })
                .collect()
        })
        .unwrap_or_default();
    let regions = v
        .get("regions")
        .and_then(json::Value::as_arr)
        .map(|items| items.iter().map(json::Value::text).collect())
        .unwrap_or_default();
    Ok(Table {
        actions,
        endpoints,
        regions,
    })
}

/// Percent-encode a query value: letters, digits and `-_.~` pass; everything
/// else becomes %XX.
pub fn encode(value: &str) -> String {
    let mut out = String::new();
    for byte in value.as_bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => out.push(*byte as char),
            _ => out.push_str(&format!("%{byte:02X}")),
        }
    }
    out
}

/// Fills a declared endpoint template. Every placeholder must be provided.
pub fn fill(template: &str, values: &[(&str, &str)]) -> Result<String, String> {
    let mut url = template.to_owned();
    for (name, value) in values {
        let placeholder = format!("{{{name}}}");
        if !url.contains(&placeholder) {
            return Err(format!("endpoint template has no {{{name}}}"));
        }
        url = url.replace(&placeholder, &encode(value));
    }
    if let Some(start) = url.find('{') {
        let rest = &url[start..];
        if let Some(end) = rest.find('}') {
            return Err(format!("endpoint placeholder {} was not provided", &rest[..=end]));
        }
    }
    Ok(url)
}

/// Runs governance-authorize for the action; a refusal is final.
pub fn authorize(action: &str) -> Result<(), String> {
    let status = Command::new(GOVERNANCE)
        .arg(format!("steam:{action}"))
        .arg(ACCOUNT)
        .status()
        .map_err(|e| format!("{GOVERNANCE}: {e}"))?;
    if status.success() {
        Ok(())
    } else {
        Err(format!("governance refused steam:{action} on {ACCOUNT}"))
    }
}

/// Re-runs this binary under the `steam` secretspec profile, which puts the
/// Web API key and the SteamID in the environment for the child.
pub fn reexec_under_secretspec() -> Result<i32, String> {
    let exe = std::env::current_exe().map_err(|e| format!("current_exe: {e}"))?;
    let args: Vec<OsString> = std::env::args_os().skip(1).collect();
    let provider = std::env::var("PROTON_PASS_KEY_PROVIDER").unwrap_or_else(|_| "fs".into());
    let status = Command::new(SECRETSPEC)
        .args([
            "run",
            "--file",
            SPEC,
            "--profile",
            PROFILE,
            "--reason",
            "steamctl: read the Steam Web API key from Proton Pass",
            "--",
        ])
        .arg(&exe)
        .args(&args)
        .env("STEAMCTL_SECRETS", "1")
        .env("PROTON_PASS_KEY_PROVIDER", provider)
        .stdout(Stdio::inherit())
        .stderr(Stdio::inherit())
        .status()
        .map_err(|e| format!("{SECRETSPEC}: {e}"))?;
    Ok(status.code().unwrap_or(1))
}

/// The account's Web API key, when secretspec provided it.
pub fn web_api_key() -> Option<String> {
    std::env::var("STEAM_WEB_API_KEY").ok().filter(|k| !k.trim().is_empty())
}

/// The account's SteamID64, when secretspec provided it.
pub fn steam_id() -> Option<String> {
    std::env::var("STEAM_ID").ok().filter(|k| !k.trim().is_empty())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encodes_query_values() {
        assert_eq!(encode("hades ii"), "hades%20ii");
        assert_eq!(encode("a&b=c"), "a%26b%3Dc");
    }

    #[test]
    fn fills_endpoints_and_refuses_missing_values() {
        let url = fill("https://x/?q={q}&cc={cc}", &[("q", "hades ii"), ("cc", "us")]).unwrap();
        assert_eq!(url, "https://x/?q=hades%20ii&cc=us");
        assert!(fill("https://x/?q={q}", &[]).is_err());
    }

    #[test]
    fn table_reads_actions_and_endpoints() {
        let t = Table {
            actions: vec![Action {
                name: "search".into(),
                effect: "read".into(),
                needs_key: false,
                endpoint: "storesearch".into(),
                description: "d".into(),
            }],
            endpoints: vec![("storesearch".into(), "https://x/{q}".into())],
            regions: vec!["us".into()],
        };
        assert_eq!(t.action("search").unwrap().endpoint, "storesearch");
        assert_eq!(t.endpoint("storesearch"), Some("https://x/{q}"));
        let v = t.to_value();
        assert_eq!(v.at(&["actions"]).unwrap().as_arr().unwrap().len(), 1);
    }
}
