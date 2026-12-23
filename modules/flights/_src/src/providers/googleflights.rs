//! Google Flights, read from the page it serves.
//!
//! This is the provider that makes the corridor answerable, and the only one
//! here that needs no key and no signup. It covers every carrier Google
//! aggregates, which on Turkiye-Jordan means Turkish, Pegasus, AJet and Royal
//! Jordanian, and on any corridor means the cheap connection nobody's own API
//! will show you.
//!
//! How it is read, precisely, because this is a page and not an API:
//!
//!   The `q=` shortcut (`Flights from IST to AMM on 2027-01-14`) makes Google
//!   resolve the query itself, so this module never builds the `tfs` protobuf
//!   the site normally uses. The answer is HTML carrying the results as one
//!   JavaScript literal, `AF_initDataCallback({key: 'ds:1', ... data: [...]})`.
//!   That literal is plain JSON, so it is cut out by balanced brackets and read
//!   by the module's own reader. The shape, from the capture in
//!   `../../fixtures/google-flights-ist-amm.json`, is:
//!
//! ```text
//! root[3][0][k]           one itinerary
//!   [0][1]                carrier names
//!   [0][2]                legs; leg[3] departure IATA, leg[6] arrival,
//!                         leg[20] departure date [y,m,d], leg[22] the
//!                         [code, number, _, name] of the flight
//!   [1][0][1]             the price, as a number, in the asked currency
//! ```
//!
//!   A page that loses this shape yields no offers rather than a guess, and the
//!   fixture is the test that says so.
//!
//! It asks for a browser user agent (transport::BROWSER_UA) because the page
//! refuses anything else, and it says here plainly that it is reading a page:
//! this is the one provider whose upstream is not an API and may change without
//! notice.

use crate::json::Json;
use crate::model::{Job, Offer, Vantage};
use crate::providers::Provider;
use crate::transport;

pub const ENDPOINT: &str = "https://www.google.com/travel/flights";

/// The consent cookies a European edge demands before it will serve results.
pub const COOKIE: &str = "CONSENT=YES+cb; SOCS=CAESHAgBEhJnd3NfMjAyMzA4MTAtMF9SQzIaAmVuIAEaBgiA_LyaBg";

pub struct GoogleFlights;

impl Provider for GoogleFlights {
    fn name(&self) -> &'static str {
        "googleflights"
    }

    fn fetch(&self, job: &Job, v: &Vantage) -> Result<Vec<Offer>, String> {
        // "One way" is not decoration: the plain phrasing defaults to round
        // trip, and on a pair where Google cannot infer a return date it then
        // answers with a page holding no itineraries at all rather than saying
        // so. That silently emptied MLA-ABV while MLA-LOS worked, and it cost a
        // debugging session to find, so the words are part of the contract.
        let params = vec![
            (
                "q",
                format!(
                    "{} flights from {} to {} on {}",
                    // "Nonstop" narrows the page to non-stop service, which is
                    // what a stopover edge requires; "One way" is what keeps
                    // the page from implying a round trip.
                    if job.nonstop { "Nonstop" } else { "One way" },
                    job.from,
                    job.to,
                    job.date
                ),
            ),
            ("curr", v.currency.to_string()),
            ("hl", v.hl.to_string()),
            ("gl", v.gl.to_string()),
        ];
        let headers = vec![
            ("Accept-Language", "en-US,en;q=0.9".to_string()),
            ("Cookie", COOKIE.to_string()),
        ];
        let mut body = String::new();
        // A bot-wall is not an empty result set. Retry once after a pause, then
        // fail loudly: reporting "no offers" when Google said "prove you are a
        // person" would be the module lying about the market.
        for attempt in 0..2 {
            let reply = transport::get_ua(
                ENDPOINT,
                &params,
                &headers,
                55,
                transport::BROWSER_UA,
                v.proxy.as_deref(),
            )?;
            match wall(&reply.body) {
                None => {
                    body = reply.body;
                    break;
                }
                Some(why) if attempt == 0 => {
                    std::thread::sleep(std::time::Duration::from_secs(3));
                    if attempt == 0 {
                        let _ = why;
                    }
                }
                Some(why) => return Err(format!("google served a {why} page; slow the scan down")),
            }
        }
        Ok(parse(&body, &job.from, &job.to, &job.date, &v.currency))
    }
}

