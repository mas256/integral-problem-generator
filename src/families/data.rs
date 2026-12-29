//! Kinds written as data in kinds/*.txt: the parameters, the integrand, the
//! answer and the text of the steps. Everything they claim goes through the
//! same checks as the constructions written in Rust.
//!
//! A kind starts with "== family/variant". The lines below it are
//!   grid n=2,3 a=1,-1        parameters (the first values are the example)
//!   table g | h              names of text columns; each "| … | …" line is a case
//!   where @n+@a != 0         keeps the parameters that satisfy it (also < and >)
//!   domain x>0 :: 0, inf     condition of the statement (TeX) and its interval
//!   key …                    the transformation that opens the problem
//!   f …                      integrand; "show …" gives its TeX when it differs
//!   F … (raw …)              answer (and the form before it is simplified)
//!   from a to b = v          for a definite integral
//!   step text :: formula     a step; "alt" starts the next solution
//!   alt where @n = 2         one for these parameters only (conditions joined
//!                            by "and"); a "key" after it is its own
//! Here @n is a parameter or a column, @(n+1) an exact number, and [[…]] an
//! expression set in TeX; [[∫ …]] is its integral in x, [[∫t …]] in t, and
//! [[∫ a, b, …]] a definite one. [[(…)]], in parentheses as a whole, is set in
//! brackets, as is [[@n]] when the column n is; [[+…]] is a term with its
//! sign; [[c · …]] is the coefficient c
//! before the bracketed expression and [[+c · …]] the same with its sign.
use super::Def;
use crate::expr::*;
use crate::model::*;
use crate::parse::{ex, split_args};

const FILES: [(&str, &str); 11] = [
    ("scaling", include_str!("kinds/scaling.txt")),
    ("pairing", include_str!("kinds/pairing.txt")),
    ("hidden", include_str!("kinds/hidden.txt")),
    ("product", include_str!("kinds/product.txt")),
    ("parts", include_str!("kinds/parts.txt")),
    ("trig", include_str!("kinds/trig.txt")),
    ("algebra", include_str!("kinds/algebra.txt")),
    ("definite", include_str!("kinds/definite.txt")),
    ("rework", include_str!("kinds/rework.txt")),
    ("composed", include_str!("kinds/composed.txt")),
    ("deep", include_str!("kinds/deep.txt")),
];

#[derive(Default, Debug)]
struct Spec {
    name: (String, String),
    grid: Vec<(String, Vec<i128>)>,
    columns: Vec<String>,
    rows: Vec<Vec<String>>,
    conditions: Vec<String>,
    domain: Option<(String, String, String)>,
    key: String,
    f: String,
    show: Option<String>,
    raw: Option<String>,
    big: Option<String>,
    bounds: Option<(String, String, String)>,
    /// the main solution, then the alternatives
    routes: Vec<Route>,
}

#[derive(Default, Debug)]
struct Route {
    conditions: Vec<String>,
    key: Option<String>,
    steps: Vec<(String, String)>,
}

fn read(file: &str, text: &str) -> Vec<Spec> {
    let mut out: Vec<Spec> = Vec::new();
    for (n, line) in text.lines().enumerate() {
        let line = line.trim();
        let at = || format!("{file}:{}: {line}", n + 1);
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if let Some(name) = line.strip_prefix("== ") {
            let (family, id) = name.trim().split_once('/').unwrap_or_else(|| panic!("{}", at()));
            out.push(Spec { name: (family.into(), id.into()), routes: vec![Route::default()], ..Default::default() });
            continue;
        }
        let s = out.last_mut().unwrap_or_else(|| panic!("{}", at()));
        let cells = |t: &str| t.split(" | ").map(|c| c.trim().to_string()).collect::<Vec<_>>();
        if let Some(row) = line.strip_prefix("| ") {
            s.rows.push(cells(row));
            assert_eq!(s.rows.last().unwrap().len(), s.columns.len(), "{}", at());
            continue;
        }
        let (word, rest) = line.split_once(' ').unwrap_or((line, ""));
        let rest = rest.trim().to_string();
        match word {
            "grid" => {
                for part in rest.split_whitespace() {
                    let (name, values) = part.split_once('=').unwrap_or_else(|| panic!("{}", at()));
                    s.grid.push((name.into(), values.split(',').map(|v| v.parse().unwrap_or_else(|_| panic!("{}", at()))).collect()));
                }
            }
            "table" => {
                s.columns = cells(&rest);
                // @k is the row, and a parameter would hide a column of the same name
                assert!(s.columns.iter().all(|c| c != "k" && s.grid.iter().all(|(n, _)| n != c)), "{}", at());
            }
            "where" => s.conditions.push(rest),
            "domain" => {
                let (tex, interval) = rest.split_once(" :: ").unwrap_or_else(|| panic!("{}", at()));
                let ends = split_args(interval);
                s.domain = Some((tex.into(), ends[0].into(), ends[1].into()));
            }
            "key" if s.routes.len() > 1 => s.routes.last_mut().unwrap().key = Some(rest),
            "key" => s.key = rest,
            "f" => s.f = rest,
            "show" => s.show = Some(rest),
            "raw" => s.raw = Some(rest),
            "F" => s.big = Some(rest),
            "from" => {
                let (a, b) = rest.split_once(" to ").unwrap_or_else(|| panic!("{}", at()));
                let (b, v) = b.split_once(" = ").unwrap_or_else(|| panic!("{}", at()));
                s.bounds = Some((a.into(), b.into(), v.into()));
            }
            "step" => {
                let (text, math) = rest.split_once(" :: ").unwrap_or((&rest, ""));
                s.routes.last_mut().unwrap().steps.push((text.into(), math.into()));
            }
            "alt" => {
                let conditions = rest.strip_prefix("where ").map(|c| c.split(" and ").map(String::from).collect()).unwrap_or_default();
                s.routes.push(Route { conditions, ..Default::default() });
            }
            _ => panic!("{}", at()),
        }
    }
    out
}

