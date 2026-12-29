//! Generation, classification and replay.
//!
//! A problem is built from a Recipe (family, variant, parameters). Its level
//! is not taken from the Recipe: `assess` looks up every registered
//! construction, within its registered parameter range, that shows exactly
//! the same problem text, and scores each of their routes (the main route and
//! the registered alternatives). The level is the lowest score among the
//! routes whose claims pass the finite check.
//!
//! Only problems with a short answer are offered (see `is_clean`): generation,
//! replay, the bank and the index all read the parameters from `space`.
use crate::check::{check_all, CheckRecord};
use crate::codes;
use crate::families::{all, Def};
use crate::model::*;
use crate::taxonomy;
use rand::{Rng, SeedableRng};
use rand_chacha::ChaCha8Rng;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, HashMap};
use std::sync::OnceLock;

pub const SCHEMA_VERSION: &str = "integral-recipe-1";
pub const ENGINE_VERSION: &str = env!("CARGO_PKG_VERSION");
pub const RNG_VERSION: &str = "rand_chacha-0.3/ChaCha8Rng-v1";
pub const SELECTION_VERSION: &str = "curriculum-balance-3";
/// One problem in this many is a definite integral, at a level that has both kinds.
const DEFINITE_EVERY: usize = 3;
const CANDIDATES_PER_VARIANT: usize = 24;
const CANDIDATE_LIMIT: usize = 200;
const RECENT_EXCLUDED: usize = 40;
const HISTORY_LIMIT: usize = 2000;
// A problem is offered only when its answer stays short (answer_size): at most
// ANSWER_SIZE symbols in at most ANSWER_TERMS top-level terms, three terms only
// up to ANSWER_SIZE_OF_THREE symbols, and no number of the problem or the
// answer costlier than NUMBER_COST (numeric_cost).
const ANSWER_SIZE: usize = 26;
const ANSWER_TERMS: usize = 3;
const ANSWER_SIZE_OF_THREE: usize = 20;
const NUMBER_COST: u32 = 3;

pub fn defs() -> &'static Vec<Def> {
    static CELL: OnceLock<Vec<Def>> = OnceLock::new();
    CELL.get_or_init(all)
}

fn is_clean(built: &Built) -> bool {
    let (size, terms) = answer_size(&built.answer);
    size <= ANSWER_SIZE && terms <= ANSWER_TERMS && (terms <= 2 || size <= ANSWER_SIZE_OF_THREE) && measure(&built.numbers) <= NUMBER_COST
}

/// The parameters of one construction that the clean-answer rule keeps.
pub struct Space {
    /// The kept parameters, with those that build no problem (audit reports them).
    pub params: Vec<Params>,
    /// The displayed problem of each with the rank of its own routes, None
    /// where it cannot be built.
    keys: Vec<Option<(String, RouteRank)>>,
    pub offered: usize,
    pub dropped: usize,
    /// Size and text of the largest answer offered.
    pub largest: Option<(usize, String)>,
}

/// Every construction, each problem built once.
fn spaces() -> &'static Vec<Space> {
    static CELL: OnceLock<Vec<Space>> = OnceLock::new();
    CELL.get_or_init(|| {
        let tax = taxonomy::get();
        defs()
            .iter()
            .map(|def| {
                let variant = tax.variant(def.family, def.id).map(|(_, v)| v);
                let mut s = Space { params: Vec::new(), keys: Vec::new(), offered: 0, dropped: 0, largest: None };
                for p in (def.space)() {
                    let key = match (def.build)(&p) {
                        Ok(b) if !is_clean(&b) => {
                            s.dropped += 1;
                            continue;
                        }
                        Ok(b) => {
                            s.offered += 1;
                            let size = answer_size(&b.answer).0;
                            if s.largest.as_ref().is_none_or(|(n, _)| size > *n) {
                                s.largest = Some((size, b.answer.clone()));
                            }
                            variant.map(|v| (b.key(), tax.rank(v, |i| b.has_alternative(i))))
                        }
                        Err(_) => None,
                    };
                    s.params.push(p);
                    s.keys.push(key);
                }
                s
            })
            .collect()
    })
}

pub fn space(d: usize) -> &'static Space {
    &spaces()[d]
}

/// The parameters shown as the example of a construction: the registered ones,
/// or the first offered ones where the rule drops those.
pub fn example_params(d: usize) -> Params {
    let registered = (defs()[d].example)();
    let s = &spaces()[d];
    let first = || s.params.iter().zip(&s.keys).find(|(_, k)| k.is_some()).map(|(p, _)| p.clone());
    if s.params.contains(&registered) {
        registered
    } else {
        first().unwrap_or(registered)
    }
}

