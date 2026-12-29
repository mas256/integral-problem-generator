//! Shared types: parameters, the built problem, steps of a solution and the
//! claims that the finite check verifies.
use crate::expr::*;
use num_traits::{Signed, ToPrimitive};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub type Params = BTreeMap<String, Q>;

pub trait ParamsExt {
    fn q(&self, k: &str) -> Q;
    fn i(&self, k: &str) -> i128;
    fn e(&self, k: &str) -> Expr;
}
impl ParamsExt for Params {
    fn q(&self, k: &str) -> Q {
        *self.get(k).unwrap_or_else(|| panic!("missing parameter {k}"))
    }
    fn i(&self, k: &str) -> i128 {
        self.q(k).to_integer()
    }
    fn e(&self, k: &str) -> Expr {
        nq(self.q(k))
    }
}

/// All combinations of the given integer values.
pub fn grid(axes: &[(&str, Vec<i128>)]) -> Vec<Params> {
    let mut out = vec![Params::new()];
    for (name, values) in axes {
        let mut next = Vec::new();
        for p in &out {
            for v in values {
                let mut p = p.clone();
                p.insert(name.to_string(), qi(*v));
                next.push(p);
            }
        }
        out = next;
    }
    out
}
pub fn params(items: &[(&str, i128)]) -> Params {
    items.iter().map(|(k, v)| (k.to_string(), qi(*v))).collect()
}
pub fn range(a: i128, b: i128) -> Vec<i128> {
    (a..=b).collect()
}
pub fn nonzero(a: i128, b: i128) -> Vec<i128> {
    (a..=b).filter(|v| *v != 0).collect()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    Indefinite,
    Definite,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Step {
    pub text: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub math: Option<String>,
}
/// Tidy hand-written step text: drop a written coefficient or exponent 1
/// ("x=1\\sin" → "x=\\sin", "t^{1}" → "t", "\\frac{1}{1}" → "") and "+ -".
pub fn unit(s: String) -> String {
    let mut out = s;
    for lead in ["=", "(", " ", "{", "$", "+", "-"] {
        for f in ["\\sin", "\\cos", "\\tan", "\\int", "\\log", "\\pi", "\\left[", "\\left(", "(", "\\{", "t^", "t)", "u", "v"] {
            out = out.replace(&format!("{lead}1{f}"), &format!("{lead}{f}"));
        }
    }
    for lead in ["=", "(", " ", "{", "$"] {
        out = out.replace(&format!("{lead}1e^"), &format!("{lead}e^"));
        out = out.replace(&format!("{lead}1\\cdot\\frac"), &format!("{lead}\\frac"));
    }
    for (a, b) in [
        ("\\frac{1}{1}", ""),
        ("e^{1x}", "e^{x}"),
        ("{-1x}", "{-x}"),
        ("-1x+", "-x+"),
        ("= -1e^", "= -e^"),
        ("\\sin 1x", "\\sin x"),
        ("\\cos 1x", "\\cos x"),
        ("e^{1}", "e"),
        ("+ -", "- "),
        ("+-", "-"),
        ("- -", "+ "),
    ] {
        out = out.replace(a, b);
    }
    // "t^{1}", "x)^{1}": an exponent 1 after a letter or a parenthesis
    for c in ['t', 'x', 'u', 'y', ')'] {
        out = out.replace(&format!("{c}^{{1}}"), &c.to_string());
    }
    plain_brackets(&minus_before_integral(&out))
}
/// \int -f dx is written -\int f dx where the integral follows "=" or starts
/// the formula and f is one term.
fn minus_before_integral(s: &str) -> String {
    let (mut out, mut rest) = (String::new(), s);
    while let Some(at) = rest.find("\\int -") {
        let before = &rest[..at];
        let body = &rest[at + "\\int -".len()..];
        let after = format!("{out}{before}");
        let first = matches!(after.trim_end().chars().last(), None | Some('='));
        let mut depth = 0;
        let one_term = body.split("\\, d").next().unwrap_or(body).chars().all(|c| {
            match c {
                '(' | '{' | '[' => depth += 1,
                ')' | '}' | ']' => depth -= 1,
                _ => {}
            }
            depth > 0 || !matches!(c, '+' | '-' | '=')
        });
        out = after + if first && one_term { "-\\int " } else { "\\int -" };
        rest = body;
    }
    out + rest
}
/// A coefficient written before a bracket: nothing for 1, "-" for -1.
pub fn coef(e: &Expr) -> String {
    match tex(e).as_str() {
        "1" => String::new(),
        "-1" => "-".into(),
        other => other.to_string(),
    }
}
/// The steps for ∫_0^b √(v²+a²) dv: integrate by parts, solve for I, and
/// substitute t = v + √(v²+a²) in ∫dv/√(v²+a²). Returns the steps and the
/// claim ∫_0^b dv/√(v²+a²) = log((b+√(b²+a²))/a).
pub fn root_square_steps(a: &Expr, b: &Expr, v: char) -> (Vec<Step>, Claim) {
    let simp = |e: Expr| tidy(&expand(&e));
    let a2 = simp(a.clone() * a.clone());
    let s = simp(sqrt(add(vec![b.clone() * b.clone(), a2.clone()])));
    let bs = simp(b.clone() * s.clone());
    let top = simp(b.clone() + s.clone());
    let j = simp(ln(simp(top.clone() / a.clone())));
    let value = simp(rat(1, 2) * add(vec![bs.clone(), a2.clone() * j.clone()]));
    let (at, bt, a2t) = (tex(a), tex(b), tex(&a2));
    let root = format!("\\sqrt{{{v}^2+{a2t}}}");
    let int = |body: &str| format!("\\int_0^{{{bt}}} {body}\\,d{v}");
    let ca2 = coef(&a2);
    let steps = vec![
        show(
            format!("求める積分を $I={}$ とおき、$1=({v})'$ とみて部分積分する", int(&root)),
            format!("I = \\left[{v}{root}\\right]_0^{{{bt}}} - {} = {} - {}", int(&format!("\\frac{{{v}^2}}{{{root}}}")), tex(&bs), int(&format!("\\frac{{{v}^2}}{{{root}}}"))),
        ),
        show(
            format!("$\\frac{{{v}^2}}{{{root}}}={root}-\\frac{{{a2t}}}{{{root}}}$ を使うと、右辺に $I$ が現れる"),
            format!("I = {} - I + {ca2}{} \\quad\\text{{より}}\\quad 2I = {} + {ca2}{}", tex(&bs), int(&format!("\\frac{{1}}{{{root}}}")), tex(&bs), int(&format!("\\frac{{1}}{{{root}}}"))),
        ),
        show(
            format!("$t={v}+{root}$ とおくと $\\frac{{dt}}{{d{v}}}=1+\\frac{{{v}}}{{{root}}}=\\frac{{t}}{{{root}}}$ なので $\\frac{{d{v}}}{{{root}}}=\\frac{{dt}}{{t}}$。$t$ は ${at}$ から ${}$ まで", tex(&top)),
            format!("{} = \\int_{{{at}}}^{{{}}} \\frac{{dt}}{{t}} = {}", int(&format!("\\frac{{1}}{{{root}}}")), tex(&top), tex(&j)),
        ),
        show("よって", format!("I = \\frac{{1}}{{2}}\\left({} + {ca2}{}\\right) = {}", tex(&bs), tex(&j), tex(&value))),
    ];
    let claim = Claim::Def { f: one() / sqrt(add(vec![powi(x(), 2), a2])), v: 'x', a: zero(), b: b.clone(), value: j };
    (steps, claim)
}
pub fn say(text: impl Into<String>) -> Step {
    Step { text: unit(text.into()), math: None }
}
pub fn show(text: impl Into<String>, math: impl Into<String>) -> Step {
    Step { text: unit(text.into()), math: Some(unit(math.into())) }
}

#[derive(Clone, Debug)]
pub enum Claim {
    /// big_f'(v) = f(v) at the points.
    Anti { f: Expr, big_f: Expr, v: char, points: Vec<f64> },
    /// ∫_a^b f dv = value; the integrand must be finite on [a, b].
    Def { f: Expr, v: char, a: Expr, b: Expr, value: Expr },
    /// expr = value for a constant expression with definite integrals in it.
    Val { expr: Expr, value: Expr },
}

#[derive(Clone, Debug, Default)]
pub struct Built {
    pub kind: Option<Kind>,
    pub statement: String,
    pub display: Option<String>,
    pub answer: String,
    pub steps: Vec<Step>,
    /// Steps of the registered alternatives, in the order of taxonomy.json;
    /// no steps where an alternative does not apply to this problem.
    pub alternatives: Vec<Vec<Step>>,
    /// `key` of each alternative.
    pub alternative_keys: Vec<Option<String>>,
    pub claims: Vec<Claim>,
    /// Rationals in the displayed problem and the final answer (numeric cost).
    pub numbers: Vec<Q>,
    /// The transformation that opens the problem, with its own numbers.
    pub key: Option<String>,
    /// Bounds of a definite integral as displayed.
    pub bounds: Option<(String, String)>,
}

impl Built {
    pub fn key(&self) -> String {
        format!("{}\n{}", self.statement, self.display.clone().unwrap_or_default())
    }
    pub fn alt(mut self, steps: Vec<Step>) -> Self {
        self.alternatives.push(steps);
        self.alternative_keys.push(None);
        self
    }
    /// An alternative with the transformation that opens it.
    pub fn alt_with_key(mut self, key: impl Into<String>, steps: Vec<Step>) -> Self {
        self = self.alt(steps);
        *self.alternative_keys.last_mut().unwrap() = Some(key.into());
        self
    }
    /// Whether the i-th alternative applies to this problem.
    pub fn has_alternative(&self, i: usize) -> bool {
        self.alternatives.get(i).is_some_and(|steps| !steps.is_empty())
    }
    pub fn claim(mut self, c: Claim) -> Self {
        self.claims.push(c);
        self
    }
    pub fn statement(mut self, s: impl Into<String>) -> Self {
        self.statement = s.into();
        self
    }
    pub fn count(mut self, e: &Expr) -> Self {
        self.numbers.extend(e.rationals());
        self
    }
}

pub fn dm(latex: impl AsRef<str>) -> String {
    format!("${}$", latex.as_ref())
}

/// The numeric cost of one rational, by the rule of the recurrence engine.
pub fn numeric_cost(value: &Q) -> u32 {
    fn component(n: u128, preferred: &[u128]) -> u32 {
        if preferred.contains(&n) {
            return 0;
        }
        let mut cost = if n <= 10 {
            1
        } else if n <= 30 {
            2
        } else if n <= 100 {
            3
        } else if n <= 1000 {
            4
        } else {
            (5 + n.to_string().len().saturating_sub(4)).min(8) as u32
        };
        let square = (0..=10u128).any(|k| k * k == n);
        let power = [2u128, 3, 5].iter().any(|&b| (1..8).any(|e| b.pow(e) == n && n <= 125));
        if (n <= 100 && square) || power {
            cost = cost.saturating_sub(1);
        }
        cost
    }
    let numer = value.numer().abs().to_u128().unwrap_or(u128::MAX);
    let denom = value.denom().to_u128().unwrap_or(u128::MAX);
    component(numer, &[0, 1, 2, 3, 4, 5, 6, 8, 9, 16, 25]) + component(denom, &[1, 2, 3, 5, 8, 9])
}

pub fn measure(numbers: &[Q]) -> u32 {
    numbers.iter().map(numeric_cost).max().unwrap_or(0)
}

/// The size of a displayed answer and its number of top-level terms.
///
/// Size: `+ C`, `\left`, `\right`, `\,`, `\frac`, `\sqrt` (its index stays),
/// braces, `^`, `_` and spaces are not counted; every other command (`\sin`,
/// `\log`, `\pi`, …) counts 1 and so does every other character.
/// Terms: split at `+` and `-` outside every group; a sign that starts the
/// answer or follows another sign adds none.
pub fn answer_size(tex: &str) -> (usize, usize) {
    let body = tex.trim();
    let body = body.strip_suffix('C').and_then(|s| s.trim_end().strip_suffix('+')).unwrap_or(body);
    let (mut size, mut terms, mut depth, mut bar) = (0usize, 1usize, 0i32, false);
    // whether something stands before, so that a sign here separates two terms
    let mut operand = false;
    // set by \left (+1) and \right (-1) for the delimiter that follows
    let mut side = 0i32;
    let mut index = false;
    let mut chars = body.chars().peekable();
    let mut after_sqrt = false;
    while let Some(c) = chars.next() {
        let root = std::mem::take(&mut after_sqrt);
        let mut counted = true;
        if c == '\\' {
            let mut name = String::new();
            while let Some(&n) = chars.peek().filter(|n| n.is_ascii_alphabetic()) {
                name.push(n);
                chars.next();
            }
            if name.is_empty() {
                // \, is a space; \{ and \} are braces
                side = 0;
                match chars.next() {
                    Some('{') => depth += 1,
                    Some('}') => depth -= 1,
                    _ => {}
                }
                continue;
            }
            match name.as_str() {
                "left" => side = 1,
                "right" => side = -1,
                "sqrt" => after_sqrt = true,
                "frac" => {}
                _ => {
                    size += 1;
                    // \cdot and \times stand between two factors
                    operand = !matches!(name.as_str(), "cdot" | "times");
                }
            }
            continue;
        }
        let delimiter = std::mem::take(&mut side);
        match c {
            ' ' | '^' | '_' | '{' | '}' => {
                // braces group without being written
                if c == '{' {
                    depth += 1;
                    operand = false;
                } else if c == '}' {
                    depth -= 1;
                    operand = true;
                }
                side = delimiter;
                after_sqrt = root;
                continue;
            }
            '[' if root => {
                index = true;
                counted = false;
                depth += 1;
            }
            ']' if index => {
                index = false;
                counted = false;
                depth -= 1;
            }
            '(' | '[' => depth += 1,
            ')' | ']' => depth -= 1,
            '|' => {
                let open = if delimiter == 0 { !bar } else { delimiter > 0 };
                bar = open;
                depth += if open { 1 } else { -1 };
            }
            '+' | '-' if depth == 0 && operand => terms += 1,
            _ => {}
        }
        operand = !matches!(c, '+' | '-' | '=' | '(' | '[');
        size += counted as usize;
    }
    (size, terms)
}

// ---------- common problem shapes ----------

pub const INDEFINITE: &str = "次の不定積分を求めよ。";
pub const DEFINITE: &str = "次の定積分を求めよ。";

/// An indefinite integral. `raw` is the result of applying the patterns,
/// `fin` the simplest form; both are checked by differentiation.
pub fn indefinite(f: Expr, steps: Vec<Step>, raw: Expr, fin: Expr, points: &[f64]) -> Built {
    let mut steps = steps;
    if !raw.same(&fin) {
        steps.push(show("最後に整理すると", format!("{} + C", tex(&fin))));
    }
    let mut b = Built {
        kind: Some(Kind::Indefinite),
        statement: INDEFINITE.into(),
        display: Some(format!("\\int {} \\, dx", tex_integrand(&f))),
        answer: format!("{} + C", tex(&fin)),
        steps,
        ..Default::default()
    };
    b.claims.push(Claim::Anti { f: f.clone(), big_f: raw, v: 'x', points: points.to_vec() });
    b.claims.push(Claim::Anti { f: f.clone(), big_f: fin.clone(), v: 'x', points: points.to_vec() });
    b.count(&f).count(&fin)
}

/// A definite integral ∫_a^b f dx = value.
pub fn definite(f: Expr, a: Expr, b: Expr, value: Expr, steps: Vec<Step>) -> Built {
    let mut out = Built {
        kind: Some(Kind::Definite),
        statement: DEFINITE.into(),
        display: Some(format!("\\int_{{{}}}^{{{}}} {} \\, dx", tex(&a), tex(&b), tex_integrand(&f))),
        answer: tex(&value),
        steps,
        ..Default::default()
    };
    out.answer = tex(&tidy(&value));
    out.bounds = Some((tex(&a), tex(&b)));
    out.claims.push(Claim::Def { f: f.clone(), v: 'x', a: a.clone(), b: b.clone(), value: value.clone() });
    out.count(&f).count(&a).count(&b).count(&value)
}

/// F(b) - F(a) written out, and its value.
pub fn eval_bracket(big_f: &Expr, v: char, a: &Expr, b: &Expr) -> (String, Expr) {
    let value = tidy(&expand(&(big_f.subs(v, b) - big_f.subs(v, a))));
    (format!("\\left[{}\\right]_{{{}}}^{{{}}}", tex(big_f), tex(a), tex(b)), value)
}

pub fn sign_str(v: &Q) -> &'static str {
    if v.is_negative() {
        "-"
    } else {
        "+"
    }
}