/// The values behind the marks @… of one problem.
struct Marks<'a> {
    params: &'a Params,
    texts: Vec<(&'a str, &'a str)>,
}

impl Marks<'_> {
    /// Replaces the marks. In an expression, values and columns get parentheses.
    fn fill(&self, s: &str, tex_mode: bool) -> Result<String, String> {
        let number = |v: Q| match (tex_mode, v.is_integer() && v >= qi(0)) {
            (true, _) => tex(&nq(v)),
            (false, true) => v.to_string(),
            (false, false) => format!("({v})"),
        };
        let mut out = String::new();
        let mut rest = s;
        while let Some(i) = rest.find('@') {
            out += &rest[..i];
            rest = &rest[i + 1..];
            if rest.starts_with('(') {
                let end = closing(rest).ok_or_else(|| format!("{s}: ) がありません"))?;
                let mut v = ex(&rest[1..end])?;
                for (name, value) in self.params {
                    v = v.subs(name.chars().next().unwrap(), &nq(*value));
                }
                out += &number(v.is_num().ok_or_else(|| format!("{s}: 数になりません"))?);
                rest = &rest[end + 1..];
                continue;
            }
            let n = rest.chars().take_while(|c| c.is_ascii_alphabetic()).count();
            let name = &rest[..n];
            rest = &rest[n..];
            if let Some(v) = self.params.get(name) {
                out += &number(*v);
            } else if let Some((_, t)) = self.texts.iter().find(|(k, _)| *k == name) {
                let t = self.fill(t, tex_mode)?;
                out += &if tex_mode { t } else { format!("({t})") };
            } else {
                return Err(format!("{s}: @{name} がありません"));
            }
        }
        Ok(out + rest)
    }
    fn expr(&self, s: &str) -> Result<Expr, String> {
        ex(&self.fill(s, false)?)
    }
    /// A text or a formula with [[expression]] in it.
    fn text(&self, s: &str) -> Result<String, String> {
        let mut out = String::new();
        let mut rest = s;
        while let Some(i) = rest.find("[[") {
            let end = i + rest[i..].find("]]").ok_or_else(|| format!("{s}: ]] がありません"))?;
            out += &self.fill(&rest[..i], true)?;
            out += &self.set(&rest[i + 2..end])?;
            rest = &rest[end + 2..];
        }
        Ok(out + &self.fill(rest, true)?)
    }
    fn set(&self, s: &str) -> Result<String, String> {
        // a term written with its sign
        let signed = |t: String| match t.strip_prefix('-') {
            Some(rest) => format!("- {rest}"),
            None => format!("+ {t}"),
        };
        if let Some((c, body)) = s.split_once('·') {
            let (plus, c) = match c.trim().strip_prefix('+') {
                Some(c) => (true, c),
                None => (false, c.trim()),
            };
            let c = coef(&self.expr(c)?);
            let body = bracket(&tex(&self.expr(body.trim())?));
            return Ok(match (plus, c.strip_prefix('-')) {
                (false, _) => format!("{c}{body}"),
                (true, Some(rest)) => format!("- {rest}{body}"),
                (true, None) => format!("+ {c}{body}"),
            });
        }
        if let Some(term) = s.strip_prefix('+') {
            return Ok(signed(tex(&self.expr(term)?)));
        }
        let Some(body) = s.strip_prefix('∫') else {
            let t = tex(&self.expr(s)?);
            // a column alone is in brackets as a whole when its text is
            let alone = s.strip_prefix('@').and_then(|n| self.texts.iter().find(|(k, _)| *k == n));
            let s = alone.map_or(s, |(_, t)| *t);
            let whole = s.starts_with('(') && closing(s) == Some(s.len() - 1);
            return Ok(if whole { bracket(&t) } else { t });
        };
        let (v, body) = body.split_once(' ').ok_or_else(|| format!("{s}: ∫ の後に空白がありません"))?;
        let v = match v {
            "" => "x",
            "theta" => "\\theta",
            v => v,
        };
        let parts = split_args(body);
        let f = tex_integrand(&self.expr(parts[parts.len() - 1])?);
        let ends = if parts.len() == 3 { format!("_{{{}}}^{{{}}}", tex(&self.expr(parts[0])?), tex(&self.expr(parts[1])?)) } else { String::new() };
        Ok(format!("\\int{ends} {f} \\, d{v}"))
    }
}

