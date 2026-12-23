//! The sandbox policy: which hosts a flow may visit, and the typed flow
//! language the Rust wrapper executes against Lightpanda's MCP server.
//!
//! The wrapper never lets a flow name an arbitrary URL: every navigation is
//! checked against the flow's declared host patterns, HTTP(S) only, and the
//! current page URL is checked again after any step that can navigate. The
//! engine is also started with private networks blocked, with loopback opened
//! only when the flow itself declares a loopback host.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Policy {
    pub hosts: Vec<String>,
    pub block_private: bool,
}

impl Policy {
    pub fn new(hosts: &[String], block_private: bool) -> Result<Self, String> {
        if hosts.is_empty() {
            return Err("a flow needs at least one host pattern".into());
        }
        let mut clean = Vec::new();
        for h in hosts {
            let h = h.trim().to_ascii_lowercase();
            if !valid_host_pattern(&h) {
                return Err(format!("bad host pattern {h:?}"));
            }
            if !clean.contains(&h) {
                clean.push(h);
            }
        }
        Ok(Policy {
            hosts: clean,
            block_private,
        })
    }

    pub fn allows_host(&self, host: &str) -> bool {
        let host = host.trim_matches(['[', ']']).to_ascii_lowercase();
        self.hosts.iter().any(|p| host_matches(p, &host))
    }

    /// Parse a URL, require http(s), and require its host to be allowed.
    pub fn check_url(&self, url: &str) -> Result<String, String> {
        let (scheme, host) = url_parts(url)?;
        if scheme != "http" && scheme != "https" {
            return Err(format!("only http and https are allowed, not {scheme:?}"));
        }
        if !self.allows_host(&host) {
            return Err(format!(
                "host {host:?} is not in the flow's hosts ({})",
                self.hosts.join(", ")
            ));
        }
        if self.block_private && is_private_literal(&host) && !is_loopback_host(&host) {
            return Err(format!("host {host:?} is a private literal"));
        }
        Ok(host)
    }

    /// Whether the flow explicitly permits a loopback host, in which case the
    /// engine gets a narrow CIDR exception for that loopback address.
    pub fn loopback_allowed(&self) -> bool {
        self.hosts.iter().any(|p| {
            host_matches(p, "127.0.0.1")
                || host_matches(p, "localhost")
                || host_matches(p, "::1")
        })
    }
}

fn valid_host_pattern(h: &str) -> bool {
    let h = h.strip_prefix("*.").unwrap_or(h);
    !h.is_empty()
        && h.chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '.')
        && !h.starts_with('.')
        && !h.ends_with('.')
        && !h.contains("..")
}

/// `*.example.com` matches subdomains of example.com, not example.com itself;
/// an exact pattern matches only itself. This mirrors the repository's
/// environment allowlist.
pub fn host_matches(pattern: &str, host: &str) -> bool {
    let pattern = pattern.to_ascii_lowercase();
    let host = host.to_ascii_lowercase();
    if let Some(suffix) = pattern.strip_prefix("*.") {
        host.ends_with(suffix)
            && host.len() > suffix.len()
            && host.as_bytes()[host.len() - suffix.len() - 1] == b'.'
    } else {
        host == pattern
    }
}

/// Extract (lowercase scheme, lowercase host without port) from a URL.
pub fn url_parts(url: &str) -> Result<(String, String), String> {
    let Some(idx) = url.find("://") else {
        return Err(format!("not an absolute URL: {url:?}"));
    };
    let scheme = url[..idx].to_ascii_lowercase();
    let rest = &url[idx + 3..];
    let end = rest
        .find(|c| c == '/' || c == '?' || c == '#')
        .unwrap_or(rest.len());
    let authority = &rest[..end];
    if authority.is_empty() {
        return Err(format!("URL has no host: {url:?}"));
    }
    if authority.contains('@') {
        return Err(format!("credentials in a URL are refused: {url:?}"));
    }
    let host = if authority.starts_with('[') {
        let close = authority
            .find(']')
            .ok_or_else(|| format!("bad IPv6 host in {url:?}"))?;
        authority[1..close].to_ascii_lowercase()
    } else {
        authority
            .split(':')
            .next()
            .unwrap_or("")
            .to_ascii_lowercase()
    };
    if host.is_empty() {
        return Err(format!("URL has no host: {url:?}"));
    }
    Ok((scheme, host))
}

fn is_loopback_host(host: &str) -> bool {
    host == "localhost"
        || host.ends_with(".localhost")
        || host == "127.0.0.1"
        || host == "::1"
        || host == "0:0:0:0:0:0:0:1"
}

