//! 有理関数：partial_fraction_linear, partial_fraction_repeated,
//! rational_quadratic_factor, complete_square_tangent.
use super::{def, points, Def};
use crate::expr::*;
use crate::model::*;

pub fn defs() -> Vec<Def> {
    let pairs = || grid(&[("r", range(-3, 3)), ("s", range(-3, 3))]).into_iter().filter(|p| p.i("r") > p.i("s")).collect::<Vec<_>>();
    let _ = pairs;
    vec![
        def("partial_fraction_linear", "cancel_exception", || grid(&[("r", range(-3, 3)), ("s", range(-3, 3)), ("k", vec![1, 2])]).into_iter().filter(|p| p.i("r") != p.i("s")).collect(), || params(&[("r", 1), ("s", -1), ("k", 1)]), cancel_exception),
        def("partial_fraction_linear", "two_factors", || grid(&[("r", range(-3, 3)), ("s", range(-3, 3)), ("c", vec![1, 2, 3])]).into_iter().filter(|p| p.i("r") > p.i("s")).collect(), || params(&[("r", 1), ("s", -2), ("c", 1)]), two_factors),
        def("partial_fraction_linear", "linear_numerator", || grid(&[("r", range(-2, 3)), ("s", range(-3, 2)), ("a", vec![1, 2]), ("b", range(-5, 5))]).into_iter().filter(|p| p.i("r") > p.i("s") && p.i("a") * p.i("r") + p.i("b") != 0 && p.i("a") * p.i("s") + p.i("b") != 0 && log_power(p) <= 3).collect(), || params(&[("r", 1), ("s", -2), ("a", 1), ("b", 5)]), linear_numerator),
        def("complete_square_tangent", "monic_definite", || grid(&[("p", range(-2, 2)), ("q", vec![1, 2, 3]), ("span", vec![0, 1, 2]), ("c", vec![1, 2])]), || params(&[("p", 1), ("q", 1), ("span", 2), ("c", 1)]), monic_definite),
        def("complete_square_tangent", "numerator_split", || grid(&[("p", vec![1, -1, 2]), ("d", vec![1, 2, -1]), ("span", vec![0, 1, 2])]), || params(&[("p", 1), ("d", 1), ("span", 2)]), numerator_split),
    ]
}

/// Ascending coefficients of Π (x - rᵢ).
fn from_roots(roots: &[i128]) -> Vec<Q> {
    let mut c = vec![qi(1)];
    for r in roots {
        let mut next = vec![qi(0); c.len() + 1];
        for (i, v) in c.iter().enumerate() {
            next[i + 1] += *v;
            next[i] -= *v * qi(*r);
        }
        c = next;
    }
    c
}
fn poly_expr(c: &[Q]) -> Expr {
    let terms: Vec<(Q, i128)> = c.iter().enumerate().rev().map(|(i, v)| (*v, i as i128)).collect();
    poly(&terms)
}
fn eval_poly(c: &[Q], v: Q) -> Q {
    c.iter().rev().fold(qi(0), |acc, k| acc * v + *k)
}
fn factors_tex(roots: &[i128]) -> Expr {
    mul(roots.iter().map(|r| lin(1, -r)).collect())
}
fn away(roots: &[i128]) -> impl Fn(f64) -> bool + '_ {
    move |v| roots.iter().all(|r| (v - *r as f64).abs() > 0.1)
}

/// Σ Aᵢ/(x - rᵢ) for numerator N over distinct roots (cover-up).
fn coverup(numer: &[Q], roots: &[i128]) -> Vec<Q> {
    roots
        .iter()
        .map(|r| {
            let others: Q = roots.iter().filter(|s| *s != r).map(|s| qi(r - s)).product();
            eval_poly(numer, qi(*r)) / others
        })
        .collect()
}

fn pf_built(f: Expr, roots: &[i128], coefs: &[Q], extra_poly: Option<Expr>, lead: Vec<Step>) -> Built {
    let decomposition = add(coefs.iter().zip(roots).map(|(a, r)| nq(*a) / lin(1, -r)).collect());
    let mut raw_terms: Vec<Expr> = Vec::new();
    let mut fin_terms: Vec<Expr> = Vec::new();
    if let Some(p) = &extra_poly {
        let big_p = integrate_poly(p, 'x');
        raw_terms.push(big_p.clone());
        fin_terms.push(big_p);
    }
    raw_terms.extend(coefs.iter().zip(roots).map(|(a, r)| nq(*a) * ln_abs(lin(1, -r))));
    let logs: Vec<(Q, Expr)> = coefs.iter().zip(roots).map(|(a, r)| (*a, lin(1, -r))).collect();
    fin_terms.push(merge_logs(&logs));
    let raw = add(raw_terms);
    let fin = Expr::Add(fin_terms.clone());
    let fin = if fin_terms.len() == 1 { fin_terms[0].clone() } else { fin };
    let mut steps = lead;
    let shown = match &extra_poly {
        Some(p) => format!("{} + {}", tex(p), tex(&decomposition)),
        None => tex(&decomposition),
    };
    steps.push(show("部分分数に分ける", format!("{} = {}", tex(&f), shown)));
    steps.push(show("項ごとに積分すると", format!("{} + C", tex(&raw))));
    steps.push(say("log をまとめる。"));
    indefinite(f, steps, raw, fin, &points(away(roots)))
}

