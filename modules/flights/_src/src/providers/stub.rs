//! A provider that answers without a network, so a scan can be exercised end
//! to end — fanout, dedupe, per-route selection, the report — on a machine with
//! no credentials. It is deterministic in the job, not random, so a test that
//! covers the whole pipeline is reproducible.
//!
//! It is never a source of prices: the report marks it, and `--stub` refuses to
//! run beside a real provider.

use crate::model::{Job, Offer, Vantage};
use crate::providers::Provider;

pub struct Stub;

impl Provider for Stub {
    fn name(&self) -> &'static str {
        "stub"
    }

    fn auto(&self) -> bool {
        false
    }

    fn fetch(&self, job: &Job, v: &Vantage) -> Result<Vec<Offer>, String> {
        Ok(offers(job, &v.currency))
    }
}

fn hash(s: &str) -> u64 {
    let mut h: u64 = 0xcbf29ce484222325;
    for b in s.as_bytes() {
        h ^= *b as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    h
}

pub fn offers(job: &Job, currency: &str) -> Vec<Offer> {
    let seed = hash(&format!("{}{}{}", job.from, job.to, job.date));
    let carriers = ["PC", "TK", "RJ", "VF"];
    (0..3)
        .map(|i| {
            let price = 78.0 + (seed % 260) as f64 + (i as f64) * 37.0;
            let carrier = carriers[((seed as usize / (i + 1)) + i) % carriers.len()];
            Offer {
                price: (price * 100.0).round() / 100.0,
                currency: currency.to_string(),
                from: job.from.clone(),
                to: job.to.clone(),
                date: job.date.clone(),
                carrier: carrier.to_string(),
                stops: i,
                route: format!("{}-{}", job.from, job.to),
                flight: format!("{carrier}{}", 100 + (seed + i as u64) % 800),
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn job(date: &str) -> Job {
        Job {
            provider: "stub".into(),
            from: "IST".into(),
            to: "AMM".into(),
            date: date.into(),
            nonstop: false,
        }
    }

    #[test]
    fn the_same_job_always_prices_the_same() {
        assert_eq!(offers(&job("2027-01-14"), "EUR"), offers(&job("2027-01-14"), "EUR"));
    }

    #[test]
    fn a_different_day_prices_differently() {
        assert_ne!(offers(&job("2027-01-14"), "EUR"), offers(&job("2027-01-15"), "EUR"));
    }

    #[test]
    fn every_offer_names_the_job_it_answers() {
        for o in offers(&job("2027-01-14"), "EUR") {
            assert_eq!((o.from.as_str(), o.to.as_str(), o.date.as_str()), ("IST", "AMM", "2027-01-14"));
        }
    }
}