/// Σ c·v^k in the given order (zero coefficients dropped).
pub fn poly_in(v: Expr, terms: &[(Q, i128)]) -> Expr {
    add(terms.iter().map(|(c, k)| mul(vec![nq(*c), powi(v.clone(), *k)])).collect())
}
pub fn poly(terms: &[(Q, i128)]) -> Expr {
    poly_in(x(), terms)
}
/// x + a
pub fn lin(a: i128, b: i128) -> Expr {
    add(vec![mul(vec![num(a), x()]), num(b)])
}
/// k·π/12 as an expression.
pub fn pik(k: i128) -> Expr {
    mul(vec![nq(q(k, 12)), pi()])
}
pub fn integral_tex(f: &Expr, a: &Expr, b: &Expr, v: &str) -> String {
    format!("\\int_{{{}}}^{{{}}} {} \\, d{}", tex(a), tex(b), tex_integrand(f), v)
}
pub fn indef_tex(f: &Expr, v: &str) -> String {
    format!("\\int {} \\, d{}", tex_integrand(f), v)
}

impl Built {
    /// Show the integrand in a form other than the normalized expression.
    pub fn shown(mut self, integrand_tex: &str) -> Self {
        let integrand_tex = &plain_brackets(integrand_tex);
        self.display = Some(match &self.bounds {
            Some((a, b)) => format!("\\int_{{{a}}}^{{{b}}} {integrand_tex} \\, dx"),
            None => format!("\\int {integrand_tex} \\, dx"),
        });
        self
    }
}