/// The pages Google serves instead of an answer.
pub fn wall(html: &str) -> Option<&'static str> {
    let head: String = html.chars().take(4000).collect();
    if head.contains("Verifying...") || head.contains("unusual traffic") {
        Some("verification")
    } else if head.contains("Before you continue") || head.contains("consent") {
        Some("consent")
    } else {
        None
    }
}

/// Cut the results literal out of the page and read it.
pub fn parse(html: &str, from: &str, to: &str, date: &str, currency: &str) -> Vec<Offer> {
    match results_json(html) {
        Some(json) => offers(&json, from, to, date, currency),
        None => Vec::new(),
    }
}

/// The `data:` array of the `ds:1` literal, as JSON. Balanced-bracket scan that
/// respects strings, so a `]` inside a quoted airport name cannot end it early.
pub fn results_json(html: &str) -> Option<Json> {
    let marker = "key: 'ds:1'";
    let at = html.find(marker)?;
    let rest = &html[at..];
    let data = rest.find("data:")?;
    let after = &rest[data + 5..];
    let start = after.find('[')?;
    let bytes = after.as_bytes();

    let mut depth = 0i32;
    let mut in_str = false;
    let mut escaped = false;
    let mut end = None;
    for (i, &c) in bytes.iter().enumerate().skip(start) {
        if in_str {
            if escaped {
                escaped = false;
            } else if c == b'\\' {
                escaped = true;
            } else if c == b'"' {
                in_str = false;
            }
            continue;
        }
        match c {
            b'"' => in_str = true,
            b'[' => depth += 1,
            b']' => {
                depth -= 1;
                if depth == 0 {
                    end = Some(i + 1);
                    break;
                }
            }
            _ => {}
        }
    }
    let end = end?;
    Json::parse(&after[start..end]).ok()
}

fn ymd(v: Option<&Json>) -> String {
    let Some(a) = v.and_then(|j| j.as_arr()) else {
        return String::new();
    };
    let n = |i: usize| a.get(i).and_then(|j| j.as_f64()).unwrap_or(0.0) as i64;
    format!("{:04}-{:02}-{:02}", n(0), n(1), n(2))
}

