//! The ids of the problems: "12-03-005" is the 5th problem of the 3rd kind of
//! the 12th family. The numbers are kept in taxonomy/ids.txt, which
//! scripts/ids.py only appends to, so an id always means the same problem even
//! when families, kinds or parameters are added or no longer offered.
use crate::engine::q_text;
use crate::model::Params;
use std::collections::HashMap;
use std::sync::OnceLock;

struct Kind {
    family: &'static str,
    variant: &'static str,
    code: &'static str,
    params: Vec<&'static str>,
}

fn kinds() -> &'static Vec<Kind> {
    static CELL: OnceLock<Vec<Kind>> = OnceLock::new();
    CELL.get_or_init(|| {
        include_str!("../taxonomy/ids.txt")
            .lines()
            .filter(|l| !l.is_empty() && !l.starts_with('#'))
            .map(|l| {
                let (head, params) = l.split_once(": ").unwrap_or_else(|| panic!("ids.txt: {l}"));
                let (code, name) = head.split_once(' ').unwrap_or_else(|| panic!("ids.txt: {l}"));
                let (family, variant) = name.split_once('/').unwrap_or_else(|| panic!("ids.txt: {l}"));
                Kind { family, variant, code, params: params.split("; ").collect() }
            })
            .collect()
    })
}

/// The parameters as they are written in ids.txt ("-" when there are none).
pub fn params_text(p: &Params) -> String {
    if p.is_empty() {
        return "-".into();
    }
    p.iter().map(|(k, v)| format!("{k}={}", q_text(v))).collect::<Vec<_>>().join(",")
}

/// The id of the problem that a kind builds from these parameters.
pub fn id(family: &str, variant: &str, p: &Params) -> Option<String> {
    static CELL: OnceLock<HashMap<(&'static str, &'static str), HashMap<&'static str, String>>> = OnceLock::new();
    let ids = CELL.get_or_init(|| kinds().iter().map(|k| ((k.family, k.variant), k.params.iter().enumerate().map(|(i, p)| (*p, format!("{}-{:03}", k.code, i + 1))).collect())).collect());
    ids.get(&(family, variant))?.get(params_text(p).as_str()).cloned()
}

/// The family, the variant and the parameters (as text) of an id.
pub fn lookup(id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    let (code, n) = id.rsplit_once('-')?;
    let n: usize = n.parse().ok()?;
    let k = kinds().iter().find(|k| k.code == code)?;
    Some((k.family, k.variant, k.params.get(n.checked_sub(1)?)?))
}
