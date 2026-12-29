//! Command-line tool: audit every construction, print examples for the
//! registry parity check, dump claims for the independent sympy audit and
//! generate problems.
use integral_lab::check::check_all;
use integral_lab::bank;
use integral_lab::codes;
use integral_lab::engine::{self, defs, Generated, HistoryItem, Recipe};
use integral_lab::expr::sympy;
use integral_lab::latex;
use integral_lab::model::Claim;
use integral_lab::taxonomy;
use serde_json::{json, Value};
use std::collections::BTreeMap;

fn claim_json(c: &Claim) -> Value {
    match c {
        Claim::Anti { f, big_f, v, points } => json!({"type": "anti", "f": sympy(f), "F": sympy(big_f), "v": v.to_string(), "points": points}),
        Claim::Def { f, v, a, b, value } => json!({"type": "def", "f": sympy(f), "v": v.to_string(), "a": sympy(a), "b": sympy(b), "value": sympy(value)}),
        Claim::Val { expr, value } => json!({"type": "val", "expr": sympy(expr), "value": sympy(value)}),
    }
}

/// A problem of the bank and the claims that Lean has to prove for it.
fn entry(g: &Generated) -> Result<Value, String> {
    let claims = engine::claims(&g.recipe)?;
    Ok(json!({"problem": g, "claims": claims.iter().map(claim_json).collect::<Vec<_>>()}))
}

/// The problems of the recipes (a JSON array) on the standard input.
fn replay_input() -> Result<Vec<Generated>, String> {
    let recipes: Vec<Recipe> = serde_json::from_reader(std::io::stdin()).map_err(|e| format!("Recipe を読めません: {e}"))?;
    recipes
        .iter()
        .map(|r| {
            let g = engine::replay(r).map_err(|e| format!("{}: {e}", r.problem_id))?;
            match &g.notice {
                Some(n) => Err(format!("{}: {n}", r.problem_id)),
                None => Ok(g),
            }
        })
        .collect()
}