pub fn offers(root: &Json, from: &str, to: &str, date: &str, currency: &str) -> Vec<Offer> {
    let mut out = Vec::new();
    let itineraries = root
        .idx(3)
        .and_then(|j| j.idx(0))
        .map(|j| j.arr_or_empty())
        .unwrap_or(&[]);

    for it in itineraries {
        let Some(price) = it
            .idx(1)
            .and_then(|j| j.idx(0))
            .and_then(|j| j.idx(1))
            .and_then(|j| j.as_f64())
        else {
            continue;
        };
        let Some(summary) = it.idx(0) else { continue };

        let carriers: Vec<String> = summary
            .idx(1)
            .map(|j| j.arr_or_empty())
            .unwrap_or(&[])
            .iter()
            .filter_map(|c| c.as_str().map(|s| s.to_string()))
            .collect();

        let legs = summary.idx(2).map(|j| j.arr_or_empty()).unwrap_or(&[]);
        if legs.is_empty() {
            continue;
        }
        let mut route = Vec::with_capacity(legs.len());
        let mut numbers = Vec::with_capacity(legs.len());
        for leg in legs {
            let dep = leg.idx(3).and_then(|j| j.as_str()).unwrap_or("?");
            let arr = leg.idx(6).and_then(|j| j.as_str()).unwrap_or("?");
            route.push(format!("{dep}-{arr}"));
            if let Some(n) = leg.idx(22).and_then(|j| j.idx(1)).and_then(|j| j.as_str()) {
                let code = leg
                    .idx(22)
                    .and_then(|j| j.idx(0))
                    .and_then(|j| j.as_str())
                    .unwrap_or("");
                numbers.push(format!("{code}{n}"));
            }
        }

        out.push(Offer {
            price,
            currency: currency.to_string(),
            from: from.to_string(),
            to: to.to_string(),
            // The journey's own departure day, which is the day asked for.
            date: {
                let d = ymd(summary.idx(4));
                if d.is_empty() {
                    date.to_string()
                } else {
                    d
                }
            },
            carrier: if carriers.is_empty() {
                "?".to_string()
            } else {
                carriers.join("+")
            },
            stops: legs.len().saturating_sub(1),
            route: route.join(">"),
            flight: numbers.join(","),
        });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    // The capture is the `ds:1` literal itself, cut out of the page by the same
    // function that cuts it at runtime; the surrounding page is not kept, being
    // two megabytes of script.
    const FIXTURE: &str = include_str!("../../fixtures/google-flights-ist-amm.json");

    fn captured() -> Json {
        Json::parse(FIXTURE).expect("the captured literal is valid JSON")
    }

    #[test]
    fn the_captured_literal_holds_the_results_section() {
        assert!(captured().idx(3).is_some(), "root[3] is the itineraries");
    }

    #[test]
    fn every_itinerary_is_read_with_its_price_and_carriers() {
        let root = captured();
        let offers = offers(&root, "IST", "AMM", "2027-01-14", "EUR");
        assert_eq!(offers.len(), 4);
        assert!(offers.iter().all(|o| o.price > 0.0 && o.currency == "EUR"));
        assert!(offers.iter().all(|o| o.from == "IST" && o.to == "AMM"));
        assert!(offers.iter().all(|o| o.date == "2027-01-14"));
        let prices: Vec<f64> = offers.iter().map(|o| o.price).collect();
        assert_eq!(prices, vec![337.0, 417.0, 572.0, 581.0]);
    }

    #[test]
    fn a_connecting_itinerary_counts_its_stops_and_names_both_carriers() {
        let root = captured();
        let offers = offers(&root, "IST", "AMM", "2027-01-14", "EUR");
        let via_athens = offers.iter().find(|o| o.price == 417.0).unwrap();
        assert_eq!(via_athens.stops, 1);
        assert_eq!(via_athens.carrier, "Turkish Airlines+Aegean");
        assert_eq!(via_athens.route, "IST-ATH>ATH-AMM");
        assert_eq!(via_athens.flight, "TK1845,A3940");
    }

    #[test]
    fn a_non_stop_is_one_leg_and_a_carrier_that_names_itself() {
        let root = captured();
        let rj = offers(&root, "IST", "AMM", "2027-01-14", "EUR")
            .into_iter()
            .find(|o| o.price == 572.0)
            .unwrap();
        assert_eq!(rj.stops, 0);
        assert_eq!(rj.carrier, "Royal Jordanian");
        assert_eq!(rj.route, "IST-AMM");
    }

    #[test]
    fn a_page_without_the_literal_yields_nothing_rather_than_a_guess() {
        assert!(parse("<html>consent wall</html>", "IST", "AMM", "2027-01-14", "EUR").is_empty());
        assert!(results_json("{\"data\": []}").is_none());
    }

    #[test]
    fn the_literal_is_cut_out_whole() {
        let html = r#"AF_initDataCallback({key: 'ds:1', data: [[7], 8]})"#;
        let json = results_json(html).unwrap();
        // `data: [[7], 8]` -> the outer array is kept whole, so [0] is [7].
        assert_eq!(json.idx(0).unwrap().idx(0).unwrap().as_f64(), Some(7.0));
        assert_eq!(json.idx(1).unwrap().as_f64(), Some(8.0));
    }

    #[test]
    fn a_bracket_inside_a_string_does_not_end_the_literal() {
        let html = r#"AF_initDataCallback({key: 'ds:1', data: [["a]b"], 7]})"#;
        let json = results_json(html).unwrap();
        assert_eq!(json.idx(0).unwrap().idx(0).unwrap().as_str(), Some("a]b"));
    }
}