/// Term-by-term antiderivative of a polynomial in v (after `expand`).
pub fn integrate_poly(e: &Expr, v: char) -> Expr {
    let terms = match expand(e) {
        Expr::Add(xs) => xs,
        other => vec![other],
    };
    add(terms
        .into_iter()
        .map(|t| {
            let (c, rest) = split_coeff(&t);
            let k = match &rest {
                Expr::Var(w) if *w == v => qi(1),
                Expr::Pow(b, p) if **b == Expr::Var(v) => *p,
                r if *r == one() => qi(0),
                other => panic!("integrate_poly: not a monomial {}", tex(other)),
            };
            nq(c / (k + qi(1))) * pow(Expr::Var(v), k + qi(1))
        })
        .collect())
}

#[cfg(test)]
mod tests {
    use super::answer_size;

    #[test]
    fn counts_what_is_written() {
        assert_eq!(answer_size("x + C"), (1, 1));
        assert_eq!(answer_size("- \\frac{1}{x} + C"), (3, 1));
        assert_eq!(answer_size("\\frac{1}{2} \\log \\left|x - 1\\right| - x + C"), (10, 2));
        assert_eq!(answer_size("\\sqrt[3]{x^{2} + 1}"), (5, 1));
        assert_eq!(answer_size("e^{-x} \\{x - 1\\} + \\frac{\\pi}{4} - \\log 2"), (12, 3));
    }
}
