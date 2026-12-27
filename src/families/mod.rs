//! The registered constructions, one per variant of taxonomy.json.
//!
//! Each construction lists its parameter range (`space`), the parameters of
//! the registry's example (`example`) and builds the problem, the main route's
//! steps, the registered alternatives' steps and the claims to check.
use crate::model::{Built, Params};

pub mod antiderivative;
pub mod basic;
pub mod combined;
pub mod data;
pub mod insight;
pub mod inverse;
pub mod layered;
pub mod parts;
pub mod radical;
pub mod rational;
pub mod reverse;
pub mod sequence;
pub mod substitution;
pub mod symmetry;
pub mod trig;

pub struct Def {
    pub family: &'static str,
    pub id: &'static str,
    pub space: Box<dyn Fn() -> Vec<Params> + Send + Sync>,
    pub example: Box<dyn Fn() -> Params + Send + Sync>,
    pub build: Box<dyn Fn(&Params) -> Result<Built, String> + Send + Sync>,
}

pub fn def(
    family: &'static str,
    id: &'static str,
    space: fn() -> Vec<Params>,
    example: fn() -> Params,
    build: fn(&Params) -> Result<Built, String>,
) -> Def {
    Def { family, id, space: Box::new(space), example: Box::new(example), build: Box::new(build) }
}

pub fn all() -> Vec<Def> {
    [
        basic::defs(),
        reverse::defs(),
        trig::defs(),
        substitution::defs(),
        parts::defs(),
        rational::defs(),
        radical::defs(),
        symmetry::defs(),
        sequence::defs(),
        antiderivative::defs(),
        combined::defs(),
        layered::defs(),
        insight::defs(),
        inverse::defs(),
        data::defs(),
    ]
    .into_iter()
    .flatten()
    .collect()
}

/// Sample points for an indefinite integral, keeping those where `ok` holds.
pub fn points(ok: impl Fn(f64) -> bool) -> Vec<f64> {
    [-2.7, -1.6, -0.55, -0.2, 0.15, 0.35, 0.8, 1.25, 1.9, 2.6, 3.3]
        .into_iter()
        .filter(|v| ok(*v))
        .collect()
}
pub const ALL: fn(f64) -> bool = |_| true;
pub const POSITIVE: fn(f64) -> bool = |v| v > 0.0;