fn or_exit<T>(result: Result<T, String>) -> T {
    result.unwrap_or_else(|e| {
        eprintln!("{e}");
        std::process::exit(1)
    })
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let command = args.get(1).map(String::as_str).unwrap_or("audit");
    let opt = |name: &str| args.iter().position(|a| a == name).and_then(|i| args.get(i + 1)).cloned();
    match command {
        "examples" => {
            for (di, d) in defs().iter().enumerate() {
                let p = engine::example_params(di);
                let built = (d.build)(&p);
                let line = match built {
                    Ok(b) => json!({"family": d.family, "variant": d.id, "statement": b.statement, "display": b.display, "answer": b.answer, "claims": b.claims.iter().map(claim_json).collect::<Vec<_>>()}),
                    Err(e) => json!({"family": d.family, "variant": d.id, "error": e}),
                };
                println!("{line}");
            }
        }
        "params" => {
            // every problem that can be offered, for scripts/ids.py
            for (di, d) in defs().iter().enumerate() {
                for p in engine::space(di).params.iter().filter(|p| (d.build)(p).is_ok()) {
                    println!("{}/{} {}", d.family, d.id, codes::params_text(p));
                }
            }
        }
        "claims" => {
            // every parameter set (or every k-th) of every construction
            let every: usize = opt("--every").and_then(|v| v.parse().ok()).unwrap_or(1);
            for (di, d) in defs().iter().enumerate() {
                for (i, p) in engine::space(di).params.iter().enumerate() {
                    if i % every != 0 {
                        continue;
                    }
                    if let Ok(b) = (d.build)(p) {
                        println!("{}", json!({"family": d.family, "variant": d.id, "params": format!("{:?}", p), "statement": b.statement, "display": b.display, "answer": b.answer, "steps": b.steps, "alternatives": b.alternatives, "claims": b.claims.iter().map(claim_json).collect::<Vec<_>>()}));
                    }
                }
            }
        }
        "sizes" => {
            // what the clean-answer rule keeps of each construction
            for (di, d) in defs().iter().enumerate() {
                let s = engine::space(di);
                let (size, answer) = s.largest.clone().map(|(n, a)| (n.to_string(), a)).unwrap_or_default();
                println!("{}/{}\t{}\t{}\t{size}\t{answer}", d.family, d.id, s.offered, s.dropped);
            }
        }
        "generate" => {
            let level: u8 = opt("--level").and_then(|v| v.parse().ok()).unwrap_or(1);
            let seed: u64 = opt("--seed").and_then(|v| v.parse().ok()).unwrap_or(1);
            let family = opt("--family");
            match engine::generate(level, family.as_deref(), seed, &[] as &[HistoryItem]) {
                Ok(g) => println!("{}", serde_json::to_string_pretty(&g).unwrap()),
                Err(e) => {
                    eprintln!("{e}");
                    std::process::exit(1)
                }
            }
        }
        "bank" => {
            // choose the problems of a bank (scripts/bank.py proves them)
            let seed: u64 = opt("--seed").and_then(|v| v.parse().ok()).unwrap_or(1);
            let per_level: usize = opt("--per-level").and_then(|v| v.parse().ok()).unwrap_or(30);
            let problems = or_exit(bank::select(seed, per_level));
            for level in bank::LEVELS {
                let n = problems.iter().filter(|g| g.level == level).count();
                if n < per_level {
                    eprintln!("Lv{level} の異なる問題は {n} 問だけです");
                }
            }
            let entries: Vec<Value> = or_exit(problems.iter().map(entry).collect());
            println!("{}", json!({"engine_version": engine::ENGINE_VERSION, "rules_version": taxonomy::get().rules_version, "selection_policy_version": engine::SELECTION_VERSION, "entries": entries}));
        }
        "replay" => {
            let entries: Vec<Value> = or_exit(or_exit(replay_input()).iter().map(entry).collect());
            println!("{}", json!(entries));
        }
        "tex" => {
            let problems = or_exit(replay_input());
            print!("{}", latex::workbook(&problems, args.iter().any(|a| a == "--answers")));
        }
        _ => {
            // audit: build and check every parameter set; report levels
            let tax = taxonomy::get();
            let mut failures = 0;
            let mut missing = Vec::new();
            for f in &tax.families {
                for v in &f.variants {
                    if engine::find_def(&f.id, &v.id).is_none() {
                        missing.push(format!("{}/{}", f.id, v.id));
                    }
                }
            }
            let mut by_level: BTreeMap<String, usize> = BTreeMap::new();
            let mut total = 0;
            let only = opt("--only");
            for (di, d) in defs().iter().enumerate() {
                if let Some(o) = &only {
                    if !format!("{}/{}", d.family, d.id).starts_with(o.as_str()) {
                        continue;
                    }
                }
                if tax.variant(d.family, d.id).is_none() {
                    println!("NOT IN TAXONOMY {}/{}", d.family, d.id);
                    failures += 1;
                }
                let space = &engine::space(di).params;
                let ex = (d.example)();
                if !(d.space)().contains(&ex) {
                    println!("EXAMPLE OUTSIDE SPACE {}/{}", d.family, d.id);
                    failures += 1;
                }
                let mut levels: BTreeMap<String, usize> = BTreeMap::new();
                let mut fails = 0;
                for (pi, p) in space.iter().enumerate() {
                    total += 1;
                    match engine::assemble(di, p, 0) {
                        Ok(g) => {
                            // generate() picks by the expected level, so a problem whose
                            // confirmed level differs could never be served
                            let expected = engine::problem_levels()[di][pi];
                            if expected != Some(g.level) {
                                fails += 1;
                                if fails <= 3 {
                                    println!("UNREACHABLE {}/{} {:?}: expected {:?}, confirmed Lv{}", d.family, d.id, p, expected, g.level);
                                }
                            }
                            let bad: Vec<_> = g.checks.iter().filter(|c| !c.passed).collect();
                            if !bad.is_empty() {
                                fails += 1;
                                if fails <= 3 {
                                    println!("FAIL {}/{} {:?}: {}", d.family, d.id, p, bad[0].detail);
                                }
                            }
                            *levels.entry(format!("Lv{}", g.level)).or_default() += 1;
                        }
                        Err(e) => {
                            *levels.entry("rejected".into()).or_default() += 1;
                            if e != "割り切れる" && !e.starts_with("除外") {
                                fails += 1;
                                if fails <= 3 {
                                    println!("ERROR {}/{} {:?}: {e}", d.family, d.id, p);
                                }
                            }
                        }
                    }
                }
                let _ = check_all(&[]);
                failures += fails;
                let ex_level = engine::variant_levels()[di];
                println!("{:<45} space={:<4} registry=Lv{:?} {:?}", format!("{}/{}", d.family, d.id), space.len(), ex_level.unwrap_or(0), levels);
                for (k, n) in levels {
                    *by_level.entry(k).or_default() += n;
                }
            }
            println!("constructions={} problems={} {:?}", defs().len(), total, by_level);
            if only.is_none() && !missing.is_empty() {
                println!("MISSING {} variants: {}", missing.len(), missing.join(", "));
            }
            if failures > 0 || (only.is_none() && !missing.is_empty()) {
                println!("FAILURES {failures}");
                std::process::exit(1);
            }
        }
    }
}
