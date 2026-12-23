//! The choice of problems for a problem bank: `per_level` different problems
//! of every level, balanced by the same rule as the page.
use crate::engine::{self, Generated, HistoryItem};
use rand::{Rng, SeedableRng};
use rand_chacha::ChaCha8Rng;
use std::collections::HashSet;

pub const LEVELS: std::ops::RangeInclusive<u8> = 1..=5;

pub fn select(seed: u64, per_level: usize) -> Result<Vec<Generated>, String> {
    let mut rng = ChaCha8Rng::seed_from_u64(seed);
    let mut history: Vec<HistoryItem> = Vec::new();
    let mut seen: HashSet<String> = HashSet::new();
    let mut out = Vec::new();
    for level in LEVELS {
        for k in 0..per_level {
            let g = engine::generate(level, None, rng.gen(), &history)?;
            // generate() repeats a problem only when no new one is left
            if !seen.insert(g.id.clone()) {
                return Err(format!("Lv{level} の異なる問題は {k} 問までしか作れません"));
            }
            history.push(HistoryItem { id: g.id.clone(), family: g.family.clone(), variant: g.variant.clone(), level });
            out.push(g);
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn two_problems_in_three_are_indefinite() {
        use crate::model::Kind;
        let problems = select(3, 12).expect("select");
        for level in LEVELS {
            let definite = problems.iter().filter(|g| g.level == level && g.kind == Kind::Definite).count();
            assert_eq!(definite, if level == 1 { 0 } else { 4 }, "Lv{level}");
        }
    }

    #[test]
    fn a_seed_always_chooses_the_same_different_problems() {
        let ids = |s| select(s, 6).expect("select").iter().map(|g| g.id.clone()).collect::<Vec<_>>();
        let a = ids(7);
        assert_eq!(a, ids(7));
        assert_ne!(a, ids(8));
        assert_eq!(a.iter().collect::<HashSet<_>>().len(), 30);
    }
}
