//! One offer, one job: the two types every provider and the selector share.

use crate::select::key;

/// A fare, from whichever endpoint answered.
///
/// `price` is the number the endpoint quoted and `currency` the currency it
/// quoted it in; nothing here converts between currencies, because the module
/// asks every endpoint for the same one (`--currency`).
#[derive(Debug, Clone, PartialEq)]
pub struct Offer {
    pub price: f64,
    pub currency: String,
    pub from: String,
    pub to: String,
    pub date: String,
    pub carrier: String,
    pub stops: usize,
    pub route: String,
    pub flight: String,
}

impl Offer {
    /// The identity used to drop repeats: two endpoints that both know the
    /// same flight number at the same price are one offer, and two prices for
    /// the same flight are two.
    pub fn key(&self) -> String {
        key(self)
    }
}

/// One unit of work: a single origin, destination and date, asked of one
/// provider. The grid is the cross product, and each point is a job so a
/// failure is isolated to it.
#[derive(Debug, Clone, PartialEq)]
pub struct Job {
    pub provider: String,
    pub from: String,
    pub to: String,
    pub date: String,
    /// Ask only for non-stop service. A stopover plan needs this: a leg that
    /// is itself a connection cannot be used to stop at its midpoint, so an
    /// edge that is not non-stop is not an edge.
    pub nonstop: bool,
}

impl Job {
    pub fn nonstop(mut self) -> Self {
        self.nonstop = true;
        self
    }

    pub fn route(&self) -> String {
        format!("{}->{}", self.from, self.to)
    }
}

/// Where the scan is asked from.
///
/// A fare is not a function of the route alone: an endpoint answers differently
/// depending on the point of sale it believes it has. Three things carry that
/// belief and this type names all three, so a comparison is explicit about what
/// it changed:
///
///   `proxy`    the egress address, which is the thing a VPN changes. curl's
///              `--proxy` needs no privileges, so a tunnel on another host
///              (an `ssh -D` SOCKS listener, a provider's proxy) is usable
///              here even though this sandbox cannot raise its own.
///   `gl`/`hl`  the country and language hint the page is asked in.
///   `currency` the currency the answer is quoted in.
///
/// Changing only the currency is a conversion question. Changing `gl` or the
/// proxy is a point-of-sale question, which is the one that can move a price.
#[derive(Debug, Clone, PartialEq)]
pub struct Vantage {
    pub name: String,
    pub gl: String,
    pub hl: String,
    pub currency: String,
    pub proxy: Option<String>,
}

impl Default for Vantage {
    fn default() -> Self {
        Vantage {
            name: "default".to_string(),
            gl: "us".to_string(),
            hl: "en".to_string(),
            currency: "EUR".to_string(),
            proxy: None,
        }
    }
}

impl Vantage {
    /// The one-line description a diff header prints.
    pub fn label(&self) -> String {
        let mut s = format!("{} (gl={} hl={} {})", self.name, self.gl, self.hl, self.currency);
        if let Some(p) = &self.proxy {
            s.push_str(&format!(" via {p}"));
        } else {
            s.push_str(" direct");
        }
        s
    }
}

/// What a scan was asked for, so the report can say what it did.
#[derive(Debug, Clone)]
pub struct Query {
    pub origins: Vec<String>,
    pub destinations: Vec<String>,
    pub dates: Vec<String>,
    pub jobs: usize,
}

impl Query {
    pub fn grid(origins: &[String], destinations: &[String], dates: &[String]) -> Vec<(String, String, String)> {
        let mut out = Vec::new();
        for o in origins {
            for d in destinations {
                if o == d {
                    continue;
                }
                for dt in dates {
                    out.push((o.clone(), d.clone(), dt.clone()));
                }
            }
        }
        out
    }
}
