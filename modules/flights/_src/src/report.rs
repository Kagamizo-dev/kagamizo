//! The two answers the scan is asked for, rendered.
//!
//! The first table is the cheapest points of the grid overall. The second is
//! the useful one: the cheapest point of every route, which is "fly out of
//! which airport, on which day" rather than "what does the day I already chose
//! cost".

use crate::model::Offer;
use crate::select;

fn money(v: f64) -> String {
    format!("{v:.2}")
}

pub fn overall(offers: &[Offer], top: usize) -> String {
    let sorted = select::by_price(offers);
    let mut s = String::new();
    s.push_str(&format!("\n=== CHEAPEST {top} OVERALL ===\n"));
    s.push_str(&format!(
        "{:<8} {:<4} {:<4} {:<4} {:<11} {:<20} {:<5} {}\n",
        "PRICE", "CCY", "FROM", "TO", "DATE", "CARRIER", "STOPS", "ROUTING"
    ));
    for o in sorted.iter().take(top) {
        s.push_str(&format!(
            "{:<8} {:<4} {:<4} {:<4} {:<11} {:<20} {:<5} {}\n",
            money(o.price),
            o.currency,
            o.from,
            o.to,
            o.date,
            truncate(&o.carrier, 20),
            o.stops,
            truncate(&o.route, 40)
        ));
    }
    s
}

pub fn per_route(offers: &[Offer]) -> String {
    let best = select::cheapest_per_route(offers);
    let mut s = String::new();
    s.push_str("\n=== CHEAPEST PER ROUTE (best day found) ===\n");
    s.push_str(&format!(
        "{:<10} {:<8} {:<4} {:<11} {:<20} {:<5} {}\n",
        "ROUTE", "PRICE", "CCY", "DATE", "CARRIER", "STOPS", "FLIGHTS"
    ));
    for o in &best {
        s.push_str(&format!(
            "{:<10} {:<8} {:<4} {:<11} {:<20} {:<5} {}\n",
            format!("{}-{}", o.from, o.to),
            money(o.price),
            o.currency,
            o.date,
            truncate(&o.carrier, 20),
            o.stops,
            truncate(&o.flight, 24)
        ));
    }
    s
}

fn truncate(s: &str, n: usize) -> String {
    if s.chars().count() <= n {
        s.to_string()
    } else {
        s.chars().take(n.saturating_sub(1)).collect::<String>() + "…"
    }
}

/// The same offers as JSON, written by hand because the crate has no
/// serialiser and the shape is four fields deep.
pub fn json(offers: &[Offer]) -> String {
    let items: Vec<String> = select::by_price(offers)
        .iter()
        .map(|o| {
            format!(
                "{{\"price\":{:.2},\"currency\":{},\"from\":{},\"to\":{},\"date\":{},\"carrier\":{},\"stops\":{},\"route\":{},\"flight\":{}}}",
                o.price,
                json_str(&o.currency),
                json_str(&o.from),
                json_str(&o.to),
                json_str(&o.date),
                json_str(&o.carrier),
                o.stops,
                json_str(&o.route),
                json_str(&o.flight)
            )
        })
        .collect();
    format!("[{}]", items.join(",\n "))
}

pub fn json_str(s: &str) -> String {
    let mut out = String::from("\"");
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn o(from: &str, to: &str, price: f64) -> Offer {
        Offer {
            price,
            currency: "EUR".into(),
            from: from.into(),
            to: to.into(),
            date: "2027-01-14".into(),
            carrier: "PC".into(),
            stops: 0,
            route: format!("{from}-{to}"),
            flight: "PC123".into(),
        }
    }

    #[test]
    fn json_round_trips_through_the_modules_own_reader() {
        let offers = vec![o("IST", "AMM", 149.5), o("SAW", "AMM", 99.0)];
        let text = json(&offers);
        let parsed = crate::json::Json::parse(&text).unwrap();
        let arr = parsed.as_arr().unwrap();
        assert_eq!(arr.len(), 2);
        // Sorted by price, so the cheaper one is first.
        assert_eq!(arr[0].get("price").unwrap().as_f64(), Some(99.0));
        assert_eq!(arr[1].get("from").unwrap().as_str(), Some("IST"));
    }

    #[test]
    fn json_escapes_a_quote_in_a_carrier_name() {
        let mut offer = o("IST", "AMM", 1.0);
        offer.carrier = "A\"B".into();
        let text = json(&[offer]);
        assert!(text.contains("\\\"B"));
        assert_eq!(crate::json::Json::parse(&text).unwrap().as_arr().unwrap().len(), 1);
    }

    #[test]
    fn the_tables_name_every_offer_they_show() {
        let offers = vec![o("IST", "AMM", 149.5), o("SAW", "AMM", 99.0)];
        let t = overall(&offers, 8);
        assert!(t.contains("IST") && t.contains("SAW"));
        assert!(t.find("99.00").unwrap() < t.find("149.50").unwrap());
        assert!(per_route(&offers).contains("IST-AMM"));
    }
}

