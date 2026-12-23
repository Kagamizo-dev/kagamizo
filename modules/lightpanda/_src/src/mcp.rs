//! A tiny MCP client over stdio, enough to drive Lightpanda's own server.
//!
//! Lightpanda exposes its browser actions as MCP tools; this wrapper launches
//! `lightpanda mcp` with the sandbox flags and sends one JSON-RPC `tools/call`
//! per line. Keeping the client here means no dependency tree and no network
//! library in our process: the engine talks HTTP, and we only speak to its
//! stdin/stdout.

use std::io::{BufRead, BufReader, Write};
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};

use crate::apply_policy_flags;
use crate::json::{quote, Json};
use crate::policy::Policy;

pub struct Client {
    child: Child,
    stdin: ChildStdin,
    stdout: BufReader<ChildStdout>,
    next_id: u64,
    pub policy: Policy,
}

impl Client {
    pub fn start(bin: &str, policy: Policy) -> Result<Self, String> {
        let mut cmd = Command::new(bin);
        cmd.arg("mcp").arg("--log-level").arg("error");
        apply_policy_flags(&mut cmd, &policy);
        cmd.stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null());
        let mut child = cmd
            .spawn()
            .map_err(|e| format!("cannot start {bin} mcp: {e}"))?;
        let stdin = child
            .stdin
            .take()
            .ok_or_else(|| "lightpanda mcp has no stdin".to_string())?;
        let stdout = child
            .stdout
            .take()
            .ok_or_else(|| "lightpanda mcp has no stdout".to_string())?;
        Ok(Client {
            child,
            stdin,
            stdout: BufReader::new(stdout),
            next_id: 1,
            policy,
        })
    }

    /// Call one MCP tool and return its first text block. An MCP `isError`
    /// result becomes an Err carrying the server's words.
    pub fn call(&mut self, tool: &str, args: &[(&str, &str)]) -> Result<String, String> {
        let id = self.next_id;
        self.next_id += 1;
        let arguments = args
            .iter()
            .map(|(k, v)| format!("{}:{}", quote(k), quote(v)))
            .collect::<Vec<_>>()
            .join(",");
        let request = format!(
            "{{\"jsonrpc\":\"2.0\",\"id\":{id},\"method\":\"tools/call\",\"params\":{{\"name\":{},\"arguments\":{{{arguments}}}}}}}",
            quote(tool)
        );
        writeln!(self.stdin, "{request}")
            .map_err(|e| format!("cannot write to lightpanda mcp: {e}"))?;
        self.stdin
            .flush()
            .map_err(|e| format!("cannot flush lightpanda mcp: {e}"))?;

        let mut line = String::new();
        loop {
            line.clear();
            let n = self
                .stdout
                .read_line(&mut line)
                .map_err(|e| format!("cannot read from lightpanda mcp: {e}"))?;
            if n == 0 {
                return Err(format!("lightpanda mcp closed before answering {tool}"));
            }
            let text = line.trim();
            if text.is_empty() {
                continue;
            }
            let value = Json::parse(text)
                .map_err(|e| format!("lightpanda mcp sent non-JSON: {e}: {text}"))?;
            if value.get("id").and_then(|j| j.as_f64()) != Some(id as f64) {
                continue;
            }
            if let Some(err) = value.get("error") {
                return Err(format!("MCP error from {tool}: {err:?}"));
            }
            let result = value
                .get("result")
                .ok_or_else(|| format!("MCP answer to {tool} has no result"))?;
            let is_error = result
                .get("isError")
                .and_then(|j| j.as_bool())
                .unwrap_or(false);
            let content = result
                .get("content")
                .and_then(|c| c.idx(0))
                .and_then(|c| c.get("text"))
                .and_then(|t| t.as_str())
                .unwrap_or("");
            if is_error {
                return Err(content.to_string());
            }
            return Ok(content.to_string());
        }
    }

    pub fn close(mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

impl Drop for Client {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}