fn closing(s: &str) -> Option<usize> {
    let mut depth = 0;
    for (i, c) in s.char_indices() {
        depth += (c == '(') as i32 - (c == ')') as i32;
        if depth == 0 {
            return Some(i);
        }
    }
    None
}

impl Spec {
    fn marks<'a>(&'a self, p: &'a Params) -> Marks<'a> {
        let mut texts: Vec<(&str, &str)> = Vec::new();
        if let Some(k) = p.get("k").filter(|_| !self.rows.is_empty()) {
            let row = &self.rows[k.to_integer() as usize];
            texts.extend(self.columns.iter().map(String::as_str).zip(row.iter().map(String::as_str)));
        }
        texts.push(("f", &self.f));
        texts.extend(self.big.as_deref().map(|t| ("F", t)));
        texts.extend(self.raw.as_deref().map(|t| ("raw", t)));
        Marks { params: p, texts }
    }
    fn space(&self) -> Vec<Params> {
        let mut axes: Vec<(&str, Vec<i128>)> = Vec::new();
        if !self.rows.is_empty() {
            axes.push(("k", (0..self.rows.len() as i128).collect()));
        }
        axes.extend(self.grid.iter().map(|(n, v)| (n.as_str(), v.clone())));
        grid(&axes).into_iter().filter(|p| self.conditions.iter().all(|c| self.holds(c, p))).collect()
    }
    fn holds(&self, condition: &str, p: &Params) -> bool {
        let m = self.marks(p);
        let value = |s: &str| m.expr(s).ok().and_then(|e| e.is_num()).unwrap_or_else(|| panic!("{:?}: {condition}", self.name));
        for (sign, test) in [("!=", (|a, b| a != b) as fn(Q, Q) -> bool), ("<", |a, b| a < b), (">", |a, b| a > b), ("=", |a, b| a == b)] {
            if let Some((a, b)) = condition.split_once(sign) {
                return test(value(a), value(b));
            }
        }
        panic!("{:?}: {condition}", self.name)
    }
    /// Points of the domain where everything is finite and of moderate size.
    fn points(&self, m: &Marks, parts: &[&Expr]) -> Result<Vec<f64>, String> {
        let all: Vec<f64> = match &self.domain {
            None => super::points(super::ALL),
            Some((_, lo, hi)) => {
                let lo = m.expr(lo)?.eval(&[]);
                // a column may hold the end of the interval, including "inf"
                let hi = m.fill(hi, true)?;
                match hi.as_str() {
                    "inf" => [0.15, 0.35, 0.8, 1.25, 1.9, 2.6, 3.3].iter().map(|v| lo + v).collect(),
                    hi => {
                        let hi = m.expr(hi)?.eval(&[]);
                        [0.07, 0.19, 0.31, 0.43, 0.56, 0.68, 0.81, 0.93].iter().map(|v| lo + (hi - lo) * v).collect()
                    }
                }
            }
        };
        let good: Vec<f64> = all.into_iter().filter(|&v| parts.iter().all(|e| e.at('x', v).abs() < 60.0)).collect();
        if good.len() < 3 {
            return Err(format!("{:?}: 確かめる点が {} 個しかありません", self.name, good.len()));
        }
        Ok(good)
    }
    fn build(&self, p: &Params) -> Result<Built, String> {
        let m = self.marks(p);
        let route = |steps: &Vec<(String, String)>| -> Result<Vec<Step>, String> {
            steps.iter().map(|(t, f)| Ok(if f.is_empty() { say(m.text(t)?) } else { show(m.text(t)?, m.text(f)?) })).collect()
        };
        let f = m.expr(&self.f)?;
        let steps = route(&self.routes[0].steps)?;
        let mut b = match (&self.bounds, &self.big) {
            (Some((lo, hi, v)), _) => definite(f, m.expr(lo)?, m.expr(hi)?, m.expr(v)?, steps),
            (None, Some(big)) => {
                let big = m.expr(big)?;
                let raw = self.raw.as_ref().map(|r| m.expr(r)).transpose()?.unwrap_or_else(|| big.clone());
                let points = self.points(&m, &[&f, &big, &raw])?;
                indefinite(f, steps, raw, big, &points)
            }
            _ => return Err(format!("{:?}: 答えがありません", self.name)),
        };
        if let Some(t) = &self.show {
            b = b.shown(&m.text(t)?);
        }
        if let Some((condition, ..)) = &self.domain {
            let kind = if self.bounds.is_some() { "定" } else { "不定" };
            b = b.statement(format!("次の{kind}積分を求めよ。ただし ${}$ とする。", m.text(condition)?));
        }
        for r in &self.routes[1..] {
            let steps = if r.conditions.iter().all(|c| self.holds(c, p)) { route(&r.steps)? } else { vec![] };
            b = match &r.key {
                Some(k) => b.alt_with_key(m.text(k)?, steps),
                None => b.alt(steps),
            };
        }
        b.key = Some(m.text(&self.key)?).filter(|k| !k.is_empty());
        Ok(b)
    }
}

