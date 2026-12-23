//! shop: the buyer's harness, and first the paper world.
//!
//!   shop book                 the declarations as JSON
//!   shop intents              every intent, with its landed cap and floor
//!   shop offers <intent>      every merchant with its reliability and
//!                             landed cost, and whether it is eligible
//!   shop scenarios            every paper path and its expected terminal
//!   shop paper [scenario]     replay one or all paper paths; fail on any
//!                             contract violation
//!
//! The book is rendered by ../shop.nix and compiled in (SHOP_BOOK). The
//! simulation is deterministic: no clock, no network, no money. Every step
//! it takes is one of search, eligible, choose, plan, owner-approval,
//! place, confirm, ship, deliver/collect, return/refund, cancel or fail.
//! The ranking is exactly Lean's `choose`: among eligible offers, the most
//! reliable; the cheaper only between equally reliable ones.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::process::ExitCode;

const BOOK: &str = include_str!(env!("SHOP_BOOK"));

#[derive(Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
struct Merchant {
    channel: String,
    price_cents: u64,
    ship_cents: u64,
    feedback: u64,
    positive_bp: u64,
    defect_bp: u64,
    age_days: u64,
    authorized: bool,
    protection: bool,
    qty: u64,
    handling_days: u64,
    p50_days: u64,
    p90_days: u64,
    carrier_bp: u64,
    origin: String,
    hs: String,
}

#[derive(Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
struct Intent {
    category: String,
    quantity: u64,
    max_landed_cents: u64,
    deadline_days: u64,
    floor_bp: u64,
    min_feedback: u64,
    max_defect_bp: u64,
    min_age_days: u64,
    authorized_only: bool,
    protection_required: bool,
    destination: String,
    delivery: String,
}

#[derive(Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
struct Landed {
    duty_bp: u64,
    vat_bp: u64,
    handling_cents: u64,
    broker_cents: u64,
    relief_cents: u64,
    source: String,
    checked: String,
}

#[derive(Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
struct Card {
    limit_cents: u64,
    merchant_lock: String,
    tier: String,
    account: String,
}

#[derive(Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
struct Tier {
    cap_cents: u64,
    min_delivered: u64,
}

