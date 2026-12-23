//! Ryanair's fare-finder: the cheapest one-way fare from one airport to every
//! airport it serves, over a date window.
//!
//! It is the one endpoint here that answers a *sweep* rather than a query: one
//! call covers every destination and every day in the window, which is why its
//! response shape is a list of cities and not a list of flights. The fixture in
//! `../../fixtures/ryanair-fares.json` is a real response, captured
//! 2026-12-21, and the test parses it.

use crate::json::Json;
use crate::model::{Job, Offer, Vantage};
use crate::providers::Provider;
use crate::transport;

pub const ENDPOINT: &str = "https://services-api.ryanair.com/farfnd/v4/oneWayFares";

pub struct Ryanair;

impl Provider for Ryanair {
    fn name(&self) -> &'static str {
        "ryanair"
    }

    fn fetch(&self, job: &Job, v: &Vantage) -> Result<Vec<Offer>, String> {
        // A one-day window is the scan's unit of work; the endpoint wants a
        // range, so from and to are the same day.
        let params = vec![
            ("departureAirportIataCode", job.from.clone()),
            ("outboundDepartureDateFrom", job.date.clone()),
            ("outboundDepartureDateTo", job.date.clone()),
            ("market", "en-gb".to_string()),
            ("currency", v.currency.to_lowercase()),
        ];
        let body = transport::get_ok(ENDPOINT, &params, &[], 30, v.proxy.as_deref())?;
        let json = Json::parse(&body)?;
        Ok(parse(&json, &job.to, &v.currency))
    }
}

/// Read a fare-finder response into offers, keeping only the destination the
/// job asked for — the endpoint answers for all of them.
pub fn parse(root: &Json, wanted_to: &str, currency: &str) -> Vec<Offer> {
    let mut out = Vec::new();
    for fare in root.get("fares").map(|j| j.arr_or_empty()).unwrap_or(&[]) {
        let Some(ob) = fare.get("outbound") else { continue };
        let from = ob
            .path(&["departureAirport", "iataCode"])
            .and_then(|j| j.as_str())
            .unwrap_or("?");
        let to = ob
            .path(&["arrivalAirport", "iataCode"])
            .and_then(|j| j.as_str())
            .unwrap_or("?");
        if wanted_to != "?" && to != wanted_to {
            continue;
        }
        let price = ob.path(&["price", "value"]).and_then(|j| j.as_f64());
        let cur = ob
            .path(&["price", "currencyCode"])
            .and_then(|j| j.as_str())
            .unwrap_or(currency);
        let date = ob
            .get("departureDate")
            .and_then(|j| j.as_str())
            .map(|s| s.chars().take(10).collect::<String>())
            .unwrap_or_default();
        let flight = ob
            .get("flightNumber")
            .and_then(|j| j.as_str())
            .unwrap_or("")
            .to_string();
        if let Some(price) = price {
            out.push(Offer {
                price,
                currency: cur.to_string(),
                from: from.to_string(),
                to: to.to_string(),
                date,
                carrier: "FR".to_string(),
                // The fare finder only ever quotes non-stop fares.
                stops: 0,
                route: format!("{from}-{to}"),
                flight,
            });
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const FIXTURE: &str = include_str!("../../fixtures/ryanair-fares.json");

    #[test]
    fn parses_the_captured_fare_finder_response() {
        let root = Json::parse(FIXTURE).unwrap();
        let all = parse(&root, "?", "EUR");
        assert!(!all.is_empty(), "the fixture holds fares");
        let first = &all[0];
        assert_eq!(first.currency, "EUR");
        assert_eq!(first.carrier, "FR");
        assert_eq!(first.stops, 0);
        assert_eq!(first.date.len(), 10);
        assert!(first.price > 0.0);
    }

    #[test]
    fn keeps_only_the_destination_the_job_asked_for() {
        let root = Json::parse(FIXTURE).unwrap();
        let bhx = parse(&root, "BHX", "EUR");
        assert_eq!(bhx.len(), 1);
        assert_eq!(bhx[0].to, "BHX");
        assert_eq!(bhx[0].flight, "FR660");
        assert_eq!(bhx[0].price, 14.99);
    }

    #[test]
    fn a_destination_that_is_not_served_yields_nothing() {
        let root = Json::parse(FIXTURE).unwrap();
        assert!(parse(&root, "AMM", "EUR").is_empty());
    }

    #[test]
    fn an_empty_fare_list_is_not_an_error() {
        // The same endpoint, queried a year out, answers this shape.
        let root = Json::parse(r#"{"fares":[],"size":0,"nextPage":null}"#).unwrap();
        assert!(parse(&root, "AMM", "EUR").is_empty());
    }
}
