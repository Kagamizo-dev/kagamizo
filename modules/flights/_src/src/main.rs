//! The command line. Every argument is parsed here and nowhere else, and an
//! unknown word is an error rather than an ignored token: a scan that silently
//! ran with a default currency when the caller asked for another is worse than
//! one that refused.

use flights::model::{Query, Vantage};
use flights::{providers, report, select};

const USAGE: &str = "\
flights — cheapest fares across a grid of airports and days

  flights scan --from IST,SAW --to AMM,AQJ --date 2027-01-14 [--dates 7]
               [--jobs 8] [--top 8] [--currency EUR] [--provider ryanair]
               [--max 200] [--json] [--stub]
  flights schedule --from SAW --to AMM --date 2026-12-28 --weeks 2
               which airlines fly it non-stop, and on which weekdays
  flights hops --from MLA --to LOS --date 2027-01-02 --legs 2 --leg-cap 100
               [--hubs IST,ADD,CAI] [--currency USD]
               cheapest route built from cheap non-stop legs, with a per-leg
               budget, instead of one through-ticket; prints what each node
               costs to leave from and whether hopping actually saves anything
  flights providers          what each provider needs, and whether it is set
  flights probe              which endpoints answer from here, and how

  --vantage name,gl=us,hl=en,curr=EUR[,proxy=socks5h://host:port]
               ask the same grid from another point of sale; repeat it and
               every flight is compared against itself across the vantages

The grid is origins x destinations x dates, one job per point, run in parallel.
--stub answers from no network at all, so the pipeline can be exercised.";

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let code = match args.first().map(|s| s.as_str()) {
        Some("scan") => scan(&args[1..]),
        Some("providers") => list_providers(),
        Some("probe") => probe(),
        Some("schedule") => schedule(&args[1..]),
        Some("hops") => hops(&args[1..]),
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

struct Args {
    from: Vec<String>,
    to: Vec<String>,
    date: String,
    dates: usize,
    jobs: usize,
    top: usize,
    weeks: usize,
    hubs: Vec<String>,
    legs: usize,
    leg_cap: Option<f64>,
    currency: String,
    vantage: Vec<String>,
    provider: Option<String>,
    max: Option<f64>,
    json: bool,
    stub: bool,
}

fn parse_args(raw: &[String]) -> Result<Args, String> {
    let mut a = Args {
        from: Vec::new(),
        to: Vec::new(),
        date: String::new(),
        dates: 1,
        jobs: 8,
        top: 8,
        weeks: 1,
        hubs: Vec::new(),
        legs: 2,
        leg_cap: None,
        currency: "EUR".into(),
        vantage: Vec::new(),
        provider: None,
        max: None,
        json: false,
        stub: false,
    };
    let mut i = 0;
    while i < raw.len() {
        let flag = raw[i].clone();
        match flag.as_str() {
            "--from" => a.from = split_codes(&take(raw, &mut i, &flag)?),
            "--to" => a.to = split_codes(&take(raw, &mut i, &flag)?),
            "--date" => a.date = take(raw, &mut i, &flag)?,
            "--dates" => {
                a.dates = take(raw, &mut i, &flag)?.parse().map_err(|e| format!("--dates: {e}"))?
            }
            "--jobs" => {
                a.jobs = take(raw, &mut i, &flag)?.parse().map_err(|e| format!("--jobs: {e}"))?
            }
            "--top" => {
                a.top = take(raw, &mut i, &flag)?.parse().map_err(|e| format!("--top: {e}"))?
            }
            "--hubs" => a.hubs = split_codes(&take(raw, &mut i, &flag)?),
            "--legs" => {
                a.legs = take(raw, &mut i, &flag)?.parse().map_err(|e| format!("--legs: {e}"))?
            }
            "--leg-cap" => {
                a.leg_cap =
                    Some(take(raw, &mut i, &flag)?.parse().map_err(|e| format!("--leg-cap: {e}"))?)
            }
            "--weeks" => {
                a.weeks = take(raw, &mut i, &flag)?.parse().map_err(|e| format!("--weeks: {e}"))?
            }
            "--currency" => a.currency = take(raw, &mut i, &flag)?.to_uppercase(),
            "--vantage" => a.vantage.push(take(raw, &mut i, &flag)?),
            "--provider" => a.provider = Some(take(raw, &mut i, &flag)?),
            "--max" => {
                a.max = Some(take(raw, &mut i, &flag)?.parse().map_err(|e| format!("--max: {e}"))?)
            }
            "--json" => a.json = true,
            "--stub" => a.stub = true,
            other => return Err(format!("unknown argument {other:?}")),
        }
        i += 1;
    }
    if a.from.is_empty() || a.to.is_empty() || a.date.is_empty() {
        return Err("--from, --to and --date are required".into());
    }
    if a.dates == 0 {
        return Err("--dates must be at least 1".into());
    }
    Ok(a)
}

fn take(raw: &[String], i: &mut usize, flag: &str) -> Result<String, String> {
    *i += 1;
    raw.get(*i)
        .cloned()
        .ok_or_else(|| format!("{flag} needs a value"))
}

fn split_codes(s: &str) -> Vec<String> {
    s.split(',')
        .map(|p| p.trim().to_uppercase())
        .filter(|p| !p.is_empty())
        .collect()
}

/// `--date` plus `--dates` days, computed from the civil date in the string
/// rather than from the clock, so a scan is reproducible.
fn date_window(start: &str, count: usize) -> Result<Vec<String>, String> {
    let mut parts = start.split('-');
    let y: i64 = parts.next().and_then(|s| s.parse().ok()).ok_or("--date wants YYYY-MM-DD")?;
    let m: u32 = parts.next().and_then(|s| s.parse().ok()).ok_or("--date wants YYYY-MM-DD")?;
    let d: u32 = parts.next().and_then(|s| s.parse().ok()).ok_or("--date wants YYYY-MM-DD")?;
    if parts.next().is_some() || !valid(y, m, d) {
        return Err("--date wants a real YYYY-MM-DD".into());
    }
    let mut out = Vec::with_capacity(count);
    let (mut y, mut m, mut d) = (y, m, d);
    for _ in 0..count {
        out.push(format!("{y:04}-{m:02}-{d:02}"));
        d += 1;
        if !valid(y, m, d) {
            d = 1;
            m += 1;
            if m > 12 {
                m = 1;
                y += 1;
            }
        }
    }
    Ok(out)
}

fn valid(y: i64, m: u32, d: u32) -> bool {
    if (1..=12).contains(&m) && d >= 1 {
        d <= days_in_month(y, m)
    } else {
        false
    }
}

fn days_in_month(y: i64, m: u32) -> u32 {
    match m {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if (y % 4 == 0 && y % 100 != 0) || y % 400 == 0 => 29,
        2 => 28,
        _ => 0,
    }
}

fn scan(raw: &[String]) -> i32 {
    let a = match parse_args(raw) {
        Ok(a) => a,
        Err(e) => {
            eprintln!("{e}\n\n{USAGE}");
            return 2;
        }
    };
    let dates = match date_window(&a.date, a.dates) {
        Ok(d) => d,
        Err(e) => {
            eprintln!("{e}");
            return 2;
        }
    };

    let chosen: Vec<Box<dyn providers::Provider>> = if a.stub {
        vec![Box::new(providers::stub::Stub)]
    } else {
        match &a.provider {
            Some(name) => match providers::by_name(name) {
                Some(p) => vec![p],
                None => {
                    eprintln!("no such provider {name:?}; try: flights providers");
                    return 2;
                }
            },
            None => providers::available(),
        }
    };

    if chosen.is_empty() {
        eprintln!(
            "no provider is configured. set SERPAPI_KEY (covers every carrier), \
             or run with --stub to exercise the pipeline."
        );
        return 1;
    }

    let query = Query {
        origins: a.from.clone(),
        destinations: a.to.clone(),
        dates: dates.clone(),
        jobs: a.jobs,
    };

    // One vantage unless asked for several; a comparison always asks.
    let vantages = match a.vantage.is_empty() {
        true => vec![Vantage {
            currency: a.currency.clone(),
            ..Vantage::default()
        }],
        false => {
            let mut vs = Vec::new();
            for spec in &a.vantage {
                match parse_vantage(spec, &a.currency) {
                    Ok(v) => vs.push(v),
                    Err(e) => {
                        eprintln!("--vantage: {e}");
                        return 2;
                    }
                }
            }
            vs
        }
    };

    let names: Vec<&str> = chosen.iter().map(|p| p.name()).collect();
    eprintln!(
        "scanning {} origin(s) x {} destination(s) x {} date(s) via {} · jobs={} · {} vantage(s)",
        query.origins.len(),
        query.destinations.len(),
        query.dates.len(),
        names.join("+"),
        query.jobs,
        vantages.len()
    );

    let mut results: Vec<(Vec<flights::model::Offer>, Vec<String>)> = Vec::new();
    for v in &vantages {
        if vantages.len() > 1 {
            eprintln!("  asking as {}", v.label());
        }
        let (offers, failures) = flights::scan(&query, v, &chosen);
        for f in &failures {
            eprintln!("! {f}");
        }
        let offers = select::within(&offers, a.max);
        results.push((select::dedupe(&offers), failures));
    }

    let offers = results[0].0.clone();
    if results.iter().all(|(o, _)| o.is_empty()) {
        let failed: usize = results.iter().map(|(_, f)| f.len()).sum();
        eprintln!("no offers ({failed} job(s) failed)");
        return 1;
    }

    if a.json {
        if results.len() == 1 {
            println!("{}", report::json(&offers));
        } else {
            let items: Vec<String> = vantages
                .iter()
                .zip(results.iter())
                .map(|(v, (o, _))| {
                    format!(
                        "{{\"vantage\":{},\"label\":{},\"offers\":{}}}",
                        report::json_str(&v.name),
                        report::json_str(&v.label()),
                        report::json(o)
                    )
                })
                .collect();
            println!("[{}]", items.join(",\n "));
        }
    } else if results.len() == 1 {
        print!("{}", report::overall(&offers, a.top));
        print!("{}", report::per_route(&offers));
        eprintln!(
            "\n{} offer(s) after dedupe, {} route(s).",
            offers.len(),
            select::cheapest_per_route(&offers).len()
        );
    } else {
        print!("{}", report::diff(&vantages, &results));
        for (v, (o, _)) in vantages.iter().zip(results.iter()) {
            if o.is_empty() {
                continue;
            }
            let best = select::by_price(o);
            eprintln!(
                "  {}: cheapest {:.2} {} ({} offer(s))",
                v.name, best[0].price, best[0].currency, o.len()
            );
        }
    }
    0
}

/// `name=us,gl=us,hl=en,curr=EUR,proxy=socks5h://127.0.0.1:1080`
///
/// A dollar-signed word fails here rather than silently becoming a country.
fn parse_vantage(spec: &str, currency: &str) -> Result<Vantage, String> {
    let mut v = Vantage {
        currency: currency.to_string(),
        ..Vantage::default()
    };
    for (i, part) in spec.split(',').map(|p| p.trim()).filter(|p| !p.is_empty()).enumerate() {
        match part.split_once('=') {
            // The first bare word is the name.
            None if i == 0 => v.name = part.to_string(),
            None => return Err(format!("expected key=value, got {part:?}")),
            Some((k, val)) => match k.trim() {
                "name" => v.name = val.trim().to_string(),
                "gl" => v.gl = val.trim().to_lowercase(),
                "hl" => v.hl = val.trim().to_lowercase(),
                "curr" | "currency" => v.currency = val.trim().to_uppercase(),
                "proxy" => v.proxy = Some(val.trim().to_string()),
                other => return Err(format!("unknown key {other:?}")),
            },
        }
    }
    if v.gl.len() != 2 || !v.gl.chars().all(|c| c.is_ascii_alphabetic()) {
        return Err(format!("gl wants a two-letter country, got {:?}", v.gl));
    }
    if v.name.is_empty() {
        return Err("a vantage needs a name".into());
    }
    Ok(v)
}

fn list_providers() -> i32 {
    println!("{:<12} {:<28} {}", "PROVIDER", "NEEDS", "STATUS");
    for p in providers::all() {
        let needs = if p.needs().is_empty() {
            "nothing".to_string()
        } else {
            p.needs().join(", ")
        };
        let status = if p.needs().iter().all(|k| std::env::var(k).is_ok()) {
            "ready"
        } else {
            "not configured"
        };
        println!("{:<12} {:<28} {}", p.name(), needs, status);
    }
    0
}

fn probe() -> i32 {
    // Each endpoint is asked the way its provider asks it, headers and user
    // agent included, so a status here means the same thing a scan would see.
    type Probe = (
        &'static str,
        &'static str,
        Vec<(&'static str, String)>,
        Vec<(&'static str, String)>,
        Option<&'static str>,
    );
    let endpoints: Vec<Probe> = vec![
        (
            "googleflights",
            providers::googleflights::ENDPOINT,
            vec![
                ("q", "Flights from IST to AMM on 2027-01-14".to_string()),
                ("curr", "EUR".to_string()),
                ("hl", "en".to_string()),
                ("gl", "us".to_string()),
            ],
            vec![
                ("Accept-Language", "en-US,en;q=0.9".to_string()),
                ("Cookie", providers::googleflights::COOKIE.to_string()),
            ],
            Some(flights::transport::BROWSER_UA),
        ),
        (
            "ryanair",
            providers::ryanair::ENDPOINT,
            vec![
                ("departureAirportIataCode", "DUB".to_string()),
                ("outboundDepartureDateFrom", "2027-01-14".to_string()),
                ("outboundDepartureDateTo", "2027-01-14".to_string()),
                ("market", "en-gb".to_string()),
            ],
            Vec::new(),
            None,
        ),
        (
            "serpapi",
            providers::serpapi::ENDPOINT,
            Vec::new(),
            Vec::new(),
            None,
        ),
    ];
    println!("{:<14} {:<8} {}", "ENDPOINT", "STATUS", "NOTE");
    let replies = flights::transport::parallel(endpoints, 3, |(name, url, params, headers, ua)| {
        let r = match ua {
            Some(ua) => flights::transport::get_ua(url, &params, &headers, 30, ua, None)
                .map(|r| r.status),
            None => flights::transport::get(url, &params, &headers, 30, None).map(|r| r.status),
        };
        (name, r)
    });
    for (name, reply) in replies {
        match reply {
            Ok(status) => {
                let note = match status {
                    200 => "answers",
                    401 => "needs a key",
                    403 => "bot-wall",
                    404 => "drifted",
                    429 => "rate-limited",
                    _ => "",
                };
                println!("{:<14} {:<8} {}", name, status, note);
            }
            Err(e) => println!("{:<14} {:<8} {}", name, "0", e.chars().take(60).collect::<String>()),
        }
    }
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_window_walks_the_calendar() {
        assert_eq!(
            date_window("2027-01-30", 3).unwrap(),
            vec!["2027-01-30", "2027-01-31", "2027-02-01"]
        );
        assert_eq!(
            date_window("2028-02-28", 2).unwrap(),
            vec!["2028-02-28", "2028-02-29"]
        );
        assert_eq!(
            date_window("2027-12-31", 2).unwrap(),
            vec!["2027-12-31", "2028-01-01"]
        );
    }

    #[test]
    fn a_date_that_does_not_exist_is_refused() {
        assert!(date_window("2027-02-29", 1).is_err());
        assert!(date_window("2027-13-01", 1).is_err());
        assert!(date_window("14-01-2027", 1).is_err());
    }

    #[test]
    fn codes_are_upper_cased_and_deduped_of_blanks() {
        assert_eq!(split_codes("ist, saw ,"), vec!["IST", "SAW"]);
    }

    #[test]
    fn an_unknown_flag_is_refused_rather_than_ignored() {
        let raw: Vec<String> = ["--from", "IST", "--to", "AMM", "--date", "2027-01-14", "--nope"]
            .iter()
            .map(|s| s.to_string())
            .collect();
        assert!(parse_args(&raw).is_err());
    }
}

#[cfg(test)]
mod vantage_tests {
    use super::*;

    #[test]
    fn a_bare_first_word_is_the_name() {
        let v = parse_vantage("turkey,gl=tr,hl=tr,curr=TRY", "EUR").unwrap();
        assert_eq!((v.name.as_str(), v.gl.as_str(), v.currency.as_str()), ("turkey", "tr", "TRY"));
    }

    #[test]
    fn a_proxy_is_carried_through() {
        let v = parse_vantage("de,gl=de,proxy=socks5h://127.0.0.1:1080", "EUR").unwrap();
        assert_eq!(v.proxy.as_deref(), Some("socks5h://127.0.0.1:1080"));
    }

    #[test]
    fn the_default_vantage_is_direct() {
        let v = parse_vantage("plain", "EUR").unwrap();
        assert!(v.proxy.is_none());
        assert_eq!(v.gl, "us");
    }

    #[test]
    fn a_bad_country_is_refused_rather_than_silently_used() {
        assert!(parse_vantage("x,gl=usa", "EUR").is_err());
        assert!(parse_vantage("x,gl=1u", "EUR").is_err());
    }

    #[test]
    fn an_unknown_key_is_refused() {
        assert!(parse_vantage("x,colour=red", "EUR").is_err());
    }
}

/// Which airlines fly a route non-stop, and on which weekdays.
///
/// The timetable is derived, not scraped: the same grid is scanned over `weeks`
/// full weeks, and only the non-stops are kept. A published schedule dataset
/// would be better and none is free — OpenFlights has routes but no days, and
/// the timetable APIs want a key — so the days come from what is actually on
/// sale. The report says exactly that, so nobody reads it as a timetable.
fn schedule(raw: &[String]) -> i32 {
    let a = match parse_args(raw) {
        Ok(a) => a,
        Err(e) => {
            eprintln!("{e}\n\n{USAGE}");
            return 2;
        }
    };
    if a.weeks == 0 {
        eprintln!("--weeks must be at least 1");
        return 2;
    }
    let span = a.weeks * 7;
    let dates = match date_window(&a.date, span) {
        Ok(d) => d,
        Err(e) => {
            eprintln!("{e}");
            return 2;
        }
    };
    let chosen: Vec<Box<dyn providers::Provider>> = if a.stub {
        vec![Box::new(providers::stub::Stub)]
    } else {
        match &a.provider {
            Some(name) => match providers::by_name(name) {
                Some(p) => vec![p],
                None => {
                    eprintln!("no such provider {name:?}");
                    return 2;
                }
            },
            None => providers::available(),
        }
    };
    if chosen.is_empty() {
        eprintln!("no provider is configured; set SERPAPI_KEY or run with --stub");
        return 1;
    }

    let vantage = Vantage {
        currency: a.currency.clone(),
        ..Vantage::default()
    };
    let query = Query {
        origins: a.from.clone(),
        destinations: a.to.clone(),
        dates,
        jobs: a.jobs,
    };
    eprintln!(
        "reading the timetable from {} week(s): {} route(s) x {} date(s)",
        a.weeks,
        query.origins.len() * query.destinations.len(),
        query.dates.len()
    );

    let (offers, failures) = flights::scan(&query, &vantage, &chosen);
    for f in &failures {
        eprintln!("! {f}");
    }
    // Only non-stops make a timetable; a connection is not a scheduled direct.
    let direct: Vec<flights::model::Offer> =
        select::dedupe(&offers).into_iter().filter(|o| o.stops == 0).collect();
    print!("{}", report::schedule(&direct, a.weeks));
    eprintln!(
        "{} direct offer(s) from {} total; {} job(s) failed.",
        direct.len(),
        offers.len(),
        failures.len()
    );
    0
}

/// Plan a trip through cheap stopovers instead of buying one through-ticket.
///
///   flights hops --from MLA --to LOS --date 2027-01-02 --legs 2 --leg-cap 100
///
/// The graph is the origin, the destination and the priority hubs (or `--hubs`),
/// each ordered pair priced for each candidate date. A hop between hubs is what
/// makes this a route rather than a search, and only non-stop fits are edges so
/// a connecting itinerary inside a leg cannot masquerade as a stopover.
fn hops(raw: &[String]) -> i32 {
    let a = match parse_args(raw) {
        Ok(a) => a,
        Err(e) => {
            eprintln!("{e}\n\n{USAGE}");
            return 2;
        }
    };
    if a.from.len() != 1 || a.to.len() != 1 {
        eprintln!("hops wants exactly one --from and one --to");
        return 2;
    }
    let origin = a.from[0].clone();
    let dest = a.to[0].clone();
    let dates = match date_window(&a.date, a.dates.max(1)) {
        Ok(d) => d,
        Err(e) => {
            eprintln!("{e}");
            return 2;
        }
    };

    // Which nodes to consider: the catalog's priority set unless named.
    let catalog = flights::hops::catalog();
    let hubs: Vec<String> = if !a.hubs.is_empty() {
        a.hubs.iter().map(|h| h.to_uppercase()).collect()
    } else {
        catalog.iter().filter(|h| h.priority).map(|h| h.code.clone()).collect()
    };
    let mut nodes = vec![origin.clone()];
    nodes.extend(hubs.iter().filter(|h| **h != origin && **h != dest).cloned());
    nodes.push(dest.clone());
    nodes.dedup();

    let chosen: Vec<Box<dyn providers::Provider>> = if a.stub {
        vec![Box::new(providers::stub::Stub)]
    } else {
        providers::available()
    };
    if chosen.is_empty() {
        eprintln!("no provider is configured; set SERPAPI_KEY or run with --stub");
        return 1;
    }

    let vantage = Vantage { currency: a.currency.clone(), ..Vantage::default() };
    let limits = flights::hops::Limits {
        min_legs: 1,
        max_legs: a.legs.max(1),
        leg_cap: a.leg_cap,
    };

    let pairs = flights::hops::pairs(&nodes, &origin, &dest);
    eprintln!(
        "planning {} -> {} over {} node(s), {} pair(s) x {} date(s) = {} leg price(s){}",
        origin,
        dest,
        nodes.len(),
        pairs.len(),
        dates.len(),
        pairs.len() * dates.len(),
        match a.leg_cap {
            Some(c) => format!(", cap {c:.2} per leg"),
            None => String::new(),
        }
    );
    for h in &hubs {
        if let Some(c) = catalog.iter().find(|c| &c.code == h) {
            eprintln!("  hub {h}: {}", c.why);
        }
    }

    let (edges, failures) = flights::hops::edges(&nodes, &origin, &dest, &dates, &chosen, &vantage, a.jobs);
    for f in failures.iter().take(5) {
        eprintln!("! {f}");
    }
    if failures.len() > 5 {
        eprintln!("! ... {} more failure(s)", failures.len() - 5);
    }
    if edges.is_empty() {
        eprintln!("no legs priced at all; nothing to plan with");
        return 1;
    }

    let stats = flights::hops::hub_stats(&edges);
    println!("\n=== WHAT EACH NODE COSTS TO LEAVE (mean of cheapest per destination) ===");
    println!("{:<6} {:>10} {:>10} {:>6}  {}", "NODE", "CHEAPEST", "MEAN", "DESTS", "CHEAPEST TO");
    for s in &stats {
        println!(
            "{:<6} {:>10.2} {:>10.2} {:>6}  {}",
            s.code, s.cheapest, s.mean, s.destinations, s.cheapest_to
        );
    }

    println!("\n=== PATHS ===");
    let mut any = false;
    // Show the direct as the baseline, then the best path at each length.
    for legs in 1..=limits.max_legs {
        let l = flights::hops::Limits { min_legs: legs, max_legs: legs, leg_cap: limits.leg_cap };
        if let Some(p) = flights::hops::optimise(&edges, &origin, &dest, &l) {
            any = true;
            let stops = p.stopovers();
            println!(
                "{} leg(s), total {:.2} {}{}",
                p.legs.len(),
                p.total(),
                p.legs[0].currency,
                if stops.is_empty() {
                    String::new()
                } else {
                    format!(", via {}", stops.join(" -> "))
                }
            );
            for e in &p.legs {
                println!("    {:<4}->{:<4} {:>9.2}  {}  {}", e.from, e.to, e.price, e.date, e.carrier);
            }
        }
    }
    if !any {
        println!("no path within the limits");
        if let Some(cap) = limits.leg_cap {
            println!("nothing fits {cap:.2} per leg; the cheapest legs found were:");
            for s in stats.iter().take(5) {
                println!("    from {}: {:.2} to {}", s.code, s.cheapest, s.cheapest_to);
            }
        }
    }

    // The comparison that answers "is the stopover actually worth it".
    if let (Some(cap), true) = (limits.leg_cap, limits.max_legs > 1) {
        let direct = flights::hops::Limits { min_legs: 1, max_legs: 1, leg_cap: None };
        let under = flights::hops::Limits { min_legs: 1, max_legs: limits.max_legs, leg_cap: Some(cap) };
        if let (Some(d), Some(h)) = (
            flights::hops::optimise(&edges, &origin, &dest, &direct),
            flights::hops::optimise(&edges, &origin, &dest, &under),
        ) {
            let saved = d.total() - h.total();
            println!(
                "\ndirect {:.2} vs {} leg(s) {:.2} under the cap: {}",
                d.total(),
                h.legs.len(),
                h.total(),
                if saved > 0.0 {
                    format!("saves {saved:.2}")
                } else {
                    "the stopover does not save anything".to_string()
                }
            );
        }
    }
    0
}
