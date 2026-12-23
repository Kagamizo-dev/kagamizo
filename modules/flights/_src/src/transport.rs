//! Transport and fanout.
//!
//! HTTP is curl, pinned by Nix and baked into the binary as `FLIGHTS_CURL`, the
//! way `../../media-gen` bakes in the ffmpeg it runs. That keeps the crate free
//! of a TLS stack and a dependency tree, and keeps the network a subprocess the
//! tests never touch.
//!
//! Concurrency is one thread per worker over a shared queue rather than an
//! async runtime: a scan is tens of blocking calls, each bounded by curl's own
//! timeout, so the thread that waits on one is the thread that runs the next.

use std::sync::Mutex;

/// The pinned curl, else whatever the PATH has — so `cargo test` works on a
/// machine that has not been built through this module.
pub fn curl_bin() -> String {
    option_env!("FLIGHTS_CURL").unwrap_or("curl").to_string()
}

#[derive(Debug, Clone)]
pub struct Reply {
    pub status: u16,
    pub body: String,
}

const STATUS_MARK: &str = "\n@@STATUS@@";

/// This module's own user agent. Honest rather than disguised: an endpoint that
/// refuses it is an endpoint this module does not use.
pub const UA: &str = "flights/0.1 (+https://github.com/Kagamizo-dev/kagamizo)";

/// The user agent a page expects when it serves a browser. Only the providers
/// that read a page rather than an API use it, and they say so in their own
/// file; nothing here pretends to be a person.
pub const BROWSER_UA: &str = "Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/122.0.0.0 Safari/537.36";

/// GET a URL with query parameters and headers, returning the body and status.
pub fn get(
    url: &str,
    params: &[(&str, String)],
    headers: &[(&str, String)],
    timeout: u64,
    proxy: Option<&str>,
) -> Result<Reply, String> {
    request(url, params, headers, timeout, UA, proxy)
}

/// The same, with a chosen user agent.
pub fn get_ua(
    url: &str,
    params: &[(&str, String)],
    headers: &[(&str, String)],
    timeout: u64,
    ua: &str,
    proxy: Option<&str>,
) -> Result<Reply, String> {
    let r = request(url, params, headers, timeout, ua, proxy)?;
    if (200..300).contains(&r.status) {
        Ok(r)
    } else {
        Err(format!("HTTP {} from {url}", r.status))
    }
}

fn request(
    url: &str,
    params: &[(&str, String)],
    headers: &[(&str, String)],
    timeout: u64,
    ua: &str,
    proxy: Option<&str>,
) -> Result<Reply, String> {
    let mut args: Vec<String> = vec![
        "-sS".into(),
        // Follow redirects: the page providers answer a query with a 302 to the
        // canonical search before serving anything.
        "-L".into(),
        "--max-time".into(),
        timeout.to_string(),
        "-A".into(),
        ua.to_string(),
        "-w".into(),
        format!("{STATUS_MARK}%{{http_code}}"),
        "-G".into(),
        url.into(),
    ];
    for (k, v) in params {
        args.push("--data-urlencode".into());
        args.push(format!("{k}={v}"));
    }
    for (k, v) in headers {
        args.push("-H".into());
        args.push(format!("{k}: {v}"));
    }
    // The vantage's egress, when one is named. A socks5h URL resolves the name
    // at the far end, which is what makes the point of sale actually move.
    if let Some(p) = proxy {
        args.push("--proxy".into());
        args.push(p.to_string());
    }

    let out = std::process::Command::new(curl_bin())
        .args(&args)
        .output()
        .map_err(|e| format!("cannot run {}: {e}", curl_bin()))?;

    let raw = String::from_utf8_lossy(&out.stdout).to_string();
    if !out.status.success() && raw.is_empty() {
        return Err(format!(
            "curl failed: {}",
            String::from_utf8_lossy(&out.stderr).trim()
        ));
    }
    let (body, status) = match raw.rsplit_once(STATUS_MARK) {
        Some((b, s)) => (b.to_string(), s.trim().parse::<u16>().unwrap_or(0)),
        None => (raw, 0),
    };
    // Status 0 means curl never got an answer at all: a proxy that refused, a
    // name that would not resolve, TLS that failed. curl's own words are the
    // only useful thing in that case, so they travel with the error.
    if status == 0 {
        let why = String::from_utf8_lossy(&out.stderr).trim().to_string();
        return Err(format!(
            "curl could not reach {url}: {}",
            if why.is_empty() { "no answer" } else { &why }
        ));
    }
    Ok(Reply { status, body })
}

/// GET and require a 2xx, with the body, which is what every provider wants.
pub fn get_ok(
    url: &str,
    params: &[(&str, String)],
    headers: &[(&str, String)],
    timeout: u64,
    proxy: Option<&str>,
) -> Result<String, String> {
    let r = get(url, params, headers, timeout, proxy)?;
    if (200..300).contains(&r.status) {
        Ok(r.body)
    } else {
        let detail = r.body.chars().take(160).collect::<String>();
        Err(format!("HTTP {} from {url}: {detail}", r.status))
    }
}

/// Run `f` over `items` with at most `jobs` in flight, results in input order.
pub fn parallel<T, R, F>(items: Vec<T>, jobs: usize, f: F) -> Vec<R>
where
    T: Send,
    R: Send,
    F: Fn(T) -> R + Sync,
{
    let n = jobs.clamp(1, items.len().max(1));
    let queue: Mutex<Vec<(usize, T)>> = Mutex::new(items.into_iter().enumerate().collect());
    let done: Mutex<Vec<(usize, R)>> = Mutex::new(Vec::new());

    std::thread::scope(|s| {
        for _ in 0..n {
            s.spawn(|| loop {
                let Some((i, item)) = queue.lock().unwrap().pop() else {
                    break;
                };
                let r = f(item);
                done.lock().unwrap().push((i, r));
            });
        }
    });

    let mut v = done.into_inner().unwrap();
    v.sort_by_key(|(i, _)| *i);
    v.into_iter().map(|(_, r)| r).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parallel_keeps_input_order_and_runs_everything() {
        let out = parallel((0..50).collect::<Vec<i32>>(), 4, |i| {
            std::thread::sleep(std::time::Duration::from_millis(1));
            i * 2
        });
        assert_eq!(out, (0..50).map(|i| i * 2).collect::<Vec<i32>>());
    }

    #[test]
    fn parallel_bounds_itself_to_the_item_count() {
        assert_eq!(parallel(vec![1, 2, 3], 32, |x| x + 1), vec![2, 3, 4]);
    }
}
