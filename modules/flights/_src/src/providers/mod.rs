//! Providers, one per endpoint. A provider answers one job: one origin, one
//! destination, one date. Everything it returns is normalised into an
//! `Offer`, so the selector never learns which endpoint a fare came from.
//!
//! Adding one: a new file here, a fixture in `../../fixtures`, a test that
//! parses it, and a line in `all`.

pub mod googleflights;
pub mod ryanair;
pub mod serpapi;
pub mod stub;

use crate::model::{Job, Offer, Vantage};

pub trait Provider: Sync {
    fn name(&self) -> &'static str;
    /// What this endpoint needs from the environment, if anything.
    fn needs(&self) -> &'static [&'static str] {
        &[]
    }
    /// Whether a scan picks this provider up on its own. The stub answers with
    /// no network at all, so it is chosen by `--stub` and never by default:
    /// a real scan that quietly included invented fares would report a price
    /// nobody can book.
    fn auto(&self) -> bool {
        true
    }
    fn fetch(&self, job: &Job, v: &Vantage) -> Result<Vec<Offer>, String>;
}

/// Every provider the binary can run, in reporting order.
pub fn all() -> Vec<Box<dyn Provider>> {
    vec![
        // First, because it is the only one that needs nothing and covers
        // every carrier: a corridor with no key configured still answers.
        Box::new(googleflights::GoogleFlights),
        Box::new(ryanair::Ryanair),
        Box::new(serpapi::SerpApi),
        Box::new(stub::Stub),
    ]
}

pub fn by_name(name: &str) -> Option<Box<dyn Provider>> {
    all().into_iter().find(|p| p.name() == name)
}

/// The providers a scan picks up on its own: those marked `auto` whose
/// credentials are present, so a scan degrades to what it can actually reach
/// instead of failing as a whole.
pub fn available() -> Vec<Box<dyn Provider>> {
    all()
        .into_iter()
        .filter(|p| p.auto())
        .filter(|p| p.needs().iter().all(|k| std::env::var(k).is_ok_and(|v| !v.is_empty())))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_stub_is_never_picked_up_by_a_real_scan() {
        assert!(!available().iter().any(|p| p.name() == "stub"));
    }

    #[test]
    fn a_provider_that_needs_a_key_is_not_available_without_one() {
        std::env::remove_var("SERPAPI_KEY");
        assert!(!available().iter().any(|p| p.name() == "serpapi"));
    }

    #[test]
    fn every_named_provider_is_in_all() {
        for p in all() {
            assert!(by_name(p.name()).is_some());
        }
    }
}