/// Two or more vantages over the same grid, compared.
///
/// The comparison key is the flight itself — route, day, carrier, stops and
/// flight numbers — not the price, because the question is whether the *same*
/// flight is quoted differently. An offer that appears under one vantage and
/// not another is reported as missing rather than as a difference, since
/// absent is not cheaper.
pub fn diff(vantages: &[crate::model::Vantage], results: &[(Vec<Offer>, Vec<String>)]) -> String {
    use std::collections::BTreeMap;

    let mut s = String::new();
    s.push_str("\n=== POINT OF SALE COMPARISON ===\n");
    for (i, v) in vantages.iter().enumerate() {
        s.push_str(&format!("  [{i}] {}\n", v.label()));
    }
    // A spread between two currencies is a conversion, not a point-of-sale
    // difference, and saying so here stops the comparison being read as price
    // discrimination when it is arithmetic.
    let currencies: std::collections::BTreeSet<&str> =
        vantages.iter().map(|v| v.currency.as_str()).collect();
    if currencies.len() > 1 {
        s.push_str(
            "  note: these vantages quote different currencies, so a spread below is a conversion, not a point-of-sale difference\n",
        );
    }

    // key -> price per vantage index
    let mut table: BTreeMap<String, Vec<Option<f64>>> = BTreeMap::new();
    for (i, (offers, _)) in results.iter().enumerate() {
        for o in offers {
            let key = format!(
                "{}->{} {} {} {}stop {}",
                o.from,
                o.to,
                o.date,
                o.carrier.chars().take(16).collect::<String>(),
                o.stops,
                o.flight
            );
            let row = table.entry(key).or_insert_with(|| vec![None; vantages.len()]);
            // One flight can be quoted twice; keep the cheapest per vantage.
            row[i] = Some(match row[i] {
                Some(p) if p <= o.price => p,
                _ => o.price,
            });
        }
    }

    let mut hdr = format!("\n{:<58}", "FLIGHT");
    for (i, _) in vantages.iter().enumerate() {
        hdr.push_str(&format!(" {:>10}", format!("[{i}]")));
    }
    hdr.push_str(&format!(" {:>10}\n", "SPREAD"));
    s.push_str(&hdr);

    let mut differing = 0usize;
    let mut compared = 0usize;
    let mut cheapest_at: Vec<usize> = vec![0; vantages.len()];
    let mut widest = 0.0f64;

    for (key, row) in &table {
        let known: Vec<f64> = row.iter().flatten().copied().collect();
        if known.len() < 2 {
            continue;
        }
        compared += 1;
        let min = known.iter().cloned().fold(f64::INFINITY, f64::min);
        let max = known.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
        let spread = max - min;
        if spread > 0.005 {
            differing += 1;
            widest = widest.max(spread);
        }
        if let Some(win) = row.iter().position(|p| *p == Some(min)) {
            cheapest_at[win] += 1;
        }
        let mut line = format!("{:<58}", key.chars().take(58).collect::<String>());
        for p in row {
            line.push_str(&match p {
                Some(v) => format!(" {v:>10.2}"),
                None => format!(" {:>10}", "-"),
            });
        }
        line.push_str(&format!(" {spread:>10.2}\n"));
        s.push_str(&line);
    }

    s.push_str(&format!(
        "\n{compared} flight(s) priced at two or more vantages; {differing} differ, widest {widest:.2}.\n"
    ));
    for (i, v) in vantages.iter().enumerate() {
        s.push_str(&format!(
            "  cheapest at [{}] {}: {} flight(s)\n",
            i,
            v.name,
            cheapest_at[i]
        ));
    }
    if compared == 0 {
        s.push_str("  nothing was priced twice, so nothing is comparable\n");
    }
    for (i, (_, failures)) in results.iter().enumerate() {
        if !failures.is_empty() {
            s.push_str(&format!("  [{}] {} job(s) failed\n", i, failures.len()));
        }
    }
    s
}

#[cfg(test)]
mod diff_tests {
    use super::*;
    use crate::model::Vantage;

