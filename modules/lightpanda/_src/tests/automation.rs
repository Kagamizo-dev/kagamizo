//! End-to-end tests against a loopback page served by the test itself.
//!
//! These run under `checks.lightpanda`: the Nix build pins Lightpanda and bakes
//! its path into the crate as the default binary. Nothing here reaches the
//! public network; the host allowlist is what proves the wrapper's boundary.

use std::io::{Read, Write};
use std::net::TcpListener;
use std::thread;

use sandbox_browser::{fetch, lightpanda_bin, run_flow};

const PAGE: &str = r#"<!doctype html>
<html><head><title>LP Test</title></head><body>
<h1 id="h">Hello LP</h1>
<button id="b" onclick="document.getElementById('h').textContent='Clicked!'">Click me</button>
<form action="/submitted" method="get"><input name="q" id="q" /><button type="submit">Go</button></form>
</body></html>
"#;

fn serve() -> u16 {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    thread::spawn(move || {
        for stream in listener.incoming() {
            let mut stream = match stream {
                Ok(s) => s,
                Err(_) => break,
            };
            let mut buf = [0u8; 8192];
            let n = stream.read(&mut buf).unwrap_or(0);
            let req = String::from_utf8_lossy(&buf[..n]);
            let path = req
                .lines()
                .next()
                .and_then(|line| line.split_whitespace().nth(1))
                .unwrap_or("/");
            let (status, body) = if path.starts_with("/robots.txt") {
                ("200 OK", "User-agent: *\nAllow: /\n")
            } else if path.starts_with("/submitted") {
                (
                    "200 OK",
                    "<!doctype html><html><head><title>Submitted</title></head><body><h1 id=\"result\">q=hello</h1></body></html>",
                )
            } else {
                ("200 OK", PAGE)
            };
            let response = format!(
                "HTTP/1.1 {status}\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            );
            let _ = stream.write_all(response.as_bytes());
            let _ = stream.flush();
        }
    });
    port
}

#[test]
fn drives_a_loopback_page_through_the_mcp_tools() {
    let port = serve();
    let flow = format!(
        "host 127.0.0.1\n\
         goto http://127.0.0.1:{port}/\n\
         tree\n\
         click #b\n\
         evaluate document.getElementById('h').textContent\n\
         fill #q hello\n\
         press Enter\n\
         get-url\n\
         tree\n"
    );
    let outcomes = run_flow(&flow, &lightpanda_bin()).unwrap();
    let joined = outcomes
        .iter()
        .map(|o| format!("{} => {}", o.step, o.output))
        .collect::<Vec<_>>()
        .join("\n");
    assert!(joined.contains("Hello LP"), "{joined}");
    assert!(joined.contains("Clicked!"), "{joined}");
    assert!(joined.contains("/submitted?q=hello"), "{joined}");
    assert!(joined.contains("q=hello"), "{joined}");
    assert_eq!(outcomes.len(), 8);
}

#[test]
fn fetch_obeys_the_host_allowlist_and_dumps_markdown() {
    let port = serve();
    let url = format!("http://127.0.0.1:{port}/");
    let page = fetch(
        &lightpanda_bin(),
        &url,
        &["127.0.0.1".to_string()],
        "markdown",
    )
    .unwrap();
    assert_eq!(page.status, 200);
    assert_eq!(page.title, "LP Test");
    assert!(page.content.contains("Hello LP"), "{}", page.content);

    let denied = fetch(
        &lightpanda_bin(),
        &url,
        &["example.com".to_string()],
        "markdown",
    )
    .unwrap_err();
    assert!(denied.contains("not in the flow's hosts"), "{denied}");
}

#[test]
fn a_flow_cannot_leave_its_declared_hosts() {
    let bad = "host example.com\n\
               goto https://example.com/\n\
               unknown-step\n";
    assert!(run_flow(bad, &lightpanda_bin()).is_err());
    let outside = "host example.com\n\
                   goto https://evil.example/\n";
    let err = run_flow(outside, &lightpanda_bin()).unwrap_err();
    assert!(err.contains("not in the flow's hosts"), "{err}");
}
