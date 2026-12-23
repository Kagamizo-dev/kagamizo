//! `steamctl`: the Steam lifecycle as one typed, agent-friendly CLI.
//!
//!   steamctl schema                     the action table and endpoints, as JSON
//!   steamctl search QUERY [--limit N] [--cc US]
//!   steamctl app APPID [--cc US]
//!   steamctl deals [--limit N] [--cc US]
//!   steamctl featured [--cc US]
//!   steamctl library [--steamid ID]
//!   steamctl player [--steamid ID]
//!
//! Every command but `schema` asks governance-authorize first; the two that
//! need the account's Web API key re-run under `secretspec run --profile
//! steam`, so the key never reaches this process from a terminal.

use std::process::ExitCode;

use steamctl::json::{self, n, obj, s, Value};
use steamctl::{api, fill, load_table, reexec_under_secretspec, steam_id, web_api_key, Action};

const USAGE: &str = "usage: steamctl <schema|search|app|deals|featured|library|player> [args]";

struct Options {
    positional: Vec<String>,
    limit: Option<usize>,
    cc: Option<String>,
    steamid: Option<String>,
}

fn parse_args(args: &[String]) -> Result<Options, String> {
    let mut options = Options {
        positional: Vec::new(),
        limit: None,
        cc: None,
        steamid: None,
    };
    let mut it = args.iter().peekable();
    while let Some(arg) = it.next() {
        match arg.as_str() {
            "--limit" => {
                let raw = it.next().ok_or("--limit needs a number")?;
                options.limit = Some(raw.parse().map_err(|_| format!("--limit {raw}: not a number"))?);
            }
            "--cc" => {
                options.cc = Some(it.next().ok_or("--cc needs a country code")?.to_lowercase());
            }
            "--steamid" => {
                options.steamid = Some(it.next().ok_or("--steamid needs an id")?.to_owned());
            }
            "--help" | "-h" => return Err(USAGE.into()),
            other if other.starts_with("--") => return Err(format!("unknown option {other}")),
            other => options.positional.push(other.to_owned()),
        }
    }
    Ok(options)
}

fn country(options: &Options) -> String {
    options.cc.clone().unwrap_or_else(|| "us".to_owned())
}

fn limit(options: &Options) -> usize {
    options.limit.unwrap_or(25)
}

fn print(value: &Value) {
    print!("{}", json::pretty(value));
}