/// Score and level of a route; the smallest one classifies the problem.
type RouteRank = (u32, Option<u8>);

/// For each (construction, parameters): the displayed key and the lowest
/// score of its own routes (main and alternatives), without the finite check.
fn built_info() -> &'static Vec<Vec<Option<(&'static str, RouteRank)>>> {
    static CELL: OnceLock<Vec<Vec<Option<(&'static str, RouteRank)>>>> = OnceLock::new();
    CELL.get_or_init(|| spaces().iter().map(|space| space.keys.iter().map(|k| k.as_ref().map(|(key, rank)| (key.as_str(), *rank))).collect()).collect())
}

/// Displayed problem → every (construction, parameters) that shows it.
fn index() -> &'static HashMap<&'static str, Vec<(usize, usize)>> {
    static CELL: OnceLock<HashMap<&'static str, Vec<(usize, usize)>>> = OnceLock::new();
    CELL.get_or_init(|| {
        let mut map: HashMap<&'static str, Vec<(usize, usize)>> = HashMap::new();
        for (d, row) in built_info().iter().enumerate() {
            for (i, info) in row.iter().enumerate() {
                if let Some((key, _)) = info {
                    map.entry(*key).or_default().push((d, i));
                }
            }
        }
        map
    })
}

/// The expected level of every problem: the lowest score over every
/// construction that shows the same problem. generate() picks candidates
/// from it, and assemble() confirms the level with the finite checks.
pub fn problem_levels() -> &'static Vec<Vec<Option<u8>>> {
    static CELL: OnceLock<Vec<Vec<Option<u8>>>> = OnceLock::new();
    CELL.get_or_init(|| {
        built_info()
            .iter()
            .map(|row| {
                row.iter()
                    .map(|info| {
                        let (key, _) = info.as_ref()?;
                        let best = index()[key].iter().filter_map(|&(d, i)| built_info()[d][i].as_ref().map(|x| x.1)).min()?;
                        best.1
                    })
                    .collect()
            })
            .collect()
    })
}

