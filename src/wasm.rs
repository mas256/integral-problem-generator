//! Browser binding: JSON in, JSON out.
use crate::engine::{self, HistoryItem, Recipe};
use serde::Serialize;
use wasm_bindgen::prelude::*;

fn ok<T: Serialize>(v: &T) -> String {
    serde_json::json!({ "ok": true, "value": v }).to_string()
}
fn err(e: impl std::fmt::Display) -> String {
    serde_json::json!({ "ok": false, "error": e.to_string() }).to_string()
}

/// Versions of the schema, rules and engine.
#[wasm_bindgen]
pub fn versions() -> String {
    let tax = crate::taxonomy::get();
    ok(&serde_json::json!({
        "schema": engine::SCHEMA_VERSION,
        "rules": tax.rules_version,
        "engine": engine::ENGINE_VERSION,
        "rng": engine::RNG_VERSION,
        "selection": engine::SELECTION_VERSION,
    }))
}

/// Families and variants with their levels.
#[wasm_bindgen]
pub fn catalog() -> String {
    ok(&engine::catalog())
}

/// Generate a problem. `family` may be empty; `history` is a JSON array of
/// {id, family, variant}.
#[wasm_bindgen]
pub fn generate(level: u8, family: &str, seed: f64, history: &str) -> String {
    let history: Vec<HistoryItem> = serde_json::from_str(history).unwrap_or_default();
    let family = if family.is_empty() { None } else { Some(family) };
    match engine::generate(level, family, seed as u64, &history) {
        Ok(g) => ok(&g),
        Err(e) => err(e),
    }
}

/// The TeX document of the problem of a Recipe (JSON).
#[wasm_bindgen]
pub fn tex(recipe: &str, answers: bool) -> String {
    match serde_json::from_str::<Recipe>(recipe) {
        Ok(r) => match engine::replay(&r) {
            Ok(g) => ok(&crate::latex::document(&g, answers)),
            Err(e) => err(e),
        },
        Err(e) => err(format!("Recipe を読めません: {e}")),
    }
}

/// The problem with this id.
#[wasm_bindgen]
pub fn find(id: &str) -> String {
    match engine::find(id) {
        Ok(g) => ok(&g),
        Err(e) => err(e),
    }
}

/// Rebuild a problem from its Recipe (JSON).
#[wasm_bindgen]
pub fn replay(recipe: &str) -> String {
    match serde_json::from_str::<Recipe>(recipe) {
        Ok(r) => match engine::replay(&r) {
            Ok(g) => ok(&g),
            Err(e) => err(e),
        },
        Err(e) => err(format!("Recipe を読めません: {e}")),
    }
}