fn run(table: &steamctl::Table, action: &Action, options: &Options) -> Result<(), api::Error> {
    let endpoint = table
        .endpoint(&action.endpoint)
        .ok_or_else(|| api::Error::Shape(format!("no endpoint {}", action.endpoint)))?;
    let cc = country(options);
    match action.name.as_str() {
        "search" => {
            let query = options
                .positional
                .first()
                .ok_or_else(|| api::Error::Usage("steamctl search QUERY [--limit N] [--cc US]".into()))?;
            let url = fill(endpoint, &[("q", query), ("cc", &cc)]).map_err(api::Error::Usage)?;
            let hits = api::search(&url, limit(options))?;
            print(&obj(vec![
                ("query", s(query)),
                ("country", s(&cc)),
                ("count", n(hits.len() as u64)),
                ("results", Value::Arr(hits.iter().map(|h| h.to_value()).collect())),
            ]));
            Ok(())
        }
        "app" => {
            let raw = options
                .positional
                .first()
                .ok_or_else(|| api::Error::Usage("steamctl app APPID [--cc US]".into()))?;
            let appid: u64 = raw
                .parse()
                .map_err(|_| api::Error::Usage(format!("appid {raw}: not a number")))?;
            let url = fill(endpoint, &[("appid", raw), ("cc", &cc)]).map_err(api::Error::Usage)?;
            let app = api::app(&url, appid)?;
            print(&app.to_value());
            Ok(())
        }
        "deals" => {
            let url = fill(endpoint, &[("cc", &cc)]).map_err(api::Error::Usage)?;
            let deals = api::deals(&url, limit(options))?;
            print(&obj(vec![
                ("country", s(&cc)),
                ("count", n(deals.len() as u64)),
                ("deals", Value::Arr(deals.iter().map(|d| d.to_value()).collect())),
            ]));
            Ok(())
        }
        "featured" => {
            let url = fill(endpoint, &[("cc", &cc)]).map_err(api::Error::Usage)?;
            let body = api::fetch(&url)?;
            let v = json::parse(&body).map_err(api::Error::Shape)?;
            let mut sections = Vec::new();
            for name in ["top_sellers", "new_releases", "specials", "coming_soon"] {
                if let Some(items) = v.at(&[name, "items"]).and_then(Value::as_arr) {
                    sections.push(obj(vec![
                        ("section", s(name)),
                        ("count", n(items.len() as u64)),
                        (
                            "items",
                            Value::Arr(items.iter().take(limit(options)).filter_map(model_deal).collect()),
                        ),
                    ]));
                }
            }
            print(&obj(vec![("country", s(&cc)), ("sections", Value::Arr(sections))]));
            Ok(())
        }
        "library" => {
            let id = options
                .steamid
                .clone()
                .or_else(steam_id)
                .ok_or(api::Error::MissingKey)?;
            let key = web_api_key().ok_or(api::Error::MissingKey)?;
            let url = fill(endpoint, &[("key", &key), ("steamid", &id)]).map_err(api::Error::Usage)?;
            let library = api::library(&url)?;
            print(&library.to_value());
            Ok(())
        }
        "player" => {
            let id = options
                .steamid
                .clone()
                .or_else(steam_id)
                .ok_or(api::Error::MissingKey)?;
            let key = web_api_key().ok_or(api::Error::MissingKey)?;
            let url = fill(endpoint, &[("key", &key), ("steamid", &id)]).map_err(api::Error::Usage)?;
            let player = api::player(&url)?;
            print(&player.to_value());
            Ok(())
        }
        "meta" => {
            let raw = options
                .positional
                .first()
                .ok_or_else(|| api::Error::Usage("steamctl meta APPID [--cc US]".into()))?;
            let appid: u64 = raw
                .parse()
                .map_err(|_| api::Error::Usage(format!("appid {raw}: not a number")))?;
            let url = fill(endpoint, &[("appid", raw), ("cc", &cc)]).map_err(api::Error::Usage)?;
            let meta = api::meta(&url, appid)?;
            print(&meta.to_value());
            Ok(())
        }
        "deck" => {
            let raw = options
                .positional
                .first()
                .ok_or_else(|| api::Error::Usage("steamctl deck APPID".into()))?;
            let appid: u64 = raw
                .parse()
                .map_err(|_| api::Error::Usage(format!("appid {raw}: not a number")))?;
            let url = fill(endpoint, &[("appid", raw)]).map_err(api::Error::Usage)?;
            let deck = api::deck(&url, appid)?;
            print(&deck.to_value());
            Ok(())
        }
        "proton" => {
            let raw = options
                .positional
                .first()
                .ok_or_else(|| api::Error::Usage("steamctl proton APPID".into()))?;
            let appid: u64 = raw
                .parse()
                .map_err(|_| api::Error::Usage(format!("appid {raw}: not a number")))?;
            let url = fill(endpoint, &[("appid", raw)]).map_err(api::Error::Usage)?;
            let proton = api::proton(&url)?;
            print(&obj(vec![("appid", n(appid)), ("proton", proton.to_value())]));
            Ok(())
        }
        "regions" => {
            let raw = options
                .positional
                .first()
                .ok_or_else(|| api::Error::Usage("steamctl regions APPID".into()))?;
            let appid: u64 = raw
                .parse()
                .map_err(|_| api::Error::Usage(format!("appid {raw}: not a number")))?;
            let prices = api::regions(endpoint, appid, &table.regions)?;
            print(&obj(vec![
                ("appid", n(appid)),
                ("regions", Value::Arr(prices.iter().map(|p| p.to_value()).collect())),
            ]));
            Ok(())
        }
        other => Err(api::Error::Usage(format!("no command {other}; {USAGE}"))),
    }
}

/// A featured section's items are deals (id, name, discount, prices).
fn model_deal(item: &Value) -> Option<Value> {
    steamctl::model::Deal::from(item).map(|d| d.to_value())
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let table = match load_table() {
        Ok(t) => t,
        Err(e) => {
            eprintln!("steamctl: {e}");
            return ExitCode::from(2);
        }
    };
    let Some(command) = args.first() else {
        eprintln!("{USAGE}");
        return ExitCode::from(2);
    };
    if command == "schema" {
        print(&table.to_value());
        return ExitCode::SUCCESS;
    }
    let Some(action) = table.action(command) else {
        eprintln!("steamctl: no command {command}; {USAGE}");
        return ExitCode::from(2);
    };
    let options = match parse_args(&args[1..]) {
        Ok(o) => o,
        Err(e) => {
            eprintln!("steamctl: {e}");
            return ExitCode::from(2);
        }
    };
    // The key-bearing reads run under secretspec; public reads do not.
    if action.needs_key
        && web_api_key().is_none()
        && std::env::var("STEAMCTL_SECRETS").ok().as_deref() != Some("1")
    {
        return match reexec_under_secretspec() {
            Ok(code) => ExitCode::from(code as u8),
            Err(e) => {
                eprintln!("steamctl: {e}");
                ExitCode::from(2)
            }
        };
    }
    if let Err(e) = steamctl::authorize(&action.name) {
        eprintln!("steamctl: {e}");
        return ExitCode::from(3);
    }
    match run(&table, action, &options) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("steamctl: {e}");
            ExitCode::from(1)
        }
    }
}