pub fn find_def(family: &str, variant: &str) -> Option<usize> {
    defs().iter().position(|d| d.family == family && d.id == variant)
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Recipe {
    pub schema_version: String,
    pub rules_version: String,
    pub engine_version: String,
    pub rng_version: String,
    pub family: String,
    pub variant: String,
    pub seed: String,
    pub parameters: BTreeMap<String, String>,
    /// The id of the problem this recipe built. Recipes written before it
    /// was added have none; replay() then compares the versions only.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub problem_id: String,
    /// The digest of how the problem was written, to tell when that changed.
    /// Recipes without it have it as their problem_id (or have none).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub problem_hash: String,
}

#[derive(Clone, Debug, Serialize)]
pub struct RouteOut {
    pub family: String,
    pub variant: String,
    pub label: String,
    pub operations: Vec<String>,
    pub score: u32,
    pub level: Option<u8>,
    pub steps: Vec<Step>,
    pub complete: bool,
    pub alternative: bool,
    /// see taxonomy::Route
    #[serde(skip)]
    first: bool,
    #[serde(skip)]
    brute: bool,
    /// the transformation that opens this route, with the numbers of the problem
    #[serde(skip)]
    key: Option<String>,
}

#[derive(Clone, Debug, Serialize)]
pub struct Generated {
    pub id: String,
    pub recipe: Recipe,
    pub family: String,
    pub family_label: String,
    pub variant: String,
    pub variant_label: String,
    pub pattern: String,
    pub pattern_label: String,
    pub chapter: String,
    pub lean_tier: String,
    pub kind: Kind,
    pub level: u8,
    pub score: u32,
    pub statement: String,
    pub display: Option<String>,
    pub answer: String,
    pub hint: String,
    /// the substitution itself, where the operation's name does not say it
    pub concrete_hint: Option<String>,
    pub routes: Vec<RouteOut>,
    pub checks: Vec<CheckRecord>,
    /// Set by replay() when the recipe was written by other rules or another
    /// engine: what may have changed since.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub notice: Option<String>,
}

/// Score every registered route of every construction that shows this problem.
/// The first complete one is the solution shown: a route registered as `first`,
/// otherwise the lowest score.
fn routes_for(key: &str, own: (usize, &Params, &Built)) -> Vec<RouteOut> {
    let tax = taxonomy::get();
    let mut matches: Vec<(usize, Params, Built)> = vec![(own.0, own.1.clone(), own.2.clone())];
    if let Some(list) = index().get(key) {
        for (d, i) in list {
            let p = &spaces()[*d].params[*i];
            if *d == own.0 && p == own.1 {
                continue;
            }
            if let Ok(b) = (defs()[*d].build)(p) {
                matches.push((*d, p.clone(), b));
            }
        }
    }
    let mut out: Vec<RouteOut> = Vec::new();
    for (d, _p, b) in matches {
        let def = &defs()[d];
        let Some((_, v)) = tax.variant(def.family, def.id) else { continue };
        let complete = check_all(&b.claims).iter().all(|r| r.passed);
        let score = tax.route_score(&v.operations);
        if out.iter().any(|r| r.family == def.family && r.variant == def.id && !r.alternative) {
            continue;
        }
        let replaced = v.alternatives.iter().enumerate().any(|(i, a)| a.first && b.has_alternative(i));
        out.push(RouteOut {
            first: false,
            brute: false,
            key: b.key.clone().or_else(|| v.hint.clone()),
            family: def.family.into(),
            variant: def.id.into(),
            label: v.route.as_ref().unwrap_or(&v.label).clone(),
            operations: tax.operation_labels(&v.operations),
            score,
            level: tax.level(score, &v.operations),
            steps: b.steps.clone(),
            complete,
            alternative: replaced,
        });
        for (i, alt) in v.alternatives.iter().enumerate() {
            if alt.only.is_some() && !b.has_alternative(i) {
                continue;
            }
            let score = tax.route_score(&alt.operations);
            let steps = b.alternatives.get(i).cloned().unwrap_or_default();
            out.push(RouteOut {
                first: alt.first,
                brute: alt.brute,
                key: b.alternative_keys.get(i).cloned().flatten().or_else(|| b.key.clone()),
                family: def.family.into(),
                variant: def.id.into(),
                label: alt.label.clone(),
                operations: tax.operation_labels(&alt.operations),
                score,
                level: tax.level(score, &alt.operations),
                complete: complete && !steps.is_empty(),
                steps,
                alternative: !alt.first,
            });
        }
    }
    out.sort_by_key(|r| (!r.complete, !r.first, r.brute, r.score, r.level, r.alternative));
    out
}

/// The id of a problem: that of the construction itself, or the smallest one
/// where several constructions show the same problem.
fn problem_id(d: usize, p: &Params, key: &str) -> Result<String, String> {
    let own = std::iter::once((d, p));
    let others = index().get(key).into_iter().flatten().map(|&(d, i)| (d, &spaces()[d].params[i]));
    own.chain(others)
        .filter_map(|(d, p)| codes::id(defs()[d].family, defs()[d].id, p))
        .min()
        .ok_or_else(|| "問題の番号がありません（scripts/ids.py で付けます）".into())
}

/// Ids were these digests up to version 0.10: digest → today's id.
fn old_ids() -> &'static HashMap<String, String> {
    static CELL: OnceLock<HashMap<String, String>> = OnceLock::new();
    CELL.get_or_init(|| {
        index()
            .iter()
            .filter_map(|(key, list)| {
                let (d, i) = *list.first()?;
                Some((problem_hash(key), problem_id(d, &spaces()[d].params[i], key).ok()?))
            })
            .collect()
    })
}

fn is_old_id(id: &str) -> bool {
    id.len() == 16 && id.bytes().all(|b| b.is_ascii_hexdigit())
}

fn current_id(id: &str) -> &str {
    if is_old_id(id) {
        old_ids().get(id).map_or(id, String::as_str)
    } else {
        id
    }
}

fn problem_hash(key: &str) -> String {
    let digest = Sha256::digest(key.as_bytes());
    digest.iter().take(8).map(|b| format!("{b:02x}")).collect()
}

pub fn q_text(v: &crate::expr::Q) -> String {
    if v.is_integer() {
        v.numer().to_string()
    } else {
        format!("{}/{}", v.numer(), v.denom())
    }
}
fn parse_q(s: &str) -> Result<crate::expr::Q, String> {
    let bad = || format!("係数 {s} を読めません");
    match s.split_once('/') {
        Some((n, d)) => {
            let (n, d): (i128, i128) = (n.trim().parse().map_err(|_| bad())?, d.trim().parse().map_err(|_| bad())?);
            if d == 0 {
                return Err(bad());
            }
            Ok(crate::expr::q(n, d))
        }
        None => Ok(crate::expr::qi(s.trim().parse().map_err(|_| bad())?)),
    }
}

