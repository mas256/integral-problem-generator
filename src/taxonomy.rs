//! The registry `taxonomy/taxonomy.json`, embedded at build time. Operation
//! weights, the combination bonus and the level bands come from here, so the
//! engine and `scripts/taxonomy.py` score routes by the same rule.
use serde::Deserialize;
use std::collections::BTreeMap;
use std::sync::OnceLock;

pub const SOURCE: &str = include_str!("../taxonomy/taxonomy.json");

#[derive(Deserialize, Debug, Clone)]
pub struct Operation {
    pub label: String,
    pub weight: u32,
    #[serde(default)]
    pub combo_bonus: u32,
}
#[derive(Deserialize, Debug, Clone)]
pub struct Band {
    pub level: u8,
    pub min: u32,
    pub max: u32,
    pub summary: String,
    /// One operation of every list must appear in the route; otherwise the
    /// route belongs to the band below, whatever its score.
    #[serde(default)]
    pub requires: Vec<Vec<String>>,
}
#[derive(Deserialize, Debug, Clone)]
pub struct Route {
    #[serde(default)]
    pub label: String,
    pub operations: Vec<String>,
    pub numeric: u32,
}
#[derive(Deserialize, Debug, Clone)]
pub struct Variant {
    pub id: String,
    pub label: String,
    pub operations: Vec<String>,
    pub numeric: u32,
    #[serde(default)]
    pub lean: Option<String>,
    #[serde(default)]
    pub hint: Option<String>,
    #[serde(default)]
    pub alternatives: Vec<Route>,
}
#[derive(Deserialize, Debug, Clone)]
pub struct Family {
    pub id: String,
    pub label: String,
    pub pattern: String,
    pub chapter: String,
    pub lean: String,
    pub variants: Vec<Variant>,
}
#[derive(Deserialize, Debug, Clone)]
pub struct Combination {
    pub partner_min_weight: u32,
}
#[derive(Deserialize, Debug, Clone)]
pub struct Taxonomy {
    pub rules_version: String,
    pub combination: Combination,
    pub level_bands: Vec<Band>,
    pub patterns: BTreeMap<String, String>,
    pub operations: BTreeMap<String, Operation>,
    pub families: Vec<Family>,
}

pub fn get() -> &'static Taxonomy {
    static CELL: OnceLock<Taxonomy> = OnceLock::new();
    CELL.get_or_init(|| serde_json::from_str(SOURCE).expect("taxonomy.json must parse"))
}

impl Taxonomy {
    pub fn family(&self, id: &str) -> Option<&Family> {
        self.families.iter().find(|f| f.id == id)
    }
    pub fn variant(&self, family: &str, id: &str) -> Option<(&Family, &Variant)> {
        let f = self.family(family)?;
        Some((f, f.variants.iter().find(|v| v.id == id)?))
    }
    /// Sum of weights + numeric cost + combination bonus, as in scripts/taxonomy.py.
    pub fn route_score(&self, operations: &[String], numeric: u32) -> u32 {
        let mut score: u32 = operations.iter().map(|op| self.operations[op].weight).sum::<u32>() + numeric;
        let partner = self.combination.partner_min_weight;
        let mut seen = std::collections::BTreeSet::new();
        for op in operations {
            if !seen.insert(op) {
                continue;
            }
            let bonus = self.operations[op].combo_bonus;
            if bonus > 0 && operations.iter().any(|o| o != op && self.operations[o].weight >= partner) {
                score += bonus;
            }
        }
        score
    }
    /// The level of a route, as in scripts/taxonomy.py.
    pub fn level(&self, score: u32, operations: &[String]) -> Option<u8> {
        let band = self.level_bands.iter().find(|b| b.min <= score && score <= b.max)?;
        let complete = band.requires.iter().all(|group| group.iter().any(|op| operations.contains(op)));
        Some(if complete { band.level } else { band.level - 1 })
    }
    pub fn operation_labels(&self, operations: &[String]) -> Vec<String> {
        operations.iter().map(|op| self.operations[op].label.clone()).collect()
    }
}
