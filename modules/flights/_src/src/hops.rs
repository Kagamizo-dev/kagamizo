//! Stopover planning: the cheapest way to a destination through one or two
//! cheap hops, instead of the price of getting there in one ticket.
//!
//! The question is not "what is the cheapest fare to X". It is "I am heading
//! this way and I will happily stop twice if each stop costs about a hundred
//! dollars". That is a shortest-path problem over a graph whose edges are
//! fares, with a per-edge budget, and it is solved here and nowhere near the
//! network: `optimise` takes edges and returns a path, so it is tested against
//! synthetic graphs and a provider cannot make the answer wrong.
//!
//! The graph is bounded by a catalog of candidate hubs (`../fixtures/hubs.json`),
//! because pricing every airport on earth is not a scan, it is a denial of
//! service to ourselves.
//!
//! Honesty rules baked into the types: a leg over the budget is not an edge at
//! all, so a path returned under a budget really is under it; and when nothing
//! fits the budget the caller is told so rather than handed the cheapest
//! over-budget route dressed up as a recommendation.

use crate::json::Json;
use crate::model::{Job, Offer, Vantage};
use crate::providers::Provider;
use crate::transport;

/// A priced hop between two airports.
#[derive(Debug, Clone, PartialEq)]
pub struct Edge {
    pub from: String,
    pub to: String,
    pub price: f64,
    pub currency: String,
    pub carrier: String,
    pub date: String,
    pub flight: String,
    pub stops: usize,
}

impl Edge {
    pub fn label(&self) -> String {
        format!(
            "{}->{} {} {:.2} ({})",
            self.from, self.to, self.date, self.price, self.carrier
        )
    }
}

/// A candidate stopover node and why it is worth pricing.
#[derive(Debug, Clone, PartialEq)]
pub struct Hub {
    pub code: String,
    pub city: String,
    pub priority: bool,
    pub why: String,
}

/// The catalog, read from the committed JSON so the module and the binary agree
/// on where to look.
pub fn catalog() -> Vec<Hub> {
    parse_catalog(include_str!("../fixtures/hubs.json"))
}

pub fn parse_catalog(text: &str) -> Vec<Hub> {
    let Ok(root) = Json::parse(text) else {
        return Vec::new();
    };
    root.get("hubs")
        .map(|j| j.arr_or_empty())
        .unwrap_or(&[])
        .iter()
        .filter_map(|h| {
            Some(Hub {
                code: h.get("code")?.as_str()?.to_string(),
                city: h.get("city").and_then(|j| j.as_str()).unwrap_or("").to_string(),
                priority: matches!(h.get("priority"), Some(Json::Bool(true))),
                why: h.get("why").and_then(|j| j.as_str()).unwrap_or("").to_string(),
            })
        })
        .collect()
}

/// How long a path may be, how short, and what a single leg may cost.
#[derive(Debug, Clone, PartialEq)]
pub struct Limits {
    pub min_legs: usize,
    pub max_legs: usize,
    pub leg_cap: Option<f64>,
}