/// Build, check and classify one construction.
pub fn assemble(d: usize, p: &Params, seed: u64) -> Result<Generated, String> {
    let tax = taxonomy::get();
    let def = &defs()[d];
    let built = (def.build)(p)?;
    let checks = check_all(&built.claims);
    let key = built.key();
    let routes = routes_for(&key, (d, p, &built));
    let shown = routes.iter().find(|r| r.complete).ok_or("完全に確かめられた解法がありません")?;
    let best = routes.iter().filter(|r| r.complete && !r.brute).min_by_key(|r| (r.score, r.level)).ok_or("難易度を決める解法がありません")?;
    let level = best.level.ok_or("スコアがLv1〜5の区間の外です")?;
    let (family, variant) = tax.variant(def.family, def.id).ok_or("登録表にない細分類です")?;
    let id = problem_id(d, p, &key)?;
    let recipe = Recipe {
        schema_version: SCHEMA_VERSION.into(),
        rules_version: tax.rules_version.clone(),
        engine_version: ENGINE_VERSION.into(),
        rng_version: RNG_VERSION.into(),
        family: def.family.into(),
        variant: def.id.into(),
        seed: seed.to_string(),
        parameters: p.iter().map(|(k, v)| (k.clone(), q_text(v))).collect(),
        problem_id: id.clone(),
        problem_hash: problem_hash(&key),
    };
    Ok(Generated {
        notice: None,
        id,
        recipe,
        family: family.id.clone(),
        family_label: family.label.clone(),
        variant: variant.id.clone(),
        variant_label: variant.label.clone(),
        pattern: family.pattern.clone(),
        pattern_label: tax.patterns.get(&family.pattern).cloned().unwrap_or_default(),
        chapter: family.chapter.clone(),
        lean_tier: variant.lean.clone().unwrap_or_else(|| family.lean.clone()),
        kind: built.kind.ok_or("問題の種類がありません")?,
        level,
        score: best.score,
        statement: built.statement.clone(),
        display: built.display.clone(),
        answer: built.answer.clone(),
        hint: shown.operations.join(" → "),
        concrete_hint: shown.key.clone(),
        routes,
        checks,
    })
}

pub fn replay(recipe: &Recipe) -> Result<Generated, String> {
    if recipe.schema_version != SCHEMA_VERSION {
        return Err(format!("Recipe の形式 {} には対応していません", recipe.schema_version));
    }
    let d = find_def(&recipe.family, &recipe.variant).ok_or("この問題の細分類は、今の出題範囲にありません（出題範囲の見直しで外したか、作り直しました）")?;
    let mut p = Params::new();
    for (k, v) in &recipe.parameters {
        p.insert(k.clone(), parse_q(v)?);
    }
    if !spaces()[d].params.contains(&p) {
        return Err("この係数の問題は、今の出題範囲にありません（答えが短くまとまる係数だけを出題します）".into());
    }
    let seed: u64 = recipe.seed.parse().map_err(|_| "seed を読めません")?;
    let mut g = assemble(d, &p, seed)?;
    if g.checks.iter().any(|c| !c.passed) {
        return Err("有限の検査に通りません".into());
    }
    g.notice = replay_notice(recipe, &g);
    Ok(g)
}

/// The problem with this id (Generated::id, or one of the old ids), if it is offered.
pub fn find(id: &str) -> Result<Generated, String> {
    let none = || "指定された問題は、今の出題範囲にありません".to_string();
    let (family, variant, text) = codes::lookup(current_id(id)).ok_or_else(none)?;
    let d = find_def(family, variant).ok_or_else(none)?;
    let p = spaces()[d].params.iter().find(|p| codes::params_text(p) == text).ok_or_else(none)?;
    assemble(d, p, 0)
}

/// The claims of the problem that a recipe builds.
pub fn claims(recipe: &Recipe) -> Result<Vec<Claim>, String> {
    let d = find_def(&recipe.family, &recipe.variant).ok_or("この問題の細分類は、今の出題範囲にありません（出題範囲の見直しで外したか、作り直しました）")?;
    let mut p = Params::new();
    for (k, v) in &recipe.parameters {
        p.insert(k.clone(), parse_q(v)?);
    }
    Ok((defs()[d].build)(&p)?.claims)
}

