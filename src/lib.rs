//! 積分の問題生成エンジン。
//!
//! 登録表 `taxonomy/taxonomy.json` の全細分類について、係数の範囲から問題を
//! 構成し、表示した問題文から解法を検出して難易度を決め、有限の検査を行う。
pub mod bank;
pub mod check;
pub mod codes;
pub mod engine;
pub mod expr;
pub mod families;
pub mod latex;
pub mod model;
pub mod parse;
pub mod quad;
pub mod taxonomy;
#[cfg(feature = "browser")]
pub mod wasm;