pub fn defs() -> Vec<Def> {
    let specs = FILES.iter().flat_map(|(file, text)| read(file, text));
    specs
        .map(|s| {
            let s: &'static Spec = Box::leak(Box::new(s));
            Def {
                family: &s.name.0,
                id: &s.name.1,
                space: Box::new(|| s.space()),
                example: Box::new(|| s.space().into_iter().next().unwrap_or_else(|| panic!("{:?}: 係数がありません", s.name))),
                build: Box::new(|p| s.build(p)),
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_kind_written_as_data() {
        let text = "== a/b\ngrid n=3,2 a=1,-1\ntable g | w\n| x^@n+@a | $t$\n| x | y\nwhere @n*@a != 2\ndomain x>1 :: 1, inf\nkey @(n-1) と [[@a*x]]\nf 1/(x*@g)\nF @a/@n*log(abs(x^@n/@g))\nstep 置くと @w :: [[@f]] = [[∫t 1/t]]";
        let s = &read("test", text)[0];
        let space = s.space();
        assert_eq!(space.len(), 6); // 2 cases, and n·a ≠ 2 leaves 3 of 4
        let b = s.build(&space[0]).unwrap();
        assert_eq!(b.display.unwrap(), "\\int \\frac{1}{x (x^{3} + 1)} \\, dx");
        assert_eq!(b.answer, "\\frac{1}{3} \\log\\left|\\frac{x^{3}}{x^{3} + 1}\\right| + C");
        assert_eq!(b.key.unwrap(), "2 と x");
        assert_eq!((b.steps[0].text.as_str(), b.steps[0].math.as_deref()), ("置くと $t$", Some("\\frac{1}{x (x^{3} + 1)} = \\int \\frac{1}{t} \\, dt")));
        assert!(b.statement.contains("$x>1$"));
    }

    #[test]
    fn every_problem_written_as_data_passes_the_finite_check() {
        let mut failures = Vec::new();
        for d in defs() {
            let space = (d.space)();
            assert!(!space.is_empty(), "{}/{}: 係数がありません", d.family, d.id);
            for p in space {
                let values: Vec<String> = p.iter().map(|(k, v)| format!("{k}={v}")).collect();
                let name = format!("{}/{} {}", d.family, d.id, values.join(" "));
                match (d.build)(&p) {
                    Err(e) => failures.push(format!("{name}: {e}")),
                    Ok(b) => {
                        let bad = crate::check::check_all(&b.claims).into_iter().filter(|r| !r.passed);
                        failures.extend(bad.map(|r| format!("{name}: {}", r.detail)));
                    }
                }
            }
        }
        assert!(failures.is_empty(), "{} 件\n{}", failures.len(), failures.join("\n"));
    }
}