/// What the person who opens an old link should know: the problem or the way
/// it is written changed, or only the rules and the engine that write the solution.
fn replay_notice(recipe: &Recipe, g: &Generated) -> Option<String> {
    let mut changed: Vec<String> = Vec::new();
    if recipe.rules_version != g.recipe.rules_version {
        changed.push(format!("生成規則 {} → {}", recipe.rules_version, g.recipe.rules_version));
    }
    if recipe.engine_version != g.recipe.engine_version {
        changed.push(format!("エンジン {} → {}", recipe.engine_version, g.recipe.engine_version));
    }
    if recipe.rng_version != g.recipe.rng_version {
        changed.push(format!("乱数 {} → {}", recipe.rng_version, g.recipe.rng_version));
    }
    let versions = if changed.is_empty() { String::new() } else { format!("（{}）", changed.join("、")) };
    let written = if !recipe.problem_hash.is_empty() {
        &recipe.problem_hash
    } else if is_old_id(&recipe.problem_id) {
        &recipe.problem_id
    } else {
        ""
    };
    if !written.is_empty() && written != g.recipe.problem_hash {
        let why = if changed.is_empty() { "リンクを作った後に、生成の内容が変わりました。".to_string() } else { format!("リンクを作った後に、生成規則が更新されました{versions}。") };
        return Some(format!("このリンクを作ったときの問題から、問題か、その式の書き方が変わっています。{why}"));
    }
    if changed.is_empty() {
        return None;
    }
    if written.is_empty() {
        Some(format!("このリンクは以前の生成規則で作られました{versions}。同じ係数で作り直しましたが、問題・解説・難易度が当時と違うことがあります。"))
    } else {
        Some(format!("このリンクは以前の生成規則で作られました{versions}。問題は同じですが、解説や難易度が当時と違うことがあります。"))
    }
}

/// The level of each construction at its example parameters.
pub fn variant_levels() -> &'static Vec<Option<u8>> {
    static CELL: OnceLock<Vec<Option<u8>>> = OnceLock::new();
    CELL.get_or_init(|| {
        let tax = taxonomy::get();
        defs()
            .iter()
            .enumerate()
            .map(|(i, d)| {
                let b = (d.build)(&example_params(i)).ok()?;
                tax.variant(d.family, d.id).and_then(|(_, v)| tax.rank(v, |i| b.has_alternative(i)).1)
            })
            .collect()
    })
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct HistoryItem {
    pub id: String,
    #[serde(default)]
    pub family: String,
    #[serde(default)]
    pub variant: String,
    /// 0 in histories written before the kinds were balanced
    #[serde(default)]
    pub level: u8,
}

/// Whether each construction asks a definite integral.
fn is_definite(d: usize) -> bool {
    static CELL: OnceLock<Vec<bool>> = OnceLock::new();
    CELL.get_or_init(|| defs().iter().map(|def| matches!((def.build)(&(def.example)()), Ok(b) if b.kind == Some(Kind::Definite))).collect())[d]
}

#[derive(Clone, Debug, Serialize)]
pub struct CatalogFamily {
    pub id: String,
    pub label: String,
    pub pattern: String,
    pub pattern_label: String,
    pub levels: Vec<u8>,
    pub variants: Vec<CatalogVariant>,
}
#[derive(Clone, Debug, Serialize)]
pub struct CatalogVariant {
    pub id: String,
    pub label: String,
    pub level: Option<u8>,
    pub problems: usize,
    /// Problems of each level ("1".."5"), by each problem's own level.
    pub by_level: BTreeMap<u8, usize>,
}

pub fn catalog() -> Vec<CatalogFamily> {
    let tax = taxonomy::get();
    tax.families
        .iter()
        .map(|f| {
            let variants: Vec<CatalogVariant> = f
                .variants
                .iter()
                .map(|v| {
                    let d = find_def(&f.id, &v.id);
                    let mut by_level: BTreeMap<u8, usize> = BTreeMap::new();
                    if let Some(d) = d {
                        for l in problem_levels()[d].iter().flatten() {
                            *by_level.entry(*l).or_default() += 1;
                        }
                    }
                    CatalogVariant {
                        id: v.id.clone(),
                        label: v.label.clone(),
                        level: d.and_then(|d| variant_levels()[d]),
                        problems: d.map(|d| spaces()[d].offered).unwrap_or(0),
                        by_level,
                    }
                })
                .collect();
            let mut levels: Vec<u8> = variants.iter().flat_map(|v| v.by_level.keys().copied()).collect();
            levels.sort();
            levels.dedup();
            CatalogFamily {
                id: f.id.clone(),
                label: f.label.clone(),
                pattern: f.pattern.clone(),
                pattern_label: tax.patterns.get(&f.pattern).cloned().unwrap_or_default(),
                levels,
                variants,
            }
        })
        .collect()
}

