//! Steam's public store endpoints and the Web API, read through curl (pinned
//! by Nix and baked in) and parsed by the crate's own JSON reader.

use crate::json::{self, Value};
use crate::model::{AppInfo, Deal, Library, Player, SearchHit};
use crate::{CURL, web_api_key};

/// Why a read did not answer. Every variant is a different fix.
#[derive(Debug, Clone, PartialEq)]
pub enum Error {
    /// curl could not reach Steam (network, DNS, TLS).
    Transport(String),
    /// Steam answered, but not 2xx.
    Http(u16),
    /// Steam answered with a shape this reader does not know.
    Shape(String),
    /// The command needs the account's Web API key and Proton Pass has none.
    MissingKey,
    /// The command line itself was wrong.
    Usage(String),
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Error::Transport(why) => write!(f, "curl: {why}"),
            Error::Http(code) => write!(f, "Steam answered HTTP {code}"),
            Error::Shape(why) => write!(f, "Steam's answer has an unknown shape: {why}"),
            Error::MissingKey => write!(
                f,
                "no Steam Web API key in Proton Pass (steam / steam-web-api-key); the owner creates it once at https://steamcommunity.com/dev/apikey"
            ),
            Error::Usage(why) => write!(f, "usage: {why}"),
        }
    }
}

/// Reads a URL as text through the pinned curl. A non-2xx status is an
/// `Http` error carrying the code, not a parse failure.
pub fn fetch(url: &str) -> Result<String, Error> {
    let out = std::process::Command::new(CURL)
        .args([
            "--silent",
            "--show-error",
            "--fail-with-body",
            "--max-time",
            "25",
            "--compressed",
            "--user-agent",
            "steamctl/0.1 (modules/steamctl)",
            url,
        ])
        .output()
        .map_err(|e| Error::Transport(e.to_string()))?;
    if out.status.success() {
        return Ok(String::from_utf8_lossy(&out.stdout).into_owned());
    }
    let code = out.status.code().unwrap_or(0);
    let body = String::from_utf8_lossy(&out.stderr).trim().to_owned();
    if (400..600).contains(&code) {
        Err(Error::Http(code as u16))
    } else {
        Err(Error::Transport(body))
    }
}

pub fn search(url: &str, limit: usize) -> Result<Vec<SearchHit>, Error> {
    let body = fetch(url)?;
    let v = json::parse(&body).map_err(Error::Shape)?;
    let items = v
        .get("items")
        .and_then(Value::as_arr)
        .ok_or_else(|| Error::Shape("no items array".into()))?;
    Ok(items.iter().filter_map(SearchHit::from).take(limit).collect())
}

pub fn app(url: &str, appid: u64) -> Result<AppInfo, Error> {
    let body = fetch(url)?;
    let v = json::parse(&body).map_err(Error::Shape)?;
    let entry = v
        .get(&appid.to_string())
        .ok_or_else(|| Error::Shape(format!("no entry for appid {appid}")))?;
    if entry.get("success").and_then(Value::as_bool) != Some(true) {
        return Err(Error::Shape(format!("appid {appid} did not answer success")));
    }
    let data = entry
        .get("data")
        .ok_or_else(|| Error::Shape(format!("appid {appid} has no data")))?;
    Ok(AppInfo::from(appid, data))
}

pub fn deals(url: &str, limit: usize) -> Result<Vec<Deal>, Error> {
    let body = fetch(url)?;
    let v = json::parse(&body).map_err(Error::Shape)?;
    let items = v
        .at(&["specials", "items"])
        .and_then(Value::as_arr)
        .ok_or_else(|| Error::Shape("no specials.items array".into()))?;
    Ok(items.iter().filter_map(Deal::from).take(limit).collect())
}

pub fn library(url: &str) -> Result<Library, Error> {
    if web_api_key().is_none() {
        return Err(Error::MissingKey);
    }
    let body = fetch(url)?;
    let v = json::parse(&body).map_err(Error::Shape)?;
    let response = v
        .get("response")
        .ok_or_else(|| Error::Shape("no response object".into()))?;
    Ok(Library::from(response))
}

pub fn player(url: &str) -> Result<Player, Error> {
    if web_api_key().is_none() {
        return Err(Error::MissingKey);
    }
    let body = fetch(url)?;
    let v = json::parse(&body).map_err(Error::Shape)?;
    let players = v
        .at(&["response", "players"])
        .and_then(Value::as_arr)
        .ok_or_else(|| Error::Shape("no response.players array".into()))?;
    players
        .first()
        .and_then(Player::from)
        .ok_or_else(|| Error::Shape("response.players is empty (a private profile or a wrong SteamID)".into()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn errors_explain_the_fix() {
        assert!(Error::MissingKey.to_string().contains("steamcommunity.com/dev/apikey"));
        assert!(Error::Http(403).to_string().contains("403"));
    }
}

/// The full metadata record for an app (languages, requirements, ratings).
pub fn meta(url: &str, appid: u64) -> Result<crate::model::Meta, Error> {
    let body = fetch(url)?;
    let v = json::parse(&body).map_err(Error::Shape)?;
    let entry = v
        .get(&appid.to_string())
        .ok_or_else(|| Error::Shape(format!("no entry for appid {appid}")))?;
    if entry.get("success").and_then(Value::as_bool) != Some(true) {
        return Err(Error::Shape(format!("appid {appid} did not answer success")));
    }
    let data = entry
        .get("data")
        .ok_or_else(|| Error::Shape(format!("appid {appid} has no data")))?;
    Ok(crate::model::Meta::from(appid, data))
}

/// The Steam Deck compatibility report the store itself shows.
pub fn deck(url: &str, appid: u64) -> Result<crate::model::Deck, Error> {
    let body = fetch(url)?;
    let v = json::parse(&body).map_err(Error::Shape)?;
    if v.get("success").and_then(Value::as_u64) != Some(1) {
        return Err(Error::Shape("the Deck report did not answer success".into()));
    }
    let results = v
        .get("results")
        .ok_or_else(|| Error::Shape("the Deck report has no results".into()))?;
    Ok(crate::model::Deck::from(appid, results))
}

/// ProtonDB's summary for an app: its tier, confidence and report count.
pub fn proton(url: &str) -> Result<crate::model::Proton, Error> {
    let body = fetch(url)?;
    let v = json::parse(&body).map_err(Error::Shape)?;
    Ok(crate::model::Proton::from(&v))
}

/// The same app priced in each declared region.
pub fn regions(
    template: &str,
    appid: u64,
    countries: &[String],
) -> Result<Vec<crate::model::RegionPrice>, Error> {
    let mut out = Vec::new();
    for cc in countries {
        let url = crate::fill(template, &[("appid", &appid.to_string()), ("cc", cc)]).map_err(Error::Usage)?;
        let body = fetch(&url)?;
        let v = json::parse(&body).map_err(Error::Shape)?;
        let data = v
            .get(&appid.to_string())
            .and_then(|e| e.get("data"));
        let price = data
            .and_then(|d| crate::model::Price::from(d.get("price_overview")));
        out.push(crate::model::RegionPrice {
            cc: cc.clone(),
            available: price.is_some(),
            price,
        });
    }
    Ok(out)
}
