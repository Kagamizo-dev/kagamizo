//! Google Flights, through SerpAPI: the only provider here that covers every
//! carrier on a route, which is what a corridor without a dominant low-cost
//! airline needs.
//!
//! Unlike the fare finder this answers one origin-destination-date per call and
//! sorts by price (`sort_by=2`), so the grid is what makes a sweep out of it.
//! It needs `SERPAPI_KEY`; without it the scan simply runs the other providers.

use crate::json::Json;
use crate::model::{Job, Offer, Vantage};
use crate::providers::Provider;
use crate::transport;

pub const ENDPOINT: &str = "https://serpapi.com/search.json";

pub struct SerpApi;

impl Provider for SerpApi {
    fn name(&self) -> &'static str {
        "serpapi"
    }

    fn needs(&self) -> &'static [&'static str] {
        &["SERPAPI_KEY"]
    }

    fn fetch(&self, job: &Job, v: &Vantage) -> Result<Vec<Offer>, String> {
        let key = std::env::var("SERPAPI_KEY").map_err(|_| "SERPAPI_KEY is not set".to_string())?;
        let params = vec![
            ("engine", "google_flights".to_string()),
            ("departure_id", job.from.clone()),
            ("arrival_id", job.to.clone()),
            ("outbound_date", job.date.clone()),
            ("currency", v.currency.to_string()),
            ("hl", v.hl.to_string()),
            ("gl", v.gl.to_string()),
            // One way, cheapest first.
            ("type", "2".to_string()),
            ("sort_by", "2".to_string()),
            ("adults", "1".to_string()),
            // SerpAPI types this as 1 = non-stop only.
            ("stops", if job.nonstop { "1" } else { "0" }.to_string()),
            ("api_key", key),
        ];
        let body = transport::get_ok(ENDPOINT, &params, &[], 45, v.proxy.as_deref())?;
        let json = Json::parse(&body)?;
        if let Some(err) = json.get("error").and_then(|j| j.as_str()) {
            return Err(format!("serpapi: {err}"));
        }
        Ok(parse(&json, &job.from, &job.to, &job.date, &v.currency))
    }
}

/// Read a Google Flights answer into offers. `best_flights` and
/// `other_flights` are the same shape and are read the same way: the split is
/// Google's ranking, not a difference in the data.
pub fn parse(root: &Json, from: &str, to: &str, date: &str, currency: &str) -> Vec<Offer> {
    let mut out = Vec::new();
    for key in ["best_flights", "other_flights"] {
        let groups = root.get(key).map(|j| j.arr_or_empty()).unwrap_or(&[]);
        for g in groups {
            let Some(price) = g.get("price").and_then(|j| j.as_f64()) else {
                continue;
            };
            let legs = g.get("flights").map(|j| j.arr_or_empty()).unwrap_or(&[]);
            if legs.is_empty() {
                continue;
            }
            let mut carriers: Vec<String> = Vec::new();
            let mut numbers: Vec<String> = Vec::new();
            let mut airports: Vec<String> = Vec::new();
            for leg in legs {
                if let Some(a) = leg.get("airline").and_then(|j| j.as_str()) {
                    if !carriers.iter().any(|c| c == a) {
                        carriers.push(a.to_string());
                    }
                }
                if let Some(n) = leg.get("flight_number").and_then(|j| j.as_str()) {
                    numbers.push(n.to_string());
                }
                let dep = leg
                    .path(&["departure_airport", "id"])
                    .and_then(|j| j.as_str());
                let arr = leg
                    .path(&["arrival_airport", "id"])
                    .and_then(|j| j.as_str());
                if let (Some(d), Some(a)) = (dep, arr) {
                    airports.push(format!("{d}-{a}"));
                }
            }
            out.push(Offer {
                price,
                currency: currency.to_string(),
                from: from.to_string(),
                to: to.to_string(),
                date: date.to_string(),
                carrier: if carriers.is_empty() {
                    "?".to_string()
                } else {
                    carriers.join("+")
                },
                stops: legs.len().saturating_sub(1),
                route: airports.join(">"),
                flight: numbers.join(","),
            });
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const FIXTURE: &str = include_str!("../../fixtures/serpapi-flights.json");

    #[test]
    fn parses_both_lists_into_offers() {
        let root = Json::parse(FIXTURE).unwrap();
        let offers = parse(&root, "IST", "AMM", "2027-01-14", "EUR");
        assert_eq!(offers.len(), 3);
        assert!(offers.iter().all(|o| o.from == "IST" && o.to == "AMM"));
        assert!(offers.iter().all(|o| o.date == "2027-01-14"));
    }

    #[test]
    fn a_one_leg_itinerary_has_no_stops() {
        let root = Json::parse(FIXTURE).unwrap();
        let nonstop = parse(&root, "IST", "AMM", "2027-01-14", "EUR")
            .into_iter()
            .find(|o| o.carrier.contains("Royal Jordanian"))
            .unwrap();
        assert_eq!(nonstop.stops, 0);
        assert_eq!(nonstop.route, "IST-AMM");
    }

    #[test]
    fn a_two_leg_itinerary_counts_one_stop_and_keeps_both_carriers() {
        let root = Json::parse(FIXTURE).unwrap();
        let one_stop = parse(&root, "IST", "AMM", "2027-01-14", "EUR")
            .into_iter()
            .find(|o| o.stops == 1)
            .unwrap();
        assert_eq!(one_stop.carrier, "flydubai+Royal Jordanian");
        assert_eq!(one_stop.route, "IST-DXB>DXB-AMM");
        assert_eq!(one_stop.flight, "FZ 754,RJ 615");
    }

    #[test]
    fn an_error_body_is_not_read_as_offers() {
        let root = Json::parse(r#"{"error":"Invalid API key"}"#).unwrap();
        assert!(parse(&root, "IST", "AMM", "2027-01-14", "EUR").is_empty());
    }
}