fn cancel_exception(p: &Params) -> Result<Built, String> {
    let (r, s, k) = (p.i("r"), p.i("s"), p.i("k"));
    let den = poly_expr(&from_roots(&[r, s]));
    let f = num(k) * lin(1, -r) / den.clone();
    let big = num(k) * ln_abs(lin(1, -s));
    let steps = vec![
        show("分母を因数分解すると、分子と共通の因数があるので約分できる", format!("{} = {}", tex(&f), tex(&(num(k) / lin(1, -s))))),
        show("よって", format!("{} + C", tex(&big))),
    ];
    Ok(indefinite(f, steps, big.clone(), big, &points(away(&[r, s]))))
}

fn two_factors(p: &Params) -> Result<Built, String> {
    let (r, s, c) = (p.i("r"), p.i("s"), p.i("c"));
    let f = num(c) / factors_tex(&[r, s]);
    let coefs = coverup(&[qi(c)], &[r, s]);
    Ok(pf_built(f, &[r, s], &coefs, None, vec![]))
}

/// The highest power inside the merged logarithm of (ax + b)/((x - r)(x - s)).
fn log_power(p: &Params) -> i128 {
    let (r, s, a, b) = (p.i("r"), p.i("s"), p.i("a"), p.i("b"));
    let coefs = coverup(&[qi(b), qi(a)], &[r, s]);
    let gcd = |mut a: i128, mut b: i128| {
        while b != 0 {
            (a, b) = (b, a % b);
        }
        a.abs()
    };
    let top = coefs.iter().fold(0, |g, c| gcd(g, *c.numer()));
    let bottom = coefs.iter().fold(1, |l, c| l / gcd(l, *c.denom()) * c.denom());
    coefs.iter().map(|c| (c / q(top, bottom)).to_integer().abs()).max().unwrap_or(0)
}

fn linear_numerator(p: &Params) -> Result<Built, String> {
    let (r, s, a, b) = (p.i("r"), p.i("s"), p.i("a"), p.i("b"));
    let den = poly_expr(&from_roots(&[r, s]));
    let f = lin(a, b) / den;
    let coefs = coverup(&[qi(b), qi(a)], &[r, s]);
    let lead = vec![show("分母を因数分解する", format!("{} = {}", tex(&f), tex(&(lin(a, b) / factors_tex(&[r, s])))))];
    Ok(pf_built(f, &[r, s], &coefs, None, lead))
}

/// (L, U) for the tan substitution: θ from atan L to atan U
fn span(code: i128) -> (i128, i128, i128, i128) {
    // (L, U, θ_L in twelfths, θ_U in twelfths)
    match code {
        0 => (-1, 0, -3, 0),
        1 => (-1, 1, -3, 3),
        _ => (0, 1, 0, 3),
    }
}

fn monic_definite(p: &Params) -> Result<Built, String> {
    let (pp, qq, sp, c) = (p.i("p"), p.i("q"), p.i("span"), p.i("c"));
    let (l, u, tl, tu) = span(sp);
    let (lo, hi) = (num(-pp + qq * l), num(-pp + qq * u));
    let (lo, hi) = if sp == 0 { (num(-pp - qq), num(-pp)) } else { (lo, hi) };
    let f = num(c) / poly(&[(qi(1), 2), (qi(2 * pp), 1), (qi(pp * pp + qq * qq), 0)]);
    let value = nq(q(c, qq)) * pik(tu - tl);
    let mut steps = Vec::new();
    if pp != 0 {
        steps.push(show("分母を平方完成する", format!("{} = {}", tex(&f), tex(&(num(c) / add(vec![powi(lin(1, pp), 2), num(qq * qq)]))))));
    }
    steps.push(show(
        format!("${}={}\\tan\\theta$ とおくと $\\theta$ は ${}$ から ${}$ まで", tex(&lin(1, pp)), coef(&num(qq)), tex(&pik(tl)), tex(&pik(tu))),
        format!("{} = {}\\int_{{{}}}^{{{}}} d\\theta = {}", integral_tex(&f, &lo, &hi, "x"), coef(&nq(q(c, qq))), tex(&pik(tl)), tex(&pik(tu)), tex(&value)),
    ));
    Ok(definite(f, lo, hi, value, steps))
}

fn numerator_split(p: &Params) -> Result<Built, String> {
    let (pp, d, sp) = (p.i("p"), p.i("d"), p.i("span"));
    let s = pp + d;
    let (_, _, tl, tu) = span(sp);
    let (lo, hi) = match sp {
        0 => (-pp - 1, -pp),
        1 => (-pp - 1, -pp + 1),
        _ => (-pp, -pp + 1),
    };
    let g = poly(&[(qi(1), 2), (qi(2 * pp), 1), (qi(pp * pp + 1), 0)]);
    let f = lin(1, s) / g.clone();
    let log_value = expand(&(rat(1, 2) * (ln(g.subs('x', &num(hi))) - ln(g.subs('x', &num(lo))))));
    let value = expand(&add(vec![log_value.clone(), num(d) * pik(tu - tl)]));
    let steps = vec![
        show("分子を分母の導関数の定数倍と定数に分ける", format!("{} = {}", tex(&f), tex(&add(vec![rat(1, 2) * lin(2, 2 * pp) / g.clone(), num(d) / g.clone()])))),
        show("前の項は $\\frac{g'}{g}$ の形", format!("\\frac{{1}}{{2}}\\left[\\log({})\\right]_{{{lo}}}^{{{hi}}} = {}", tex(&g), tex(&tidy(&log_value)))),
        show(format!("後ろの項は平方完成して $x+{pp}=\\tan\\theta$ とおく").replace("+-", "-"), tex(&(num(d) * pik(tu - tl)))),
        show("合わせると", tex(&tidy(&value))),
    ];
    Ok(definite(f, num(lo), num(hi), value, steps))
}
