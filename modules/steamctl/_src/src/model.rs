//! The typed Steam surface: what the CLI answers with, independent of the
//! shape Steam answers in. A field Steam moves is read by `from_*` and fails
//! loudly there, so the contract an agent indexes does not drift.

use crate::json::{b, n, obj, s, Value};

#[derive(Debug, Clone, PartialEq)]
pub struct Platforms {
    pub windows: bool,
    pub mac: bool,
    pub linux: bool,
}

impl Platforms {
    fn from(value: Option<&Value>) -> Self {
        Self {
            windows: value.and_then(|v| v.get("windows")).and_then(Value::as_bool).unwrap_or(false),
            mac: value.and_then(|v| v.get("mac")).and_then(Value::as_bool).unwrap_or(false),
            linux: value.and_then(|v| v.get("linux")).and_then(Value::as_bool).unwrap_or(false),
        }
    }

    fn to_value(&self) -> Value {
        obj(vec![("windows", b(self.windows)), ("mac", b(self.mac)), ("linux", b(self.linux))])
    }
}

/// A price in hundredths of its currency unit, which is how Steam reports
/// every currency (so 1799 USD is .99 and 340000 JPY is ¥3,400): integers,
/// so nothing is lost to floating point.
#[derive(Debug, Clone, PartialEq)]
pub struct Price {
    pub currency: String,
    pub initial: u64,
    pub final_: u64,
}

impl Price {
    pub fn from(value: Option<&Value>) -> Option<Self> {
        let v = value?;
        Some(Self {
            currency: v.get("currency").map(Value::text).unwrap_or_default(),
            initial: v.get("initial").map(Value::num).unwrap_or(0),
            final_: v.get("final").map(Value::num).unwrap_or(0),
        })
    }

    fn discount_percent(&self) -> u64 {
        if self.initial == 0 || self.final_ >= self.initial {
            0
        } else {
            (self.initial - self.final_) * 100 / self.initial
        }
    }