/// Choose and build a problem of the requested level: an indefinite integral
/// two times out of three where the level has both kinds, then the least used
/// pattern first, then the least used variant in it (seeded ties).
pub fn generate(level: u8, family: Option<&str>, seed: u64, history: &[HistoryItem]) -> Result<Generated, String> {
    let tax = taxonomy::get();
    let history: Vec<&HistoryItem> = history.iter().rev().take(HISTORY_LIMIT).collect();
    let recent: Vec<&str> = history.iter().take(RECENT_EXCLUDED).map(|h| current_id(&h.id)).collect();
    let seen: std::collections::HashSet<&str> = history.iter().map(|h| current_id(&h.id)).collect();
    let mut rng = ChaCha8Rng::seed_from_u64(seed);
    // every construction with at least one problem of this level, whatever
    // the level of its example
    let mut candidates: Vec<usize> = (0..defs().len())
        .filter(|&d| problem_levels()[d].contains(&Some(level)))
        .filter(|&d| family.is_none_or(|f| defs()[d].family == f))
        .collect();
    if candidates.is_empty() {
        return Err(match family {
            Some(f) => format!("系統 {} には Lv{} の細分類がありません", tax.family(f).map(|x| x.label.as_str()).unwrap_or(f), level),
            None => format!("Lv{level} の細分類がありません"),
        });
    }
    let pattern_of = |d: usize| tax.family(defs()[d].family).map(|f| f.pattern.clone()).unwrap_or_default();
    // the kinds of the problems already given at this level
    let given: Vec<bool> = history.iter().filter(|h| h.level == level).filter_map(|h| find_def(&h.family, &h.variant)).map(is_definite).collect();
    let want_definite = (given.iter().filter(|&&k| k).count() + 1) * DEFINITE_EVERY <= given.len() + 1;
    let mut budget = CANDIDATE_LIMIT;
    let mut fallback: Option<Generated> = None;
    // Lv5 can hold fewer problems than are excluded as recent: then the one
    // given longest ago comes back.
    let mut oldest: Option<(usize, Generated)> = None;
    while !candidates.is_empty() && budget > 0 {
        let mut pattern_count: BTreeMap<String, usize> = BTreeMap::new();
        let mut variant_count: BTreeMap<(String, String), usize> = BTreeMap::new();
        for h in &history {
            if let Some(f) = tax.family(&h.family) {
                *pattern_count.entry(f.pattern.clone()).or_default() += 1;
            }
            *variant_count.entry((h.family.clone(), h.variant.clone())).or_default() += 1;
        }
        // the wanted kind while it has candidates, then the other one
        let of_kind: Vec<usize> = candidates.iter().copied().filter(|&d| is_definite(d) == want_definite).collect();
        let open = if of_kind.is_empty() { &candidates } else { &of_kind };
        // the least used variants first, so that no kind comes back while
        // another has not been given; among them the least used pattern
        let count = |d: usize| variant_count.get(&(defs()[d].family.to_string(), defs()[d].id.to_string())).copied().unwrap_or(0);
        let min_variant = open.iter().map(|&d| count(d)).min().unwrap();
        let fresh: Vec<usize> = open.iter().copied().filter(|&d| count(d) == min_variant).collect();
        let used = |d: usize| pattern_count.get(&pattern_of(d)).copied().unwrap_or(0);
        let min_pattern = fresh.iter().map(|&d| used(d)).min().unwrap();
        let mut patterns: Vec<String> = fresh.iter().filter(|&&d| used(d) == min_pattern).map(|&d| pattern_of(d)).collect();
        patterns.sort();
        patterns.dedup();
        let pattern = &patterns[rng.gen_range(0..patterns.len())];
        let pool: Vec<usize> = fresh.iter().copied().filter(|&d| &pattern_of(d) == pattern).collect();
        let d = pool[rng.gen_range(0..pool.len())];
        let space = &spaces()[d].params;
        let mut order: Vec<usize> = (0..space.len()).filter(|&i| problem_levels()[d][i] == Some(level)).collect();
        for i in (1..order.len()).rev() {
            let j = rng.gen_range(0..=i);
            order.swap(i, j);
        }
        for &i in order.iter().take(CANDIDATES_PER_VARIANT) {
            if budget == 0 {
                break;
            }
            budget -= 1;
            let Ok(g) = assemble(d, &space[i], seed) else { continue };
            if g.level != level || g.checks.iter().any(|c| !c.passed) {
                continue;
            }
            if let Some(age) = recent.iter().position(|id| *id == g.id) {
                if oldest.as_ref().is_none_or(|(a, _)| age > *a) {
                    oldest = Some((age, g));
                }
                continue;
            }
            if !seen.contains(g.id.as_str()) {
                return Ok(g);
            }
            fallback.get_or_insert(g);
        }
        candidates.retain(|&c| c != d);
    }
    fallback.or(oldest.map(|(_, g)| g)).ok_or_else(|| format!("Lv{level} の問題を探索の上限内で作れませんでした"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fresh() -> Generated {
        generate(3, None, 11, &[]).expect("generate")
    }

    #[test]
    fn replay_of_a_fresh_recipe_has_no_notice() {
        let g = fresh();
        let r = replay(&g.recipe).expect("replay");
        assert_eq!(r.id, g.id);
        assert_eq!(r.notice, None);
    }

    #[test]
    fn replay_says_when_only_the_versions_changed() {
        let g = fresh();
        let mut recipe = g.recipe.clone();
        recipe.rules_version = "old-rules".into();
        let notice = replay(&recipe).expect("replay").notice.expect("notice");
        assert!(notice.contains("問題は同じ"), "{notice}");
        assert!(notice.contains("old-rules"), "{notice}");
    }

    #[test]
    fn replay_says_when_the_problem_changed() {
        let g = fresh();
        let mut recipe = g.recipe.clone();
        recipe.problem_hash = "0000000000000000".into();
        let notice = replay(&recipe).expect("replay").notice.expect("notice");
        assert!(notice.contains("問題か、その式の書き方が変わっています"), "{notice}");
    }

    #[test]
    fn find_gives_the_problem_of_an_id() {
        let g = fresh();
        let found = find(&g.id).expect("find");
        assert_eq!((&found.id, found.level), (&g.id, g.level));
        assert!(find("0000000000000000").is_err() && find("99-01-001").is_err() && find("01-01-000").is_err());
    }

    /// Links made up to version 0.10 carry a digest as the id.
    #[test]
    fn old_ids_still_find_their_problem() {
        let g = fresh();
        let old = g.recipe.problem_hash.clone();
        assert_eq!(find(&old).expect("find").id, g.id);
        let mut recipe = g.recipe.clone();
        (recipe.problem_id, recipe.problem_hash) = (old.clone(), String::new());
        assert_eq!(replay(&recipe).expect("replay").notice, None);
        recipe.problem_id = "0000000000000000".into();
        assert!(replay(&recipe).expect("replay").notice.is_some());
        let history = [HistoryItem { id: old, family: g.family.clone(), variant: g.variant.clone(), level: g.level }];
        assert_ne!(generate(3, None, 11, &history).expect("generate").id, g.id);
    }

    /// taxonomy/ids.txt has every problem; the id of each leads back to it.
    #[test]
    fn every_problem_has_an_id() {
        let mut ids: HashMap<String, &str> = HashMap::new();
        for (d, def) in defs().iter().enumerate() {
            for (p, info) in space(d).params.iter().zip(&built_info()[d]) {
                let Some((key, _)) = info else { continue };
                let own = codes::id(def.family, def.id, p).unwrap_or_else(|| panic!("{}/{} {}: run scripts/ids.py", def.family, def.id, codes::params_text(p)));
                assert_eq!(codes::lookup(&own), Some((def.family, def.id, codes::params_text(p).as_str())));
                assert!(ids.insert(own, key).is_none());
                let shown = problem_id(d, p, key).unwrap();
                assert!(codes::lookup(&shown).is_some());
            }
        }
        for (key, list) in index() {
            let shown: std::collections::HashSet<String> = list.iter().map(|&(d, i)| problem_id(d, &spaces()[d].params[i], key).unwrap()).collect();
            assert_eq!(shown.len(), 1);
        }
    }

    #[test]
    fn recipes_without_a_problem_id_still_replay() {
        let g = fresh();
        let mut json = serde_json::to_value(&g.recipe).unwrap();
        json.as_object_mut().unwrap().remove("problem_id");
        json.as_object_mut().unwrap().remove("problem_hash");
        let mut recipe: Recipe = serde_json::from_value(json.clone()).expect("old recipe parses");
        assert_eq!(replay(&recipe).expect("replay").notice, None);
        recipe.engine_version = "0.0.1".into();
        let notice = replay(&recipe).expect("replay").notice.expect("notice");
        assert!(notice.contains("当時と違うことがあります") && !notice.contains("問題は同じ"), "{notice}");
    }

    #[test]
    fn every_problem_is_reachable_from_its_expected_level() {
        // generate() picks candidates by problem_levels(); a level outside 1..=5
        // would leave the problem out of every pool
        for row in problem_levels() {
            for l in row.iter().flatten() {
                assert!((1..=5).contains(l));
            }
        }
    }

    /// The problem of a kind with these parameters.
    fn problem(family: &str, variant: &str, wanted: &[(&str, i128)]) -> Generated {
        let d = find_def(family, variant).expect("kind");
        let p = space(d).params.iter().find(|p| wanted.iter().all(|(k, v)| p.i(k) == *v)).expect("parameters");
        assemble(d, p, 0).expect("assemble")
    }

    #[test]
    fn the_solution_easier_to_notice_comes_first() {
        // only for x^2 + a: the other powers keep their own solution first
        let square = problem("scale_radical", "one_over_power", &[("n", 2)]);
        let labels = |g: &Generated| g.routes.iter().map(|r| (r.label.clone(), r.alternative)).collect::<Vec<_>>();
        assert_eq!(labels(&square), [("x=√a tanθ と置く".to_string(), false), ("根号の中から xⁿ をくくり出す".to_string(), true)]);
        assert!(square.concrete_hint.unwrap().contains("\\tan"));
        let cube = problem("scale_radical", "one_over_power", &[("n", 3)]);
        assert_eq!(labels(&cube), [("根号の中から xⁿ をくくり出す".to_string(), false)]);
        assert!(square.level < cube.level);
    }

    #[test]
    fn expanding_everything_is_shown_last_and_does_not_set_the_level() {
        for (family, variant) in [("scale_fraction", "ratio_power"), ("scale_radical", "multiply_inside")] {
            let g = problem(family, variant, &[]);
            let last = g.routes.last().unwrap();
            assert!(last.brute && last.complete && last.alternative && last.score < g.score, "{variant}");
            assert_eq!(g.score, g.routes[0].score);
        }
    }

    #[test]
    fn an_alternative_has_steps_exactly_where_it_applies() {
        for (d, def) in defs().iter().enumerate() {
            let Some((_, v)) = taxonomy::get().variant(def.family, def.id) else { continue };
            let built: Vec<Built> = space(d).params.iter().filter_map(|p| (def.build)(p).ok()).collect();
            for b in &built {
                assert_eq!(b.alternatives.len(), v.alternatives.len(), "{}/{}", def.family, def.id);
            }
            for (i, a) in v.alternatives.iter().enumerate() {
                let n = built.iter().filter(|b| b.has_alternative(i)).count();
                let expected = if a.only.is_some() { n > 0 && n < built.len() || built.len() == 1 } else { n == built.len() };
                assert!(expected, "{}/{} {}: {n} of {}", def.family, def.id, a.label, built.len());
            }
        }
    }

    #[test]
    fn a_level_with_few_problems_keeps_giving_one() {
        let mut history: Vec<HistoryItem> = Vec::new();
        for seed in 0..RECENT_EXCLUDED as u64 + 5 {
            let g = generate(5, None, seed, &history).expect("generate");
            assert_ne!(history.last().map(|h| h.id.as_str()), Some(g.id.as_str()));
            history.push(HistoryItem { id: g.id, family: g.family, variant: g.variant, level: 5 });
        }
    }

    #[test]
    fn every_registered_kind_keeps_a_problem() {
        // a kind whose answers are all too long would never be served
        let empty: Vec<String> = taxonomy::get()
            .families
            .iter()
            .flat_map(|f| f.variants.iter().map(move |v| (f, v)))
            .filter_map(|(f, v)| find_def(&f.id, &v.id).map(|d| (d, format!("{}/{}", f.id, v.id))))
            .filter(|(d, _)| space(*d).offered == 0)
            .map(|(_, name)| name)
            .collect();
        assert!(empty.is_empty(), "no problem has a short answer: {empty:?}");
    }
}