    fn offer(carrier: &str, flight: &str, price: f64) -> Offer {
        Offer {
            price,
            currency: "EUR".into(),
            from: "SAW".into(),
            to: "AMM".into(),
            date: "2027-01-14".into(),
            carrier: carrier.into(),
            stops: 0,
            route: "SAW-AMM".into(),
            flight: flight.into(),
        }
    }

    fn vantages() -> Vec<Vantage> {
        vec![
            Vantage { name: "us".into(), gl: "us".into(), ..Vantage::default() },
            Vantage { name: "tr".into(), gl: "tr".into(), ..Vantage::default() },
        ]
    }

    #[test]
    fn the_same_flight_at_two_prices_is_a_difference() {
        let a = vec![offer("Pegasus", "PC1", 268.0)];
        let b = vec![offer("Pegasus", "PC1", 240.0)];
        let out = diff(&vantages(), &[(a, vec![]), (b, vec![])]);
        assert!(out.contains("1 differ"), "{out}");
        assert!(out.contains("widest 28.00"), "{out}");
        // The cheaper vantage is named as cheapest once.
        assert!(out.contains("cheapest at [1] tr: 1 flight(s)"), "{out}");
    }

    #[test]
    fn the_same_flight_at_the_same_price_is_not_a_difference() {
        let a = vec![offer("Pegasus", "PC1", 268.0)];
        let b = vec![offer("Pegasus", "PC1", 268.0)];
        let out = diff(&vantages(), &[(a, vec![]), (b, vec![])]);
        assert!(out.contains("0 differ"), "{out}");
    }

    #[test]
    fn a_flight_only_one_vantage_sells_is_not_compared() {
        let a = vec![offer("Pegasus", "PC1", 268.0), offer("AJet", "VF9", 214.0)];
        let b = vec![offer("Pegasus", "PC1", 268.0)];
        let out = diff(&vantages(), &[(a, vec![]), (b, vec![])]);
        assert!(out.contains("1 flight(s) priced at two or more"), "{out}");
    }

    #[test]
    fn a_price_repeated_within_one_vantage_keeps_the_cheaper() {
        let a = vec![offer("Pegasus", "PC1", 268.0), offer("Pegasus", "PC1", 250.0)];
        let b = vec![offer("Pegasus", "PC1", 240.0)];
        let out = diff(&vantages(), &[(a, vec![]), (b, vec![])]);
        assert!(out.contains("widest 10.00"), "{out}");
    }

    #[test]
    fn nothing_priced_twice_says_so() {
        let out = diff(&vantages(), &[(vec![], vec![]), (vec![], vec![])]);
        assert!(out.contains("nothing is comparable"), "{out}");
    }
}

/// Which weekdays a direct flight actually operates, derived from the dates an
/// endpoint prices rather than from a published timetable.
///
/// The derivation is deliberately conservative. A weekday counts as operating
/// only when at least half the samples on that weekday returned a non-stop, so
/// a single stray date cannot invent a schedule and one gap cannot erase it.
/// Absence is treated as absence of a *priced* direct flight, not of the flight
/// itself: an airline can operate a schedule that no fare is currently filed
/// for, and this report says so rather than pretending to know the timetable.
pub const WEEKDAYS: [&str; 7] = ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"];

/// Sakamoto's day of week: 0 is Sunday.
pub fn weekday(y: i64, m: u32, d: u32) -> usize {
    const T: [i64; 12] = [0, 3, 2, 5, 0, 3, 5, 1, 4, 6, 2, 4];
    let y = if m < 3 { y - 1 } else { y };
    let idx = ((m - 1) as usize).min(11);
    (((y + y / 4 - y / 100 + y / 400 + T[idx] + d as i64) % 7 + 7) % 7) as usize
}

pub fn weekday_of(date: &str) -> Option<usize> {
    let mut p = date.split('-');
    let y: i64 = p.next()?.parse().ok()?;
    let m: u32 = p.next()?.parse().ok()?;
    let d: u32 = p.next()?.parse().ok()?;
    Some(weekday(y, m, d))
}

