//! flights — the fares a scan can actually reach, as one typed surface.
//!
//! The module exists because a corridor without a dominant low-cost carrier
//! (Türkiye to Jordan is one: Turkish and Royal Jordanian fly it non-stop, and
//! the cheaper answers are Pegasus and AJet out of the second airport, or a
//! Gulf connection) cannot be priced by asking one airline. The question is a
//! grid — several origins, several destinations, several days — and the answer
//! is the cheapest point of that grid plus the cheapest point of every route.
//!
//! Layering:
//!
//!   `json`       a reader, so the crate has no dependencies
//!   `model`      `Offer` and `Job`: what a provider returns, what it answers
//!   `providers`  one file per endpoint, each normalising into `Offer`
//!   `select`     dedupe and the cheapest-per-route choice, pure and tested
//!   `transport`  curl as a subprocess, and the thread fanout over the grid
//!   `report`     the two tables the command prints
//!
//! Nothing above `providers` knows which endpoint a fare came from, which is
//! what lets a provider be added without touching the selection or the report.

pub mod hops;
pub mod json;
pub mod model;
pub mod providers;
pub mod report;
pub mod select;
pub mod transport;

use model::{Job, Offer, Query, Vantage};

/// The whole scan: build the grid, ask every provider at every point in
/// parallel, then select. Returns the offers, and the failures separately —
/// a job that failed is reported, never silently dropped.
pub fn scan(
    query: &Query,
    vantage: &Vantage,
    providers: &[Box<dyn providers::Provider>],
) -> (Vec<Offer>, Vec<String>) {
    let mut jobs = Vec::new();
    for p in providers {
        for (from, to, date) in Query::grid(&query.origins, &query.destinations, &query.dates) {
            jobs.push(Job {
                provider: p.name().to_string(),
                from,
                to,
                date,
                nonstop: false,
            });
        }
    }

    let results = transport::parallel(jobs, query.jobs, |job| {
        let provider = providers
            .iter()
            .find(|p| p.name() == job.provider)
            .expect("a job only names a provider in the list");
        let answer = provider.fetch(&job, vantage);
        (job, answer)
    });

    let mut offers = Vec::new();
    let mut failures = Vec::new();
    for (job, answer) in results {
        match answer {
            Ok(mut os) => offers.append(&mut os),
            Err(e) => failures.push(format!("{}: {}", job.route(), e)),
        }
    }
    (offers, failures)
}