fn is_private_literal(host: &str) -> bool {
    if is_loopback_host(host) {
        return true;
    }
    if host == "::" || host.starts_with("fc") || host.starts_with("fd") || host.starts_with("fe80")
    {
        if host.contains(':') {
            return true;
        }
    }
    let parts: Vec<&str> = host.split('.').collect();
    if parts.len() != 4 || parts.iter().any(|p| p.parse::<u8>().is_err()) {
        return false;
    }
    let octets: Vec<u8> = parts.iter().map(|p| p.parse::<u8>().unwrap()).collect();
    octets[0] == 10
        || (octets[0] == 172 && (16..=31).contains(&octets[1]))
        || (octets[0] == 192 && octets[1] == 168)
        || (octets[0] == 169 && octets[1] == 254)
        || octets[0] == 0
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Step {
    Goto(String),
    Click(String),
    Fill(String, String),
    Press(String),
    Tree,
    Markdown,
    Html,
    Links,
    StructuredData,
    Evaluate(String),
    WaitForSelector(String),
    WaitForScript(String),
    GetUrl,
}

impl Step {
    pub fn label(&self) -> String {
        match self {
            Step::Goto(u) => format!("goto {u}"),
            Step::Click(s) => format!("click {s}"),
            Step::Fill(s, _) => format!("fill {s}"),
            Step::Press(k) => format!("press {k}"),
            Step::Tree => "tree".into(),
            Step::Markdown => "markdown".into(),
            Step::Html => "html".into(),
            Step::Links => "links".into(),
            Step::StructuredData => "structured-data".into(),
            Step::Evaluate(e) => format!("evaluate {e}"),
            Step::WaitForSelector(s) => format!("wait-for {s}"),
            Step::WaitForScript(s) => format!("wait-script {s}"),
            Step::GetUrl => "get-url".into(),
        }
    }

    fn can_navigate(&self) -> bool {
        matches!(self, Step::Goto(_) | Step::Click(_) | Step::Press(_))
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Flow {
    pub hosts: Vec<String>,
    pub steps: Vec<Step>,
}

impl Flow {
    pub fn policy(&self, block_private: bool) -> Result<Policy, String> {
        Policy::new(&self.hosts, block_private)
    }

    /// A short summary of the flow, for the CLI and for tests.
    pub fn summary(&self) -> String {
        format!(
            "{} steps on {}",
            self.steps.len(),
            self.hosts.join(", ")
        )
    }
}

/// Parse the line-oriented flow language:
///
///   host example.com            (one or more, before the first step)
///   goto https://example.com/
///   tree | markdown | html | links | structured-data | get-url
///   click #selector
///   fill #selector value with spaces
///   press Enter
///   evaluate document.title
///   wait-for #selector
///   wait-script document.readyState === "complete"
///
/// Blank lines and lines starting with `#` are ignored. Unknown verbs, a step
/// before a host, and a URL outside the declared hosts all fail here.
pub fn parse_flow(text: &str) -> Result<Flow, String> {
    let mut hosts: Vec<String> = Vec::new();
    let mut steps: Vec<Step> = Vec::new();
    for (n, raw) in text.lines().enumerate() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let (verb, rest) = match line.find(char::is_whitespace) {
            Some(i) => (&line[..i], line[i..].trim()),
            None => (line, ""),
        };
        if verb == "host" {
            if !steps.is_empty() {
                return Err(format!("line {}: host must come before steps", n + 1));
            }
            if rest.is_empty() || rest.contains(char::is_whitespace) {
                return Err(format!("line {}: host takes one pattern", n + 1));
            }
            hosts.push(rest.to_ascii_lowercase());
            continue;
        }
        if hosts.is_empty() {
            return Err(format!("line {}: step before any host", n + 1));
        }
        let need = |what: &str| -> Result<String, String> {
            if rest.is_empty() {
                Err(format!("line {}: {what} needs an argument", n + 1))
            } else {
                Ok(rest.to_string())
            }
        };
        let no_arg = || -> Result<(), String> {
            if rest.is_empty() {
                Ok(())
            } else {
                Err(format!("line {}: {verb} takes no argument", n + 1))
            }
        };
        let step = match verb {
            "goto" => Step::Goto(need("goto")?),
            "click" => Step::Click(need("click")?),
            "fill" => {
                let arg = need("fill")?;
                let Some(i) = arg.find(char::is_whitespace) else {
                    return Err(format!(
                        "line {}: fill takes a selector and a value",
                        n + 1
                    ));
                };
                let sel = arg[..i].to_string();
                let val = arg[i..].trim_start().to_string();
                if sel.is_empty() || val.is_empty() {
                    return Err(format!(
                        "line {}: fill takes a selector and a value",
                        n + 1
                    ));
                }
                Step::Fill(sel, val)
            }
            "press" => Step::Press(need("press")?),
            "tree" => {
                no_arg()?;
                Step::Tree
            }
            "markdown" => {
                no_arg()?;
                Step::Markdown
            }
            "html" => {
                no_arg()?;
                Step::Html
            }
            "links" => {
                no_arg()?;
                Step::Links
            }
            "structured-data" => {
                no_arg()?;
                Step::StructuredData
            }
            "evaluate" => Step::Evaluate(need("evaluate")?),
            "wait-for" => Step::WaitForSelector(need("wait-for")?),
            "wait-script" => Step::WaitForScript(need("wait-script")?),
            "get-url" => {
                no_arg()?;
                Step::GetUrl
            }
            other => {
                return Err(format!(
                    "line {}: unknown step {other:?}",
                    n + 1
                ))
            }
        };
        steps.push(step);
    }
    if hosts.is_empty() {
        return Err("a flow needs at least one host".into());
    }
    if steps.is_empty() {
        return Err("a flow needs at least one step".into());
    }
    if !matches!(steps.first(), Some(Step::Goto(_))) {
        return Err("a flow must start with goto".into());
    }
    let policy = Policy::new(&hosts, true)?;
    for (i, step) in steps.iter().enumerate() {
        if let Step::Goto(url) = step {
            policy
                .check_url(url)
                .map_err(|e| format!("step {}: {e}", i + 1))?;
        }
    }
    Ok(Flow { hosts, steps })
}

/// Whether a step may have changed the page URL and so needs the post-step
/// host check.
pub fn may_navigate(step: &Step) -> bool {
    step.can_navigate()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hosts(xs: &[&str]) -> Vec<String> {
        xs.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn exact_and_wildcard_hosts() {
        assert!(host_matches("example.com", "example.com"));
        assert!(host_matches("*.example.com", "www.example.com"));
        assert!(host_matches("*.example.com", "a.b.example.com"));
        assert!(!host_matches("*.example.com", "example.com"));
        assert!(!host_matches("example.com", "www.example.com"));
        assert!(!host_matches("*.example.com", "notexample.com"));
    }

    #[test]
    fn only_http_and_https_urls_are_allowed() {
        let p = Policy::new(&hosts(&["example.com"]), true).unwrap();
        assert!(p.check_url("https://example.com/x").is_ok());
        assert!(p.check_url("http://example.com/x").is_ok());
        assert!(p.check_url("javascript:alert(1)").is_err());
        assert!(p.check_url("file:///etc/passwd").is_err());
        assert!(p.check_url("data:text/html,hi").is_err());
        assert!(p.check_url("https://evil.example/x").is_err());
    }

    #[test]
    fn private_literals_are_refused_unless_explicitly_allowed() {
        let p = Policy::new(&hosts(&["internal.example"]), true).unwrap();
        assert!(p.check_url("http://10.0.0.1/").is_err());
        assert!(p.check_url("http://192.168.1.5/").is_err());
        let p = Policy::new(&hosts(&["127.0.0.1"]), true).unwrap();
        assert!(p.check_url("http://127.0.0.1:8080/x").is_ok());
        assert!(p.loopback_allowed());
    }

    #[test]
    fn parses_a_typed_flow_and_refuses_bad_ones() {
        let f = parse_flow(
            "host example.com\n\
             goto https://example.com/\n\
             wait-for #b\n\
             click #b\n\
             fill #q hello world\n\
             press Enter\n\
             evaluate document.title\n",
        )
        .unwrap();
        assert_eq!(f.steps.len(), 6);
        assert_eq!(
            f.steps[3],
            Step::Fill("#q".into(), "hello world".into())
        );
        assert!(parse_flow("goto https://example.com/\n").is_err());
        assert!(parse_flow("host example.com\nclick #b\n").is_err());
        assert!(parse_flow("host example.com\ngoto https://evil.com/\n").is_err());
        assert!(parse_flow("host example.com\ngoto https://example.com/\nnope\n").is_err());
        assert!(parse_flow("host example.com\ngoto https://example.com/\nfill #q\n").is_err());
    }

    #[test]
    fn credentials_and_ports_are_parsed() {
        assert_eq!(
            url_parts("https://Example.COM:8443/a?b").unwrap(),
            ("https".into(), "example.com".into())
        );
        assert!(url_parts("https://user:pass@example.com/").is_err());
        assert_eq!(
            url_parts("http://[::1]:9222/").unwrap(),
            ("http".into(), "::1".into())
        );
    }
}