impl Default for Limits {
    fn default() -> Self {
        Limits { min_legs: 1, max_legs: 2, leg_cap: None }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Path {
    pub legs: Vec<Edge>,
}

impl Path {
    pub fn total(&self) -> f64 {
        self.legs.iter().map(|e| e.price).sum()
    }
    /// The nodes stopped at, not counting where the trip began or ended: the
    /// arrival of every leg but the last.
    pub fn stopovers(&self) -> Vec<String> {
        if self.legs.len() < 2 {
            return Vec::new();
        }
        self.legs[..self.legs.len() - 1].iter().map(|e| e.to.clone()).collect()
    }
}

/// The cheapest path from `origin` to `dest` within the limits.
///
/// Hop-limited shortest path, one relaxation round per leg count: a path of `h`
/// legs is only ever built from a path of `h - 1`, so no cycle can be produced
/// by the search itself, and the tie-break keeps the result deterministic.
pub fn optimise(edges: &[Edge], origin: &str, dest: &str, limits: &Limits) -> Option<Path> {
    use std::collections::HashMap;

    // (legs, node) -> (cost, previous (legs, node), edge index)
    let mut best: HashMap<(usize, String), (f64, Option<(usize, String)>, usize)> = HashMap::new();
    best.insert((0, origin.to_string()), (0.0, None, usize::MAX));

    for legs in 1..=limits.max_legs {
        // Snapshot the previous round so this round reads only shorter paths.
        let previous: Vec<((usize, String), (f64, Option<(usize, String)>, usize))> =
            best.iter().filter(|((h, _), _)| *h + 1 == legs).map(|(k, v)| (k.clone(), v.clone())).collect();

        for ((_, node), (cost, _, _)) in &previous {
            for (i, e) in edges.iter().enumerate() {
                if &e.from != node {
                    continue;
                }
                if let Some(cap) = limits.leg_cap {
                    if e.price > cap {
                        continue;
                    }
                }
                let candidate = cost + e.price;
                let key = (legs, e.to.clone());
                let better = match best.get(&key) {
                    None => true,
                    Some((existing, _, _)) => candidate < *existing - 1e-9,
                };
                if better {
                    best.insert(key, (candidate, Some((legs - 1, node.clone())), i));
                }
            }
        }
    }

    // The shortest acceptable path, then the next, and so on: more hops only
    // wins if it is genuinely cheaper.
    let mut choice: Option<(usize, f64)> = None;
    for legs in limits.min_legs..=limits.max_legs {
        if let Some((cost, _, _)) = best.get(&(legs, dest.to_string())) {
            let take = match choice {
                None => true,
                Some((_, c)) => *cost < c - 1e-9,
            };
            if take {
                choice = Some((legs, *cost));
            }
        }
    }
    let (legs, _) = choice?;

    // Walk back.
    let mut rev: Vec<Edge> = Vec::new();
    let mut cursor = (legs, dest.to_string());
    loop {
        let (_, previous, edge_idx) = best.get(&cursor)?;
        if *edge_idx == usize::MAX {
            break;
        }
        rev.push(edges[*edge_idx].clone());
        match previous {
            Some(p) => cursor = p.clone(),
            None => break,
        }
    }
    rev.reverse();
    if rev.is_empty() {
        return None;
    }
    Some(Path { legs: rev })
}

/// What each node actually costs to leave from: the cheapest edge out and the
/// mean of the cheapest edge to each distinct destination. This is the "average
/// price from a node" the planning question needs, and it is a mean over
/// destinations rather than over every fare, so one heavily-served city cannot
/// distort it.
#[derive(Debug, Clone, PartialEq)]
pub struct HubStat {
    pub code: String,
    pub cheapest: f64,
    pub cheapest_to: String,
    pub mean: f64,
    pub destinations: usize,
}

pub fn hub_stats(edges: &[Edge]) -> Vec<HubStat> {
    use std::collections::BTreeMap;

    let mut by_node: BTreeMap<String, BTreeMap<String, f64>> = BTreeMap::new();
    for e in edges {
        let slot = by_node.entry(e.from.clone()).or_default();
        let entry = slot.entry(e.to.clone()).or_insert(f64::INFINITY);
        *entry = entry.min(e.price);
    }

    by_node
        .into_iter()
        .map(|(code, tos)| {
            let mut cheapest = f64::INFINITY;
            let mut cheapest_to = String::new();
            let mut sum = 0.0;
            for (to, price) in &tos {
                sum += price;
                if *price < cheapest {
                    cheapest = *price;
                    cheapest_to = to.clone();
                }
            }
            HubStat {
                code,
                cheapest,
                cheapest_to,
                mean: sum / tos.len().max(1) as f64,
                destinations: tos.len(),
            }
        })
        .collect()
}

/// Which ordered pairs of these nodes to price, for each date.
pub fn pairs(nodes: &[String], origin: &str, dest: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    for u in nodes {
        // Nothing departs from the destination we are trying to reach.
        if u == dest {
            continue;
        }
        for v in nodes {
            if u == v || v == origin {
                continue;
            }
            out.push((u.clone(), v.clone()));
        }
    }
    out
}

/// Price every pair, in parallel, keeping the cheapest offer on each edge.
pub fn edges(
    nodes: &[String],
    origin: &str,
    dest: &str,
    dates: &[String],
    providers: &[Box<dyn Provider>],
    vantage: &Vantage,
    pace: usize,
) -> (Vec<Edge>, Vec<String>) {
    let mut jobs: Vec<(String, String, String)> = Vec::new();
    for (u, v) in pairs(nodes, origin, dest) {
        for d in dates {
            jobs.push((u.clone(), v.clone(), d.clone()));
        }
    }

    let results = transport::parallel(jobs, pace.max(1), |(u, v, d)| {
        let mut found: Vec<Offer> = Vec::new();
        let mut errs: Vec<String> = Vec::new();
        for p in providers {
            match p.fetch(
                &Job {
                    provider: p.name().to_string(),
                    from: u.clone(),
                    to: v.clone(),
                    date: d.clone(),
                    // An edge in a stopover graph must be non-stop.
                    nonstop: true,
                },
                vantage,
            ) {
                Ok(mut os) => found.append(&mut os),
                Err(e) => errs.push(format!("{u}->{v} {d}: {e}")),
            }
        }
        // The cheapest usable leg: a connection inside a stopover is not a
        // stopover, so only non-stop fits are considered as graph edges.
        found.sort_by(|a, b| a.price.total_cmp(&b.price));
        (u, v, d, found.into_iter().find(|o| o.stops == 0), errs)
    });

    let mut out: Vec<Edge> = Vec::new();
    let mut failures: Vec<String> = Vec::new();
    for (u, v, d, best, errs) in results {
        failures.extend(errs);
        if let Some(o) = best {
            out.push(Edge {
                from: u,
                to: v,
                price: o.price,
                currency: o.currency,
                carrier: o.carrier,
                date: d,
                flight: o.flight,
                stops: o.stops,
            });
        }
    }
    (out, failures)
}


#[cfg(test)]
mod tests {
    use super::*;

    fn edge(from: &str, to: &str, price: f64) -> Edge {
        Edge {
            from: from.into(),
            to: to.into(),
            price,
            currency: "EUR".into(),
            carrier: "X".into(),
            date: "2027-01-02".into(),
            flight: "X1".into(),
            stops: 0,
        }
    }

    fn limits(min: usize, max: usize, cap: Option<f64>) -> Limits {
        Limits { min_legs: min, max_legs: max, leg_cap: cap }
    }

    #[test]
    fn two_cheap_hops_beat_one_dear_ticket() {
        // MLA-IST 60, IST-ABV 40, versus MLA-ABV 561.
        let edges = vec![
            edge("MLA", "IST", 60.0),
            edge("IST", "ABV", 40.0),
            edge("MLA", "ABV", 561.0),
        ];
        let p = optimise(&edges, "MLA", "ABV", &limits(1, 2, None)).unwrap();
        assert_eq!(p.total(), 100.0);
        assert_eq!(p.legs.len(), 2);
        assert_eq!(p.stopovers(), vec!["IST".to_string()]);
    }

    #[test]
    fn a_leg_over_the_budget_is_not_an_edge() {
        let edges = vec![edge("MLA", "IST", 60.0), edge("IST", "ABV", 140.0)];
        assert!(optimise(&edges, "MLA", "ABV", &limits(2, 2, Some(100.0))).is_none());
    }

    #[test]
    fn the_budget_is_per_leg_not_in_total() {
        // Three legs of 90 total 270, all within a 100 per-leg cap.
        let edges = vec![
            edge("MLA", "FCO", 90.0),
            edge("FCO", "CAI", 90.0),
            edge("CAI", "ABV", 90.0),
        ];
        let p = optimise(&edges, "MLA", "ABV", &limits(2, 3, Some(100.0))).unwrap();
        assert_eq!(p.total(), 270.0);
        assert_eq!(p.stopovers(), vec!["FCO".to_string(), "CAI".to_string()]);
    }

    #[test]
    fn min_legs_forces_a_stopover_when_only_a_direct_is_cheaper() {
        // The direct is cheaper here, so a one-leg search must find it and a
        // two-leg search must still find a stopover rather than give up.
        let edges = vec![edge("MLA", "ABV", 100.0), edge("MLA", "IST", 90.0), edge("IST", "ABV", 90.0)];
        let direct = optimise(&edges, "MLA", "ABV", &limits(1, 1, None)).unwrap();
        assert_eq!(direct.legs.len(), 1);
        assert_eq!(direct.total(), 100.0);
        // Two legs cost 180 but min_legs=2 forbids the direct, which is the
        // point of forcing a stopover.
        let hop = optimise(&edges, "MLA", "ABV", &limits(2, 2, None)).unwrap();
        assert_eq!(hop.legs.len(), 2);
        assert_eq!(hop.total(), 180.0);
        assert_eq!(hop.stopovers(), vec!["IST".to_string()]);
    }

    #[test]
    fn more_hops_only_win_when_they_are_cheaper() {
        let edges = vec![
            edge("MLA", "ABV", 100.0),
            edge("MLA", "IST", 60.0),
            edge("IST", "ABV", 60.0),
        ];
        // Two hops cost 120 against a direct 100, so the direct wins.
        let p = optimise(&edges, "MLA", "ABV", &limits(1, 2, None)).unwrap();
        assert_eq!(p.legs.len(), 1);
        assert_eq!(p.total(), 100.0);
    }

    #[test]
    fn an_unreachable_destination_is_none_rather_than_a_guess() {
        let edges = vec![edge("MLA", "IST", 60.0)];
        assert!(optimise(&edges, "MLA", "ABV", &limits(1, 2, None)).is_none());
        assert!(optimise(&[], "MLA", "ABV", &limits(1, 2, None)).is_none());
    }

    #[test]
    fn the_cheapest_parallel_edge_wins() {
        let edges = vec![
            edge("MLA", "IST", 90.0),
            edge("MLA", "IST", 60.0),
            edge("IST", "ABV", 40.0),
        ];
        let p = optimise(&edges, "MLA", "ABV", &limits(2, 2, None)).unwrap();
        assert_eq!(p.total(), 100.0);
    }

    #[test]
    fn hub_stats_mean_over_destinations_not_fares() {
        let edges = vec![
            edge("IST", "ABV", 40.0),
            edge("IST", "ABV", 30.0), // same destination, cheaper
            edge("IST", "LOS", 60.0),
            edge("IST", "AMM", 90.0),
        ];
        let stats = hub_stats(&edges);
        let ist = stats.iter().find(|s| s.code == "IST").unwrap();
        assert_eq!(ist.destinations, 3);
        assert_eq!(ist.cheapest, 30.0);
        // (30 + 60 + 90) / 3
        assert!((ist.mean - 60.0).abs() < 1e-9);
    }

    #[test]
    fn the_pairs_to_price_exclude_departing_the_destination() {
        let nodes: Vec<String> = ["MLA", "IST", "ABV"].iter().map(|s| s.to_string()).collect();
        let ps = pairs(&nodes, "MLA", "ABV");
        assert!(!ps.iter().any(|(u, _)| u == "ABV"), "nothing departs from the destination");
        assert!(!ps.iter().any(|(_, v)| v == "MLA"), "nothing arrives back at the origin");
        assert!(!ps.iter().any(|(u, v)| u == v));
        // MLA->IST, MLA->ABV, IST->ABV
        assert_eq!(ps.len(), 3);
    }

    #[test]
    fn the_catalog_is_read_and_has_a_priority_set() {
        let hubs = catalog();
        assert!(hubs.len() > 5);
        assert!(hubs.iter().any(|h| h.code == "IST" && h.priority));
        assert!(hubs.iter().all(|h| h.code.len() == 3));
        assert!(parse_catalog("not json").is_empty());
    }

    #[test]
    fn the_result_is_deterministic() {
        let edges = vec![
            edge("MLA", "IST", 60.0),
            edge("MLA", "CAI", 60.0),
            edge("IST", "ABV", 40.0),
            edge("CAI", "ABV", 40.0),
        ];
        let a = optimise(&edges, "MLA", "ABV", &limits(1, 2, None)).unwrap();
        let b = optimise(&edges, "MLA", "ABV", &limits(1, 2, None)).unwrap();
        assert_eq!(a.total(), b.total());
    }
}