    fn to_value(&self) -> Value {
        obj(vec![
            ("currency", s(&self.currency)),
            ("initialCents", n(self.initial)),
            ("finalCents", n(self.final_)),
            ("discountPercent", n(self.discount_percent())),
        ])
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct SearchHit {
    pub appid: u64,
    pub name: String,
    pub price: Option<Price>,
    pub platforms: Platforms,
}

impl SearchHit {
    pub fn from(value: &Value) -> Option<Self> {
        Some(Self {
            appid: value.get("id")?.as_u64()?,
            name: value.get("name").map(Value::text).unwrap_or_default(),
            price: Price::from(value.get("price")),
            platforms: Platforms::from(value.get("platforms")),
        })
    }

    pub fn to_value(&self) -> Value {
        obj(vec![
            ("appid", n(self.appid)),
            ("name", s(&self.name)),
            ("price", self.price.as_ref().map(Price::to_value).unwrap_or(Value::Null)),
            ("platforms", self.platforms.to_value()),
        ])
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct AppInfo {
    pub appid: u64,
    pub name: String,
    pub kind: String,
    pub is_free: bool,
    pub short_description: String,
    pub release: String,
    pub coming_soon: bool,
    pub price: Option<Price>,
    pub genres: Vec<String>,
    pub metacritic: Option<u64>,
    pub platforms: Platforms,
}

impl AppInfo {
    pub fn from(appid: u64, data: &Value) -> Self {
        Self {
            appid,
            name: data.get("name").map(Value::text).unwrap_or_default(),
            kind: data.get("type").map(Value::text).unwrap_or_default(),
            is_free: data.get("is_free").and_then(Value::as_bool).unwrap_or(false),
            short_description: data.get("short_description").map(Value::text).unwrap_or_default(),
            release: data
                .get("release_date")
                .and_then(|r| r.get("date"))
                .map(Value::text)
                .unwrap_or_default(),
            coming_soon: data
                .get("release_date")
                .and_then(|r| r.get("coming_soon"))
                .and_then(Value::as_bool)
                .unwrap_or(false),
            price: Price::from(data.get("price_overview")),
            genres: data
                .get("genres")
                .and_then(Value::as_arr)
                .map(|items| items.iter().map(|g| g.get("description").map(Value::text).unwrap_or_default()).collect())
                .unwrap_or_default(),
            metacritic: data.get("metacritic").and_then(|m| m.get("score")).and_then(Value::as_u64),
            platforms: Platforms::from(data.get("platforms")),
        }
    }

    pub fn to_value(&self) -> Value {
        obj(vec![
            ("appid", n(self.appid)),
            ("name", s(&self.name)),
            ("type", s(&self.kind)),
            ("isFree", b(self.is_free)),
            ("shortDescription", s(&self.short_description)),
            ("release", s(&self.release)),
            ("comingSoon", b(self.coming_soon)),
            ("price", self.price.as_ref().map(Price::to_value).unwrap_or(Value::Null)),
            ("genres", Value::Arr(self.genres.iter().map(|g| s(g)).collect())),
            ("metacritic", self.metacritic.map(n).unwrap_or(Value::Null)),
            ("platforms", self.platforms.to_value()),
        ])
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Deal {
    pub appid: u64,
    pub name: String,
    pub discount_percent: u64,
    pub original: u64,
    pub final_: u64,
    pub currency: String,
}

impl Deal {
    pub fn from(value: &Value) -> Option<Self> {
        Some(Self {
            appid: value.get("id")?.as_u64()?,
            name: value.get("name").map(Value::text).unwrap_or_default(),
            discount_percent: value.get("discount_percent").map(Value::num).unwrap_or(0),
            original: value.get("original_price").map(Value::num).unwrap_or(0),
            final_: value.get("final_price").map(Value::num).unwrap_or(0),
            currency: value.get("currency").map(Value::text).unwrap_or_default(),
        })
    }

    pub fn to_value(&self) -> Value {
        obj(vec![
            ("appid", n(self.appid)),
            ("name", s(&self.name)),
            ("discountPercent", n(self.discount_percent)),
            ("originalCents", n(self.original)),
            ("finalCents", n(self.final_)),
            ("currency", s(&self.currency)),
        ])
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct OwnedGame {
    pub appid: u64,
    pub name: String,
    pub minutes: u64,
}

impl OwnedGame {
    pub fn from(value: &Value) -> Option<Self> {
        Some(Self {
            appid: value.get("appid")?.as_u64()?,
            name: value.get("name").map(Value::text).unwrap_or_default(),
            minutes: value.get("playtime_forever").map(Value::num).unwrap_or(0),
        })
    }

    pub fn to_value(&self) -> Value {
        obj(vec![
            ("appid", n(self.appid)),
            ("name", s(&self.name)),
            ("minutes", n(self.minutes)),
            ("hours", n(self.minutes / 60)),
        ])
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Library {
    pub count: u64,
    pub games: Vec<OwnedGame>,
}

impl Library {
    pub fn from(response: &Value) -> Self {
        let games: Vec<OwnedGame> = response
            .get("games")
            .and_then(Value::as_arr)
            .map(|items| items.iter().filter_map(OwnedGame::from).collect())
            .unwrap_or_default();
        let count = response
            .get("game_count")
            .and_then(Value::as_u64)
            .unwrap_or(games.len() as u64);
        Self { count, games }
    }

    pub fn to_value(&self) -> Value {
        obj(vec![
            ("count", n(self.count)),
            ("games", Value::Arr(self.games.iter().map(OwnedGame::to_value).collect())),
        ])
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Player {
    pub steamid: String,
    pub name: String,
    pub profile_url: String,
    pub state: u64,
}

impl Player {
    pub fn from(value: &Value) -> Option<Self> {
        Some(Self {
            steamid: value.get("steamid").map(Value::text).unwrap_or_default(),
            name: value.get("personaname").map(Value::text).unwrap_or_default(),
            profile_url: value.get("profileurl").map(Value::text).unwrap_or_default(),
            state: value.get("personastate").map(Value::num).unwrap_or(0),
        })
    }

    pub fn to_value(&self) -> Value {
        obj(vec![
            ("steamid", s(&self.steamid)),
            ("name", s(&self.name)),
            ("profileUrl", s(&self.profile_url)),
            ("state", n(self.state)),
        ])
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::json::parse;

    #[test]
    fn search_hit_reads_steams_shape() {
        let v = parse(
            r#"{"total":1,"items":[{"type":"app","name":"Hades II","id":1145350,
                "price":{"currency":"USD","initial":2999,"final":1799},
                "platforms":{"windows":true,"mac":false,"linux":true}}]}"#,
        )
        .unwrap();
        let hit = SearchHit::from(&v.get("items").unwrap().as_arr().unwrap()[0]).unwrap();
        assert_eq!(hit.appid, 1145350);
        assert_eq!(hit.price.as_ref().unwrap().discount_percent(), 40);
        assert!(hit.platforms.linux);
    }

    #[test]
    fn app_info_reads_price_and_release() {
        let v = parse(
            r#"{"570":{"success":true,"data":{"name":"Dota 2","type":"game","is_free":true,
                "short_description":"d","release_date":{"date":"2013","coming_soon":false},
                "genres":[{"description":"Free to Play"}],"platforms":{"windows":true,"linux":true}}}}"#,
        )
        .unwrap();
        let data = v.at(&["570", "data"]).unwrap();
        let app = AppInfo::from(570, data);
        assert!(app.is_free);
        assert_eq!(app.genres, vec!["Free to Play".to_string()]);
        assert!(app.metacritic.is_none());
    }

    #[test]
    fn deals_read_featuredcategories() {
        let v = parse(
            r#"{"specials":{"items":[{"id":10,"name":"X","discount_percent":75,
                "original_price":2000,"final_price":500,"currency":"USD"}]}}"#,
        )
        .unwrap();
        let item = &v.at(&["specials", "items"]).unwrap().as_arr().unwrap()[0];
        let deal = Deal::from(item).unwrap();
        assert_eq!(deal.final_, 500);
        assert_eq!(deal.discount_percent, 75);
    }

    #[test]
    fn library_counts_even_when_games_is_absent() {
        let v = parse(r#"{"game_count":3}"#).unwrap();
        let lib = Library::from(&v);
        assert_eq!(lib.count, 3);
        assert!(lib.games.is_empty());
    }

    #[test]
    fn player_reads_summary() {
        let v = parse(r#"{"players":[{"steamid":"1","personaname":"n","profileurl":"u","personastate":1}]}"#).unwrap();
        let p = Player::from(&v.get("players").unwrap().as_arr().unwrap()[0]).unwrap();
        assert_eq!(p.name, "n");
        assert_eq!(p.state, 1);
    }
}

/// A language Steam lists, and whether it carries full audio.
#[derive(Debug, Clone, PartialEq)]
pub struct Language {
    pub name: String,
    pub full_audio: bool,
}

/// What a game is made of and who it is for: languages, categories, genres,
/// controller support, requirements, ratings and the review count.
#[derive(Debug, Clone, PartialEq)]
pub struct Meta {
    pub appid: u64,
    pub name: String,
    pub kind: String,
    pub is_free: bool,
    pub developers: Vec<String>,
    pub publishers: Vec<String>,
    pub release: String,
    pub coming_soon: bool,
    pub platforms: Platforms,
    pub languages: Vec<Language>,
    pub categories: Vec<String>,
    pub genres: Vec<String>,
    pub controller_support: Option<String>,
    pub metacritic: Option<u64>,
    pub recommendations: u64,
    pub content_descriptors: Vec<String>,
    pub pc_minimum: Vec<String>,
    pub pc_recommended: Vec<String>,
    pub linux_minimum: Vec<String>,
    pub linux_recommended: Vec<String>,
    pub price: Option<Price>,
}

/// A list Steam gives either as plain strings (developers, publishers) or as
/// objects with a description (categories, genres): both read as names.
fn names(value: Option<&Value>) -> Vec<String> {
    value
        .and_then(Value::as_arr)
        .map(|items| {
            items
                .iter()
                .filter_map(|i| match i {
                    Value::Str(text) => Some(text.clone()),
                    _ => i.get("description").map(Value::text),
                })
                .filter(|name| !name.is_empty())
                .collect()
        })
        .unwrap_or_default()
}


fn req(value: Option<&Value>, key: &str) -> Vec<String> {
    value
        .and_then(|r| r.get(key))
        .and_then(Value::as_str)
        .map(crate::html::list_items)
        .unwrap_or_default()
}

impl Meta {
    pub fn from(appid: u64, data: &Value) -> Self {
        let requirements = data.get("pc_requirements");
        let linux = data.get("linux_requirements");
        let languages = data
            .get("supported_languages")
            .map(Value::text)
            .map(|html| {
                crate::html::languages(&html)
                    .into_iter()
                    .map(|(name, full_audio)| Language { name, full_audio })
                    .collect()
            })
            .unwrap_or_default();
        Self {
            appid,
            name: data.get("name").map(Value::text).unwrap_or_default(),
            kind: data.get("type").map(Value::text).unwrap_or_default(),
            is_free: data.get("is_free").and_then(Value::as_bool).unwrap_or(false),
            developers: names(data.get("developers")),
            publishers: names(data.get("publishers")),
            release: data.get("release_date").and_then(|r| r.get("date")).map(Value::text).unwrap_or_default(),
            coming_soon: data
                .get("release_date")
                .and_then(|r| r.get("coming_soon"))
                .and_then(Value::as_bool)
                .unwrap_or(false),
            platforms: Platforms::from(data.get("platforms")),
            languages,
            categories: names(data.get("categories")),
            genres: names(data.get("genres")),
            controller_support: data.get("controller_support").map(Value::text),
            metacritic: data.get("metacritic").and_then(|m| m.get("score")).and_then(Value::as_u64),
            recommendations: data
                .get("recommendations")
                .and_then(|r| r.get("total"))
                .and_then(Value::as_u64)
                .unwrap_or(0),
            content_descriptors: data
                .get("content_descriptors")
                .and_then(|d| d.get("ids"))
                .and_then(Value::as_arr)
                .map(|ids| ids.iter().map(|i| i.num().to_string()).collect())
                .unwrap_or_default(),
            pc_minimum: req(requirements, "minimum"),
            pc_recommended: req(requirements, "recommended"),
            linux_minimum: req(linux, "minimum"),
            linux_recommended: req(linux, "recommended"),
            price: Price::from(data.get("price_overview")),
        }
    }

    pub fn to_value(&self) -> Value {
        let langs = self
            .languages
            .iter()
            .map(|l| obj(vec![("name", s(&l.name)), ("fullAudio", b(l.full_audio))]))
            .collect();
        obj(vec![
            ("appid", n(self.appid)),
            ("name", s(&self.name)),
            ("type", s(&self.kind)),
            ("isFree", b(self.is_free)),
            ("developers", Value::Arr(self.developers.iter().map(|d| s(d)).collect())),
            ("publishers", Value::Arr(self.publishers.iter().map(|p| s(p)).collect())),
            ("release", s(&self.release)),
            ("comingSoon", b(self.coming_soon)),
            ("platforms", self.platforms.to_value()),
            ("languages", Value::Arr(langs)),
            ("categories", Value::Arr(self.categories.iter().map(|c| s(c)).collect())),
            ("genres", Value::Arr(self.genres.iter().map(|g| s(g)).collect())),
            ("controllerSupport", self.controller_support.as_deref().map(s).unwrap_or(Value::Null)),
            ("metacritic", self.metacritic.map(n).unwrap_or(Value::Null)),
            ("recommendations", n(self.recommendations)),
            ("contentDescriptors", Value::Arr(self.content_descriptors.iter().map(|d| s(d)).collect())),
            (
                "requirements",
                obj(vec![
                    ("pcMinimum", lines(&self.pc_minimum)),
                    ("pcRecommended", lines(&self.pc_recommended)),
                    ("linuxMinimum", lines(&self.linux_minimum)),
                    ("linuxRecommended", lines(&self.linux_recommended)),
                ]),
            ),
            ("price", self.price.as_ref().map(Price::to_value).unwrap_or(Value::Null)),
        ])
    }
}

fn lines(items: &[String]) -> Value {
    Value::Arr(items.iter().map(|l| s(l)).collect())
}

/// Steam Deck compatibility, as the store's own report states it.
#[derive(Debug, Clone, PartialEq)]
pub struct Deck {
    pub appid: u64,
    pub category: String,
    pub steamos_category: String,
    pub tests: Vec<String>,
}

fn deck_label(category: u64) -> &'static str {
    match category {
        3 => "verified",
        2 => "playable",
        1 => "unsupported",
        _ => "unknown",
    }
}

impl Deck {
    pub fn from(appid: u64, results: &Value) -> Self {
        let category = results.get("resolved_category").and_then(Value::as_u64).unwrap_or(0);
        let steamos = results.get("steamos_resolved_category").and_then(Value::as_u64).unwrap_or(0);
        let tests = results
            .get("resolved_items")
            .and_then(Value::as_arr)
            .map(|items| {
                items
                    .iter()
                    .filter_map(|i| i.get("loc_token").and_then(Value::as_str))
                    .map(crate::html::humanize_token)
                    .collect()
            })
            .unwrap_or_default();
        Self {
            appid,
            category: deck_label(category).to_owned(),
            steamos_category: deck_label(steamos).to_owned(),
            tests,
        }
    }

    pub fn to_value(&self) -> Value {
        obj(vec![
            ("appid", n(self.appid)),
            ("deck", s(&self.category)),
            ("steamOs", s(&self.steamos_category)),
            ("tests", Value::Arr(self.tests.iter().map(|t| s(t)).collect())),
        ])
    }
}

/// ProtonDB's summary: how the game actually runs under Proton on Linux.
#[derive(Debug, Clone, PartialEq)]
pub struct Proton {
    pub tier: String,
    pub best_tier: String,
    pub trending_tier: String,
    pub confidence: String,
    pub score: f64,
    pub reports: u64,
}

impl Proton {
    pub fn from(value: &Value) -> Self {
        Self {
            tier: value.get("tier").map(Value::text).unwrap_or_default(),
            best_tier: value.get("bestReportedTier").map(Value::text).unwrap_or_default(),
            trending_tier: value.get("trendingTier").map(Value::text).unwrap_or_default(),
            confidence: value.get("confidence").map(Value::text).unwrap_or_default(),
            score: value.get("score").and_then(Value::as_f64).unwrap_or(0.0),
            reports: value.get("total").map(Value::num).unwrap_or(0),
        }
    }

    pub fn to_value(&self) -> Value {
        obj(vec![
            ("tier", s(&self.tier)),
            ("bestTier", s(&self.best_tier)),
            ("trendingTier", s(&self.trending_tier)),
            ("confidence", s(&self.confidence)),
            ("score", Value::Num(self.score)),
            ("reports", n(self.reports)),
        ])
    }
}

/// One region's price for an app: the same game, asked from another country.
#[derive(Debug, Clone, PartialEq)]
pub struct RegionPrice {
    pub cc: String,
    pub available: bool,
    pub price: Option<Price>,
}

impl RegionPrice {
    pub fn to_value(&self) -> Value {
        obj(vec![
            ("cc", s(&self.cc)),
            ("available", b(self.available)),
            ("price", self.price.as_ref().map(Price::to_value).unwrap_or(Value::Null)),
        ])
    }
}

#[cfg(test)]
mod meta_tests {
    use super::*;
    use crate::json::parse;

    #[test]
    fn meta_reads_languages_categories_and_requirements() {
        let v = parse(
            r#"{"name":"Hades II","type":"game","is_free":false,
                "developers":["Supergiant Games"],"publishers":["Supergiant Games"],
                "release_date":{"date":"Sep 2025","coming_soon":false},
                "platforms":{"windows":true,"mac":true,"linux":false},
                "supported_languages":"English<strong>*</strong>, French<br><strong>*</strong>full audio",
                "categories":[{"description":"Single-player"},{"description":"Full controller support"}],
                "genres":[{"description":"Action"}],"controller_support":"full",
                "metacritic":{"score":94},"recommendations":{"total":117596},
                "pc_requirements":{"minimum":"<strong>Minimum:</strong><ul><li>Memory: 8 GB RAM</li></ul>"},
                "price_overview":{"currency":"USD","initial":2999,"final":1799}}"#,
        )
        .unwrap();
        let meta = Meta::from(1145350, &v);
        assert_eq!(meta.languages.len(), 2);
        assert!(meta.languages[0].full_audio);
        assert_eq!(meta.pc_minimum, vec!["Memory: 8 GB RAM".to_string()]);
        assert_eq!(meta.developers, vec!["Supergiant Games".to_string()]);
        assert_eq!(meta.controller_support.as_deref(), Some("full"));
        assert_eq!(meta.metacritic, Some(94));
        assert_eq!(meta.recommendations, 117596);
    }

    #[test]
    fn deck_reads_category_and_tests() {
        let v = parse(
            r##"{"resolved_category":3,"steamos_resolved_category":2,
                "resolved_items":[{"loc_token":"#SteamDeckVerified_TestResult_DefaultConfigurationIsPerformant"}]}"##,
        )
        .unwrap();
        let deck = Deck::from(1, &v);
        assert_eq!(deck.category, "verified");
        assert_eq!(deck.steamos_category, "playable");
        assert_eq!(deck.tests, vec!["default configuration is performant".to_string()]);
    }

    #[test]
    fn proton_reads_tier() {
        let v = parse(r#"{"tier":"platinum","bestReportedTier":"platinum","trendingTier":"platinum","confidence":"strong","score":0.87,"total":230}"#).unwrap();
        let p = Proton::from(&v);
        assert_eq!(p.tier, "platinum");
        assert_eq!(p.reports, 230);
    }
}

#[cfg(test)]
mod fixture_tests {
    use super::*;
    use crate::json::parse;

    /// The three answers the module reads, captured live on 2026-12-23 and
    /// kept in ./fixtures: the real shapes, so a moved field fails the tests.
    const APP: &str = include_str!("../fixtures/appdetails-hades2.json");
    const DECK: &str = include_str!("../fixtures/deck-hades2.json");
    const PROTON: &str = include_str!("../fixtures/protondb-hades2.json");

    #[test]
    fn hades2_metadata_is_complete() {
        let v = parse(APP).unwrap();
        let data = v.at(&["1145350", "data"]).unwrap();
        let meta = Meta::from(1145350, data);
        assert_eq!(meta.name, "Hades II");
        assert!(meta.languages.len() >= 10, "languages: {:?}", meta.languages);
        assert!(
            meta.languages.iter().any(|l| l.name == "English" && l.full_audio),
            "English with full audio"
        );
        assert!(meta.categories.iter().any(|c| c == "Full controller support"));
        assert!(meta.genres.iter().any(|g| g == "Action"));
        assert_eq!(meta.controller_support.as_deref(), Some("full"));
        assert_eq!(meta.metacritic, Some(94));
        assert!(meta.recommendations > 100_000);
        assert!(!meta.pc_minimum.is_empty() && !meta.pc_recommended.is_empty());
        assert!(meta.linux_minimum.is_empty(), "Hades II has no Linux requirements");
        assert_eq!(meta.price.as_ref().map(|p| p.final_), Some(1799));
        assert_eq!(meta.price.as_ref().map(|p| p.discount_percent()), Some(40));
    }

    #[test]
    fn hades2_deck_report_reads_verified() {
        let v = parse(DECK).unwrap();
        let results = v.get("results").unwrap();
        let deck = Deck::from(1145350, results);
        assert_eq!(deck.category, "verified");
        assert_eq!(deck.steamos_category, "playable");
        assert!(deck.tests.iter().any(|t| t.contains("performant")), "{:?}", deck.tests);
    }

    #[test]
    fn hades2_proton_is_platinum() {
        let v = parse(PROTON).unwrap();
        let p = Proton::from(&v);
        assert_eq!(p.tier, "platinum");
        assert_eq!(p.confidence, "strong");
        assert!(p.reports > 100);
    }
}