pub fn schedule(offers: &[Offer], weeks: usize) -> String {
    use std::collections::BTreeMap;

    // (route, carrier) -> per weekday: (samples seen, direct samples, min price)
    type Cell = (usize, usize, f64);
    let mut cal: BTreeMap<(String, String), [Option<Cell>; 7]> = BTreeMap::new();
    let mut dates_seen: std::collections::BTreeSet<String> = std::collections::BTreeSet::new();

    for o in offers {
        let Some(wd) = weekday_of(&o.date) else { continue };
        dates_seen.insert(o.date.clone());
        let entry = cal
            .entry((format!("{}-{}", o.from, o.to), o.carrier.clone()))
            .or_insert([None; 7]);
        let cell = entry[wd].get_or_insert((0, 0, f64::INFINITY));
        cell.0 += 1; // direct samples on this weekday
        cell.1 = 1;
        cell.2 = cell.2.min(o.price);
    }

    let mut s = String::new();
    s.push_str(&format!(
        "\n=== DIRECT-FLIGHT CALENDAR ({} week(s), {} date(s) priced) ===\n",
        weeks,
        dates_seen.len()
    ));
    s.push_str(&format!("{:<10} {:<20}", "ROUTE", "CARRIER"));
    for d in WEEKDAYS {
        s.push_str(&format!(" {:>8}", d));
    }
    s.push_str(&format!(" {:>9}\n", "CHEAPEST"));

    let mut shown = 0;
    for ((route, carrier), days) in &cal {
        s.push_str(&format!("{:<10} {:<20}", route, carrier.chars().take(20).collect::<String>()));
        let mut cheapest = f64::INFINITY;
        // At least half the samples on a weekday must have priced a non-stop,
        // so one stray date cannot invent a schedule.
        let need = (weeks.max(1) + 1) / 2;
        for cell in days.iter() {
            match cell {
                Some((seen, _, price)) if *seen >= need => {
                    cheapest = cheapest.min(*price);
                    s.push_str(&format!(" {:>8.2}", price));
                }
                _ => s.push_str(&format!(" {:>8}", "-")),
            }
        }
        if cheapest.is_finite() {
            s.push_str(&format!(" {:>9.2}\n", cheapest));
        } else {
            s.push_str(&format!(" {:>9}\n", "-"));
        }
        shown += 1;
    }

    if shown == 0 {
        s.push_str("\nno direct flight was priced on any date in the window.\n");
        s.push_str("that is absence of a *priced non-stop*, not proof the route has no non-stop service.\n");
    } else {
        s.push_str(
            "\nread this as \"which weekdays a non-stop fare was actually on sale\", not as a timetable.\n",
        );
    }
    s
}

#[cfg(test)]
mod schedule_tests {
    use super::*;

    fn nonstop(from: &str, to: &str, carrier: &str, date: &str, price: f64) -> Offer {
        Offer {
            price,
            currency: "EUR".into(),
            from: from.into(),
            to: to.into(),
            date: date.into(),
            carrier: carrier.into(),
            stops: 0,
            route: format!("{from}-{to}"),
            flight: "X1".into(),
        }
    }

    #[test]
    fn weekday_agrees_with_the_calendar() {
        // 2026-12-21 was a Monday, and 2026-12-27 a Sunday.
        assert_eq!(WEEKDAYS[weekday(2026, 12, 21)], "Mon");
        assert_eq!(WEEKDAYS[weekday(2026, 12, 27)], "Sun");
        assert_eq!(WEEKDAYS[weekday(2024, 2, 29)], "Thu");
        assert_eq!(weekday_of("2026-12-21"), Some(1));
        assert_eq!(weekday_of("nope"), None);
    }

    #[test]
    fn a_nonstop_on_one_weekday_shows_on_that_weekday_only() {
        // Mon, Tue, Wed of the week starting 2026-12-21.
        let offers = vec![nonstop("SAW", "AMM", "Pegasus", "2026-12-21", 268.0)];
        let out = schedule(&offers, 1);
        assert!(out.contains("SAW-AMM"));
        let mon_line = out.lines().find(|l| l.contains("Pegasus")).unwrap();
        let cells: Vec<&str> = mon_line.split_whitespace().collect();
        // 0 ROUTE, 1 CARRIER, 2..8 the seven weekdays from Sunday, 9 CHEAPEST.
        assert_eq!(cells[1], "Pegasus");
        assert_eq!(cells[3], "268.00", "Monday column: {mon_line}");
        assert_eq!(cells[2], "-", "Sunday column: {mon_line}");
        assert_eq!(cells[9], "268.00", "cheapest column: {mon_line}");
    }

    #[test]
    fn the_cheapest_of_a_weekday_is_what_is_shown() {
        let offers = vec![
            nonstop("SAW", "AMM", "Pegasus", "2026-12-21", 268.0),
            nonstop("SAW", "AMM", "Pegasus", "2026-12-21", 240.0),
        ];
        let out = schedule(&offers, 1);
        assert!(out.contains("240.00"));
        assert!(!out.contains("268.00"));
    }

    #[test]
    fn no_direct_flight_says_so_and_does_not_claim_a_timetable() {
        let out = schedule(&[], 1);
        assert!(out.contains("no direct flight was priced"));
        assert!(out.contains("not proof"));
    }
}