#[derive(Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
struct Scenario {
    intent: String,
    merchant: String,
    card: String,
    terminal: String,
    inventory_before: u64,
    inventory_after: u64,
    stock: Option<u64>,
    drift_bp: u64,
    duty_extra_bp: u64,
    confirmation: String,
    card_state: String,
    locker: String,
    approval: String,
    returned: bool,
    duplicate: bool,
    expect_eligible: bool,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Policy {
    approval: String,
}

#[derive(Deserialize)]
struct Book {
    owner: String,
    policy: Policy,
    intents: BTreeMap<String, Intent>,
    merchants: BTreeMap<String, Merchant>,
    landed: BTreeMap<String, Landed>,
    cards: BTreeMap<String, Card>,
    tiers: BTreeMap<String, Tier>,
    scenarios: BTreeMap<String, Scenario>,
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
struct Offer {
    merchant: String,
    rel_bp: u64,
    landed_cents: u64,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Outcome {
    scenario: String,
    intent: String,
    merchant: String,
    card: String,
    amount_cents: u64,
    charged_cents: u64,
    card_limit_cents: u64,
    terminal: String,
    inventory_before: u64,
    inventory_after: u64,
    steps: Vec<String>,
}

fn item_total(m: &Merchant, i: &Intent) -> u64 {
    (m.price_cents + m.ship_cents) * i.quantity
}

fn duty(l: &Landed, item: u64) -> u64 {
    item * l.duty_bp / 10000
}

fn vat(l: &Landed, item: u64) -> u64 {
    (item + duty(l, item)) * l.vat_bp / 10000
}

fn gross(l: &Landed, item: u64) -> u64 {
    item + duty(l, item) + vat(l, item) + l.handling_cents + l.broker_cents
}

fn net(l: &Landed, item: u64) -> u64 {
    gross(l, item) - l.relief_cents.min(gross(l, item))
}

fn stock_bp(m: &Merchant, i: &Intent) -> u64 {
    if i.quantity <= m.qty {
        10000
    } else {
        0
    }
}

fn on_time_bp(m: &Merchant, i: &Intent) -> u64 {
    if m.handling_days + m.p90_days <= i.deadline_days {
        m.carrier_bp
    } else {
        0
    }
}

fn rel(m: &Merchant, i: &Intent) -> u64 {
    m.positive_bp * stock_bp(m, i) / 10000 * on_time_bp(m, i) / 10000
}

fn gates(i: &Intent, m: &Merchant) -> bool {
    i.min_feedback <= m.feedback
        && m.defect_bp <= i.max_defect_bp
        && i.min_age_days <= m.age_days
        && (!i.authorized_only || m.authorized)
        && (!i.protection_required || m.protection)
}

fn eligible(i: &Intent, l: &Landed, m: &Merchant) -> bool {
    gates(i, m)
        && stock_bp(m, i) > 0
        && on_time_bp(m, i) > 0
        && net(l, item_total(m, i)) <= i.max_landed_cents
        && i.floor_bp <= rel(m, i)
}

fn offers(book: &Book, i: &Intent) -> Vec<Offer> {
    let l = match book.landed.get(&i.destination) {
        Some(l) => l,
        None => return Vec::new(),
    };
    book.merchants
        .iter()
        .filter(|(_, m)| eligible(i, l, m))
        .map(|(name, m)| Offer {
            merchant: name.clone(),
            rel_bp: rel(m, i),
            landed_cents: net(l, item_total(m, i)),
        })
        .collect()
}

fn pick(a: Offer, b: Offer) -> Offer {
    if a.rel_bp < b.rel_bp || (b.rel_bp == a.rel_bp && b.landed_cents < a.landed_cents) {
        b
    } else {
        a
    }
}

fn choose(book: &Book, i: &Intent) -> Option<Offer> {
    let mut it = offers(book, i).into_iter();
    let first = it.next()?;
    Some(it.fold(first, pick))
}

fn run(book: &Book, name: &str, s: &Scenario) -> Result<Outcome, String> {
    let i = book
        .intents
        .get(&s.intent)
        .ok_or_else(|| format!("{name}: no intent {}", s.intent))?;
    let mut m = book
        .merchants
        .get(&s.merchant)
        .ok_or_else(|| format!("{name}: no merchant {}", s.merchant))?
        .clone();
    let c = book
        .cards
        .get(&s.card)
        .ok_or_else(|| format!("{name}: no card {}", s.card))?;
    let l = book
        .landed
        .get(&i.destination)
        .ok_or_else(|| format!("{name}: no landed model for {}", i.destination))?;
    if let Some(stock) = s.stock {
        m.qty = stock;
    }

    let mut steps: Vec<String> = vec!["search".into()];
    let mut terminal = String::new();
    let mut amount = 0u64;
    let mut charged = 0u64;
    let mut inventory_after = s.inventory_before;

    if !eligible(i, l, &m) {
        terminal = "failed".into();
        steps.push("ineligible".into());
    } else {
        let chosen = choose(book, i).ok_or_else(|| format!("{name}: no offer"))?;
        if chosen.merchant != s.merchant {
            return Err(format!(
                "{name}: the chosen offer is {}, not {}",
                chosen.merchant, s.merchant
            ));
        }
        amount = chosen.landed_cents;
        steps.push("eligible".into());
        steps.push("choose".into());

        if s.duplicate {
            terminal = "cancelled".into();
            steps.push("idempotent".into());
        } else {
            steps.push("plan".into());
            if s.approval == "owner" {
                steps.push("owner-approval".into());
            }
            let drift = amount + amount * s.drift_bp / 10000;
            let customs = item_total(&m, i) * s.duty_extra_bp / 10000;
            charged = drift + customs;
            if s.card_state == "declined" {
                terminal = "failed".into();
                steps.push("card-declined".into());
            } else if charged > c.limit_cents || charged > i.max_landed_cents {
                terminal = "failed".into();
                steps.push("over-bound".into());
            } else {
                steps.push("place".into());
                if s.confirmation == "missing" {
                    terminal = "cancelled".into();
                    steps.push("no-confirmation".into());
                } else {
                    steps.push(if s.confirmation == "late" {
                        "confirm-late".into()
                    } else {
                        "confirm".into()
                    });
                    steps.push("ship".into());
                    let delivered = if i.delivery == "locker" && s.locker == "full" {
                        "delivered".to_string()
                    } else if i.delivery == "locker" {
                        "collected".to_string()
                    } else {
                        "delivered".to_string()
                    };
                    steps.push(delivered.clone());
                    inventory_after = s.inventory_before.saturating_sub(i.quantity);
                    if s.returned {
                        steps.push("returned".into());
                        steps.push("refunded".into());
                        terminal = "refunded".into();
                        inventory_after = s.inventory_before;
                    } else {
                        terminal = delivered;
                    }
                }
            }
        }
    }

    if terminal != s.terminal {
        return Err(format!(
            "{name}: terminal {terminal}, expected {}",
            s.terminal
        ));
    }
    if inventory_after != s.inventory_after {
        return Err(format!(
            "{name}: inventory {inventory_after}, expected {}",
            s.inventory_after
        ));
    }
    Ok(Outcome {
        scenario: name.to_string(),
        intent: s.intent.clone(),
        merchant: s.merchant.clone(),
        card: s.card.clone(),
        amount_cents: amount,
        charged_cents: charged,
        card_limit_cents: c.limit_cents,
        terminal,
        inventory_before: s.inventory_before,
        inventory_after,
        steps,
    })
}

fn intents(book: &Book) -> ExitCode {
    let rows: Vec<_> = book
        .intents
        .iter()
        .map(|(name, i)| {
            serde_json::json!({
                "name": name,
                "category": i.category,
                "quantity": i.quantity,
                "maxLandedCents": i.max_landed_cents,
                "deadlineDays": i.deadline_days,
                "floorBp": i.floor_bp,
                "destination": i.destination,
                "delivery": i.delivery,
            })
        })
        .collect();
    println!("{}", serde_json::to_string_pretty(&rows).unwrap());
    ExitCode::SUCCESS
}

fn show_offers(book: &Book, name: &str) -> ExitCode {
    let i = match book.intents.get(name) {
        Some(i) => i,
        None => {
            eprintln!("shop: no intent {name}; see `shop intents`");
            return ExitCode::FAILURE;
        }
    };
    let l = match book.landed.get(&i.destination) {
        Some(l) => l,
        None => {
            eprintln!("shop: no landed model for {}", i.destination);
            return ExitCode::FAILURE;
        }
    };
    let rows: Vec<_> = book
        .merchants
        .iter()
        .map(|(m, x)| {
            serde_json::json!({
                "merchant": m,
                "channel": x.channel,
                "eligible": eligible(i, l, x),
                "reliabilityBp": rel(x, i),
                "landedCents": net(l, item_total(x, i)),
                "itemCents": item_total(x, i),
                "qty": x.qty,
                "handlingDays": x.handling_days,
                "p90Days": x.p90_days,
                "origin": x.origin,
            })
        })
        .collect();
    println!("{}", serde_json::to_string_pretty(&rows).unwrap());
    ExitCode::SUCCESS
}

fn scenarios(book: &Book) -> ExitCode {
    let rows: Vec<_> = book
        .scenarios
        .iter()
        .map(|(name, s)| {
            serde_json::json!({
                "scenario": name,
                "intent": s.intent,
                "merchant": s.merchant,
                "terminal": s.terminal,
                "expectEligible": s.expect_eligible,
            })
        })
        .collect();
    println!("{}", serde_json::to_string_pretty(&rows).unwrap());
    ExitCode::SUCCESS
}

fn paper(book: &Book, only: Option<&str>) -> ExitCode {
    let mut ok = true;
    for (name, s) in &book.scenarios {
        if let Some(want) = only {
            if want != name {
                continue;
            }
        }
        match run(book, name, s) {
            Ok(out) => println!("{}", serde_json::to_string(&out).unwrap()),
            Err(e) => {
                eprintln!("shop: {e}");
                ok = false;
            }
        }
    }
    if ok {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

fn usage(book: &Book) -> ExitCode {
    eprintln!(
        "usage: shop book | intents | offers <intent> | scenarios | paper [scenario]\n\
         owner {}, approval {}",
        book.owner, book.policy.approval
    );
    ExitCode::FAILURE
}

fn main() -> ExitCode {
    let book: Book = match serde_json::from_str(BOOK) {
        Ok(b) => b,
        Err(e) => {
            eprintln!("shop: the book does not read: {e}");
            return ExitCode::FAILURE;
        }
    };
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.as_slice() {
        [cmd] if cmd == "book" => {
            println!("{BOOK}");
            ExitCode::SUCCESS
        }
        [cmd] if cmd == "intents" => intents(&book),
        [cmd] if cmd == "scenarios" => scenarios(&book),
        [cmd, name] if cmd == "offers" => show_offers(&book, name),
        [cmd] if cmd == "paper" => paper(&book, None),
        [cmd, name] if cmd == "paper" => paper(&book, Some(name)),
        _ => usage(&book),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn book() -> Book {
        serde_json::from_str(BOOK).expect("the book reads")
    }

    #[test]
    fn every_scenario_matches_its_declaration() {
        let b = book();
        for (name, s) in &b.scenarios {
            run(&b, name, s).unwrap_or_else(|e| panic!("{e}"));
        }
    }

    #[test]
    fn reliability_beats_price() {
        let b = book();
        let i = b.intents.get("joggers").unwrap();
        let chosen = choose(&b, i).expect("an offer");
        assert_eq!(chosen.merchant, "shenzhen-threads");
        let cheaper = b.merchants.get("yiwu-apparel").unwrap();
        let l = b.landed.get("US").unwrap();
        assert!(eligible(i, l, cheaper) == false);
    }

    #[test]
    fn price_breaks_only_ties() {
        let a = Offer {
            merchant: "a".into(),
            rel_bp: 9000,
            landed_cents: 1800,
        };
        let b = Offer {
            merchant: "b".into(),
            rel_bp: 9000,
            landed_cents: 1700,
        };
        assert_eq!(pick(a, b).merchant, "b");
    }

    #[test]
    fn a_landed_cost_is_never_below_the_item() {
        let b = book();
        let i = b.intents.get("joggers").unwrap();
        let l = b.landed.get("US").unwrap();
        for m in b.merchants.values() {
            assert!(net(l, item_total(m, i)) >= item_total(m, i));
        }
    }

    #[test]
    fn an_order_never_exceeds_its_card_or_its_cap() {
        let b = book();
        for (name, s) in &b.scenarios {
            if let Ok(out) = run(&b, name, s) {
                if out.terminal == "delivered" || out.terminal == "collected" {
                    assert!(out.charged_cents <= out.card_limit_cents);
                    assert!(out.charged_cents <= b.intents[&s.intent].max_landed_cents);
                }
            }
        }
    }
}
