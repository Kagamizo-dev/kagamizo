//! Selection: the module's whole point is that the cheapest fare is chosen
//! correctly, so the choice is a pure function over a list and is tested as
//! one — no network, no clock, no ordering left to the caller.

use crate::model::Offer;

pub fn key(o: &Offer) -> String {
    format!(
        "{}|{}|{}|{}|{}|{}|{}|{:.2}",
        o.from, o.to, o.date, o.carrier, o.stops, o.route, o.flight, o.price
    )
}

/// Drop repeats, keeping one offer per identity.
pub fn dedupe(offers: &[Offer]) -> Vec<Offer> {
    let mut seen = std::collections::BTreeSet::new();
    let mut out = Vec::new();
    for o in offers {
        if seen.insert(key(o)) {
            out.push(o.clone());
        }
    }
    out
}

/// Cheapest first. Ties break on the identity, so the order is total and the
/// same input always produces the same output.
pub fn by_price(offers: &[Offer]) -> Vec<Offer> {
    let mut v: Vec<Offer> = offers.to_vec();
    v.sort_by(|a, b| a.price.total_cmp(&b.price).then_with(|| key(a).cmp(&key(b))));
    v
}

/// The cheapest offer on every route, which is the question "where should I
/// fly from, and on which day" — not "what is cheapest on the day I picked".
pub fn cheapest_per_route(offers: &[Offer]) -> Vec<Offer> {
    let mut best: std::collections::BTreeMap<String, Offer> = std::collections::BTreeMap::new();
    for o in by_price(offers) {
        // Grouped by the pair, not the destination: SAW-AMM and IST-AMM are
        // different journeys at different prices, and merging them would hide
        // the cheaper origin the scan exists to find.
        best.entry(format!("{}->{}", o.from, o.to)).or_insert_with(|| o.clone());
    }
    best.into_values().collect()
}

/// Keep what is at or under a ceiling.
pub fn within(offers: &[Offer], ceiling: Option<f64>) -> Vec<Offer> {
    match ceiling {
        None => offers.to_vec(),
        Some(c) => offers.iter().filter(|o| o.price <= c).cloned().collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn offer(from: &str, to: &str, date: &str, price: f64, carrier: &str) -> Offer {
        Offer {
            price,
            currency: "EUR".into(),
            from: from.into(),
            to: to.into(),
            date: date.into(),
            carrier: carrier.into(),
            stops: 0,
            route: format!("{from}-{to}"),
            flight: format!("{carrier}1"),
        }
    }

    fn grid() -> Vec<Offer> {
        vec![
            offer("IST", "AMM", "2027-01-11", 149.0, "PC"),
            offer("AMM", "AQJ", "2027-01-11", 40.0, "RJ"),
            offer("IST", "AMM", "2027-01-12", 120.0, "TK"),
            offer("IST", "AMM", "2027-01-12", 120.0, "TK"),
            offer("SAW", "AMM", "2027-01-11", 99.0, "PC"),
            offer("IST", "AQJ", "2027-01-13", 210.0, "TK"),
        ]
    }

    #[test]
    fn dedupe_drops_only_exact_repeats() {
        assert_eq!(dedupe(&grid()).len(), 5);
    }

    #[test]
    fn by_price_is_cheapest_first_and_deterministic() {
        let sorted = by_price(&grid());
        assert_eq!(sorted[0].price, 40.0);
        assert!(sorted.windows(2).all(|w| w[0].price <= w[1].price));
        assert_eq!(by_price(&grid()), sorted);
    }

    #[test]
    fn cheapest_per_route_picks_the_best_day_on_each_route() {
        let best = cheapest_per_route(&grid());
        // Four distinct pairs: IST-AMM, SAW-AMM, IST-AQJ, AMM-AQJ.
        assert_eq!(best.len(), 4);
        let ista = best.iter().find(|o| o.from == "IST" && o.to == "AMM").unwrap();
        let sawa = best.iter().find(|o| o.from == "SAW" && o.to == "AMM").unwrap();
        let aqj = best.iter().find(|o| o.to == "AQJ" && o.from == "IST").unwrap();
        assert_eq!((ista.price, ista.date.as_str()), (120.0, "2027-01-12"));
        assert_eq!((sawa.price, sawa.carrier.as_str()), (99.0, "PC"));
        assert_eq!(aqj.price, 210.0);
    }

    #[test]
    fn cheapest_per_route_never_exceeds_every_offer_on_that_route() {
        let all = by_price(&grid());
        for best in cheapest_per_route(&grid()) {
            for o in all.iter().filter(|o| o.from == best.from && o.to == best.to) {
                assert!(best.price <= o.price, "{} beat {} on {}", best.price, o.price, best.to);
            }
        }
    }

    #[test]
    fn within_keeps_the_ceiling() {
        assert_eq!(within(&grid(), Some(99.0)).len(), 2);
        assert_eq!(within(&grid(), None).len(), 6);
    }
}
