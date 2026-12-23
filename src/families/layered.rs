//! 技巧を3つ以上重ねる不定積分（Lv4・5）。置き換え・部分積分・部分分数・共役などを
//! 続けて使い、x の式へ戻す。系統は既存のものに属する。
use super::antiderivative::{cn, domain, scaled, with_c, HALF};
use super::reverse::gcd_int;
use super::{def, points, Def, ALL, POSITIVE};
use crate::expr::*;
use crate::model::*;

pub fn defs() -> Vec<Def> {
    vec![
        def("trig_odd_power", "reciprocal_shifted", || grid(&[("cos", vec![1, 0]), ("a", vec![2, 3]), ("c", vec![1, 2, 3])]), || params(&[("cos", 1), ("a", 2), ("c", 1)]), reciprocal_shifted),
        def("trig_odd_power", "double_angle", || grid(&[("cos", vec![1, 0]), ("k", vec![1, -1, 3, -3]), ("c", vec![1, 2, 3])]), || params(&[("cos", 1), ("k", 1), ("c", 1)]), double_angle),
        def("half_angle", "two_factors", || grid(&[("code", (0..TRIPLES.len() as i128).collect()), ("c", vec![1, 2])]), || params(&[("code", 0), ("c", 1)]), two_factors),
        def("half_angle", "reciprocal_product", || grid(&[("s", vec![1, -1]), ("c", vec![1, 2, 4])]), || params(&[("s", 1), ("c", 1)]), reciprocal_product),
        def("substitution_rewrite", "square_repeated", || grid(&[("a", vec![1, 2, 3]), ("c", vec![1, 2, 4])]), || params(&[("a", 1), ("c", 1)]), square_repeated),
        def("substitution_rewrite", "exp_repeated", || grid(&[("a", vec![1, 2, 3]), ("c", vec![1, 2, 4])]), || params(&[("a", 1), ("c", 1)]), exp_repeated),
        def("parts_with_substitution", "log_over_linear_cube", || grid(&[("a", vec![1, 2, 3]), ("c", vec![1, 2, 4])]), || params(&[("a", 1), ("c", 1)]), log_over_linear_cube),
        def("parts_with_substitution", "log_over_exp", || grid(&[("a", vec![1, 2, 3]), ("c", vec![1, 2])]), || params(&[("a", 1), ("c", 1)]), log_over_exp),
        def("parts_with_substitution", "log_over_quadratic_square", || grid(&[("a", vec![1, 2, 3, 4]), ("c", vec![1, 2, 4])]), || params(&[("a", 1), ("c", 1)]), log_over_quadratic_square),
        def("parts_with_substitution", "log_sine_over_cos_squared", || grid(&[("s", vec![1, -1]), ("c", vec![1, 2, 3])]), || params(&[("s", 1), ("c", 1)]), log_sine_over_cos_squared),
        def("parts_with_substitution", "x_sine_over_cos_squared", || grid(&[("cos", vec![1, 0]), ("c", vec![1, 2, 4])]), || params(&[("cos", 1), ("c", 1)]), x_sine_over_cos_squared),
        def("parts_with_substitution", "x_exp_over_root", || grid(&[("k", vec![1, 2, 3]), ("c", vec![1, 2])]), || params(&[("k", 1), ("c", 1)]), x_exp_over_root),
        def("parts_with_substitution", "log_root_over_square", || grid(&[("k", vec![1, 2, 3]), ("c", vec![1, 2, 4])]), || params(&[("k", 1), ("c", 1)]), log_root_over_square),
        def("rational_quadratic_factor", "divide_then_double", || grid(&[("s", vec![1, -1]), ("c", vec![1, 2, 4])]), || params(&[("s", 1), ("c", 1)]), divide_then_double),
        def("tangent_substitution", "square_times_root", || grid(&[("a", vec![1, 2, 3]), ("c", vec![1, 2, 4])]), || params(&[("a", 1), ("c", 1)]), square_times_root),
        def("root_substitution", "root_over_x", || grid(&[("a", vec![1, 2, 3]), ("c", vec![1, 2])]), || params(&[("a", 1), ("c", 1)]), root_over_x),
        def("root_substitution", "nested_root", || grid(&[("k", vec![1, 2, 3]), ("c", vec![1, 2])]), || params(&[("k", 1), ("c", 1)]), nested_root),
        def("root_substitution", "root_of_quotient", || grid(&[("a", vec![1, 2, 3, 4]), ("c", vec![1, 2])]), || params(&[("a", 1), ("c", 1)]), root_of_quotient),
        def("root_substitution", "root_over_square", || grid(&[("m", vec![1, 2, 3, 4, 9]), ("c", vec![1, 2])]), || params(&[("m", 1), ("c", 1)]), root_over_square),
        def("root_substitution", "root_conjugate", || grid(&[("a", vec![1, 2, 3]), ("c", vec![1, 2, 3])]), || params(&[("a", 1), ("c", 1)]), root_conjugate),
        def("root_substitution", "square_root_product", || grid(&[("a", vec![1, 2]), ("c", vec![1, 2, 4])]), || params(&[("a", 1), ("c", 1)]), square_root_product),
        def("exponential_hyperbolic", "x_log_root", || grid(&[("m", vec![1, 2, 3, 4]), ("c", vec![1, 2, 4])]), || params(&[("m", 1), ("c", 1)]), x_log_root),
    ]
}

// ---------- helpers ----------

/// Σ cᵢ log|uᵢ| as one log; `true` marks a factor that is always positive.
fn join(terms: &[(Q, Expr, bool)]) -> Expr {
    let num_g = terms.iter().fold(0i128, |g, (c, _, _)| gcd_int(g, *c.numer()));
    let den_l = terms.iter().fold(1i128, |l, (c, _, _)| l / gcd_int(l, *c.denom()) * c.denom());
    let g = q(num_g.abs(), den_l.abs());
    let factors = terms
        .iter()
        .map(|(c, u, positive)| {
            let k = (c / g).to_integer();
            powi(if *positive || k % 2 == 0 { u.clone() } else { abs(u.clone()) }, k)
        })
        .collect();
    nq(g) * ln(mul(factors))
}
/// Σ cᵢ log|uᵢ| written term by term.
fn logs(terms: &[(Q, Expr, bool)]) -> Expr {
    add(terms.iter().map(|(c, u, _)| nq(*c) * ln_abs(u.clone())).collect())
}
/// c₁/u₁ + c₂/u₂ + … in the given order
fn fractions(terms: &[(Q, Expr)]) -> Expr {
    add(terms.iter().map(|(c, u)| nq(*c) / u.clone()).collect())
}
fn root(m: i128) -> Expr {
    sqrt(add(vec![powi(x(), 2), num(m)]))
}
/// ∫ g dv = result
fn done(g: &Expr, v: &str, big: &Expr) -> String {
    format!("{} = {}", indef_tex(g, v), with_c(big))
}

// ---------- trigonometric ----------

/// t = cos x (dt = -sin x dx) or t = sin x, for 1/(sin x·g(cos x)) and 1/(cos x·g(sin x)).
struct Swap {
    outer: Expr,
    inner: Expr,
    sign: i128,
}
fn swap(use_cos: bool) -> Swap {
    if use_cos {
        Swap { outer: cos(x()), inner: sin(x()), sign: 1 }
    } else {
        Swap { outer: sin(x()), inner: cos(x()), sign: -1 }
    }
}
/// The steps from ∫ c/(outer·g(inner)) dx on, with g(t) = m·t + k:
/// 1/((1-t²)(mt+k)) = A/(1-t) + B/(1+t) + C/(mt+k).
fn swapped(f: &Expr, w: &Swap, c: i128, m: i128, k: i128, positive: bool) -> (Vec<Step>, Expr, Expr) {
    let (aa, bb, cc) = (q(1, 2 * (m + k)), q(1, 2 * (k - m)), q(m * m, m * m - k * k));
    let g = |v: Expr| add(vec![num(m) * v, num(k)]);
    let whole = one() / (add(vec![one(), num(-1) * powi(t(), 2)]) * g(t()));
    let split = fractions(&[(aa, one() - t()), (bb, one() + t()), (cc, g(t()))]);
    let s = qi(w.sign * c);
    let terms = |v: Expr| vec![(-aa * s, one() - v.clone(), true), (bb * s, one() + v.clone(), true), (cc * s / qi(m), g(v), positive)];
    let (ot, it) = (tex(&w.outer), tex(&w.inner));
    let raw = logs(&terms(w.inner.clone()));
    let fin = join(&terms(w.inner.clone()));
    let minus = if w.sign < 0 { "-" } else { "" };
    let steps = vec![
        show(
            format!("分母・分子に ${ot}$ を掛け、${}=1-{}$ と書いて $t={it}$ とおく（$dt={minus}{ot}\\,dx$）", tex(&powi(w.outer.clone(), 2)), tex(&powi(w.inner.clone(), 2))),
            format!("{} = {}{}", indef_tex(f, "x"), cn(w.sign * c), indef_tex(&whole, "t")),
        ),
        show("$1-t^2=(1-t)(1+t)$ なので、部分分数に分ける", format!("{} = {}", tex(&whole), tex(&split))),
        show(format!("積分して $t={it}$ を戻すと"), with_c(&raw)),
    ];
    (steps, raw, fin)
}

fn reciprocal_shifted(p: &Params) -> Result<Built, String> {
    let (a, c) = (p.i("a"), p.i("c"));
    let w = swap(p.i("cos") == 1);
    let f = num(c) / (w.outer.clone() * add(vec![w.inner.clone(), num(a)]));
    let (mut steps, raw, fin) = swapped(&f, &w, c, 1, a, true);
    let it = tex(&w.inner);
    steps.push(say(format!("$1-{it}>0$、$1+{it}>0$、${it}+{a}>0$ なので絶対値を外せる。")));
    let outer = w.outer.clone();
    Ok(indefinite(f, steps, raw, fin, &points(move |v| outer.at('x', v).abs() > 0.1)))
}

fn double_angle(p: &Params) -> Result<Built, String> {
    // c/(sin 2x + k sin x) = c/(sin x (2cos x + k)); the same with cos x
    let (k, c) = (p.i("k"), p.i("c"));
    let w = swap(p.i("cos") == 1);
    let f = num(c) / add(vec![sin(num(2) * x()), num(k) * w.outer.clone()]);
    let factored = num(c) / (w.outer.clone() * add(vec![num(2) * w.inner.clone(), num(k)]));
    let positive = k > 2;
    let (rest, raw, fin) = swapped(&factored, &w, c, 2, k, positive);
    let mut steps = vec![show(format!("2倍角の公式 $\\sin 2x=2\\sin x\\cos x$ で、分母を ${}$ でくくる", tex(&w.outer)), format!("{} = {}", tex(&f), tex(&factored)))];
    steps.extend(rest);
    let it = tex(&w.inner);
    steps.push(say(format!("$1-{it}>0$、$1+{it}>0$ なので、この2つの絶対値は外せる。")));
    let (o, i) = (w.outer.clone(), w.inner.clone());
    Ok(indefinite(f, steps, raw, fin, &points(move |v| o.at('x', v).abs() > 0.1 && (2.0 * i.at('x', v) + k as f64).abs() > 0.1)))
}

/// p sin x + q cos x with p² + q² = r²
const TRIPLES: [(i128, i128, i128); 8] = [(3, 4, 5), (4, 3, 5), (-3, 4, 5), (-4, 3, 5), (5, 12, 13), (12, 5, 13), (-5, 12, 13), (-12, 5, 13)];
fn two_factors(p: &Params) -> Result<Built, String> {
    let c = p.i("c");
    let (ps, qc, r) = TRIPLES[p.i("code") as usize];
    // the positive term first
    let (s, k) = (num(ps) * sin(x()), num(qc) * cos(x()));
    let f = num(c) / add(if ps > 0 { vec![s, k] } else { vec![k, s] });
    // q + 2pt - qt² = κ(n - dt)(d + nt), n/d = (r+p)/q
    let g = gcd_int(r + ps, qc);
    let (n, d) = ((r + ps) / g, qc / g);
    let kappa = qc / (n * d);
    let u = |v: Expr| poly_in(v, &[(qi(n), 1), (qi(d), 0)]);
    let w = |v: Expr| add(vec![num(n), num(-d) * v]);
    let quad = add(vec![num(qc), num(2 * ps) * t(), num(-qc) * powi(t(), 2)]);
    let whole = num(2 * c) / quad.clone();
    let k = q(c, r);
    let of = |v: Expr| nq(k) * ln_abs(u(v.clone()) / w(v));
    let big = of(tan(rat(1, 2) * x()));
    let split = fractions(&[(qi(n), u(t())), (qi(d), w(t()))]);
    let front = if kappa == 1 { String::new() } else { kappa.to_string() };
    let steps = vec![
        show(HALF, format!("{} = {}", indef_tex(&f, "x"), indef_tex(&whole, "t"))),
        show(
            format!("分母は ${}={front}\\left({}\\right)\\left({}\\right)$ と因数分解できるので、部分分数に分ける", tex(&quad), tex(&w(t())), tex(&u(t()))),
            format!("{} = {}", tex(&whole), scaled(&nq(k), &tex(&split))),
        ),
        show("$t$ で積分する", done(&whole, "t", &of(t()))),
        show("$t$ を戻すと", with_c(&big)),
    ];
    let (a, b) = (n as f64, d as f64);
    Ok(indefinite(f, steps, big.clone(), big, &points(move |v| {
        let t = (v / 2.0).tan();
        v.abs() < 3.0 && (a * t + b).abs() > 0.1 && (a - b * t).abs() > 0.1
    })))
}

fn reciprocal_product(p: &Params) -> Result<Built, String> {
    // 1/(sin x (1 ± sin x + cos x)) → (1+t²)/(2t(1±t))
    let (s, c) = (p.i("s"), p.i("c"));
    let f = num(c) / (sin(x()) * add(vec![one(), num(s) * sin(x()), cos(x())]));
    let u = |v: Expr| add(vec![one(), num(s) * v]);
    let k = q(c, 2);
    let of = |v: Expr, joined: bool| {
        let log = if joined {
            ln(abs(v.clone()) / powi(u(v.clone()), 2))
        } else {
            add(vec![ln_abs(v.clone()), num(-2) * ln_abs(u(v.clone()))])
        };
        nq(k) * add(vec![num(s) * v, log])
    };
    let top = tan(rat(1, 2) * x());
    let (raw, fin) = (of(top.clone(), false), of(top, true));
    let ut = tex(&u(t()));
    let lead = coef(&nq(k));
    let frac = format!("\\frac{{1+t^2}}{{t\\left({ut}\\right)}}");
    let split = if s > 0 { "1+\\frac{1}{t}-\\frac{2}{1+t}" } else { "-1+\\frac{1}{t}+\\frac{2}{1-t}" };
    let steps = vec![
        show(HALF, format!("{} = {lead}\\int {frac}\\,dt", indef_tex(&f, "x"))),
        show("割り算をして分子の次数を下げ、残りを部分分数に分ける", format!("{frac} = {split}")),
        show("$t$ で積分して $t$ を戻すと", with_c(&raw)),
    ];
    Ok(indefinite(f, steps, raw, fin, &points(move |v| v.abs() < 3.0 && v.sin().abs() > 0.1 && (1.0 + s as f64 * (v / 2.0).tan()).abs() > 0.1)))
}

// ---------- substitution and repeated factors ----------

/// 1/(v(v+a)²) = (1/a²)(1/v - 1/(v+a)) - (1/a)/(v+a)²
fn repeated_split(v: &str, a: i128) -> String {
    let u = format!("{v}+{a}");
    let body = format!("\\frac{{1}}{{{v}}}-\\frac{{1}}{{{u}}}");
    let last = if a == 1 { format!("\\frac{{1}}{{({u})^2}}") } else { format!("\\frac{{1}}{{{a}({u})^2}}") };
    if a == 1 {
        format!("{body}-{last}")
    } else {
        format!("\\frac{{1}}{{{}}}\\left({body}\\right)-{last}", a * a)
    }
}

fn square_repeated(p: &Params) -> Result<Built, String> {
    let (a, c) = (p.i("a"), p.i("c"));
    let g = add(vec![powi(x(), 2), num(a)]);
    let f = num(c) / (x() * powi(g.clone(), 2));
    let (k, l) = (q(c, 2 * a * a), q(c, 2 * a));
    let raw = add(vec![nq(k) * ln(powi(x(), 2)), nq(-k) * ln(g.clone()), nq(l) / g.clone()]);
    let fin = add(vec![nq(k) * ln(powi(x(), 2) / g.clone()), nq(l) / g]);
    let whole = format!("\\frac{{1}}{{t(t+{a})^2}}");
    let steps = vec![
        show("分母・分子に $x$ を掛けて $t=x^2$ とおく（$dt=2x\\,dx$）", format!("{} = {}\\int {whole}\\,dt", indef_tex(&f, "x"), coef(&rat(c, 2)))),
        show("重複因数を含む部分分数に分ける", format!("{whole} = {}", repeated_split("t", a))),
        show("$t>0$ なので絶対値は不要で、$t=x^2$ を戻すと", with_c(&raw)),
    ];
    Ok(indefinite(f, steps, raw, fin, &points(ALL)))
}

fn exp_repeated(p: &Params) -> Result<Built, String> {
    let (a, c) = (p.i("a"), p.i("c"));
    let g = add(vec![exp(x()), num(a)]);
    let f = num(c) / powi(g.clone(), 2);
    let (k, l) = (q(c, a * a), q(c, a));
    let big = add(vec![nq(k) * x(), nq(-k) * ln(g.clone()), nq(l) / g]);
    let whole = format!("\\frac{{1}}{{t(t+{a})^2}}");
    let steps = vec![
        show("$t=e^x$ とおくと $dx=\\frac{dt}{t}$", format!("{} = {}\\int {whole}\\,dt", indef_tex(&f, "x"), cn(c))),
        show("重複因数を含む部分分数に分ける", format!("{whole} = {}", repeated_split("t", a))),
        show("$t>0$ なので絶対値は不要で、$t=e^x$ を戻すと（$\\log e^x=x$）", with_c(&big)),
    ];
    Ok(indefinite(f, steps, big.clone(), big, &points(ALL)))
}

// ---------- integration by parts with other techniques ----------

fn log_over_linear_cube(p: &Params) -> Result<Built, String> {
    let (a, c) = (p.i("a"), p.i("c"));
    let g = lin(1, a);
    let gt = tex(&g);
    let f = num(c) * ln(x()) / powi(g.clone(), 3);
    let first = nq(q(-c, 2)) * ln(x()) / powi(g.clone(), 2);
    let rest = one() / (x() * powi(g.clone(), 2));
    let (k, l) = (q(c, 2 * a * a), q(c, 2 * a));
    let raw = add(vec![first.clone(), nq(k) * ln(x()), nq(-k) * ln(g.clone()), nq(l) / g.clone()]);
    let fin = add(vec![first.clone(), nq(k) * ln(x() / g.clone()), nq(l) / g]);
    let steps = vec![
        show(
            format!("$\\left(-\\frac{{1}}{{2({gt})^2}}\\right)'=\\frac{{1}}{{({gt})^3}}$ を積分する側、$\\log x$ を微分する側にして部分積分する"),
            format!("{} = {} + {}{}", indef_tex(&f, "x"), tex(&first), coef(&rat(c, 2)), indef_tex(&rest, "x")),
        ),
        show("残りの積分は、重複因数を含む部分分数に分ける", format!("{} = {}", tex(&rest), repeated_split("x", a))),
        show("$x>0$ なので絶対値は不要で", with_c(&raw)),
    ];
    Ok(indefinite(f, steps, raw, fin, &points(POSITIVE)).statement(domain("x>0")))
}

fn log_over_exp(p: &Params) -> Result<Built, String> {
    let (a, c) = (p.i("a"), p.i("c"));
    let g = add(vec![exp(x()), num(a)]);
    let small = exp(num(-1) * x());
    let f = num(c) * small.clone() * ln(g.clone());
    let first = num(-c) * small.clone() * ln(g.clone());
    let rest = num(c) / g.clone();
    let k = q(c, a);
    let raw = add(vec![first.clone(), nq(k) * x(), nq(-k) * ln(g.clone())]);
    let fin = nq(k) * add(vec![x(), num(-1) * add(vec![one(), num(a) * small]) * ln(g)]);
    let steps = vec![
        show("$(-e^{-x})'=e^{-x}$ を積分する側にして部分積分すると、$e^{-x}\\cdot e^x=1$ と約分できる", format!("{} = {} + {}", indef_tex(&f, "x"), tex(&first), indef_tex(&rest, "x"))),
        show(
            "$t=e^x$ とおくと $dx=\\frac{dt}{t}$ で、部分分数に分けられる",
            format!("{} = {}\\int \\frac{{1}}{{t(t+{a})}}\\,dt = {}\\int \\left(\\frac{{1}}{{t}}-\\frac{{1}}{{t+{a}}}\\right) dt", indef_tex(&rest, "x"), cn(c), coef(&nq(k))),
        ),
        show("積分して $t=e^x$ を戻す（$\\log e^x=x$）", with_c(&raw)),
    ];
    Ok(indefinite(f, steps, raw, fin, &points(ALL)))
}

fn log_over_quadratic_square(p: &Params) -> Result<Built, String> {
    let (a, c) = (p.i("a"), p.i("c"));
    let g = add(vec![powi(x(), 2), num(a)]);
    let gt = tex(&g);
    let f = num(c) * x() * ln(x()) / powi(g.clone(), 2);
    let first = nq(q(-c, 2)) * ln(x()) / g.clone();
    let rest = one() / (x() * g.clone());
    let raw = add(vec![first.clone(), nq(q(c, 2 * a)) * ln(x()), nq(q(-c, 4 * a)) * ln(g.clone())]);
    let fin = add(vec![nq(q(c, 2 * a)) * powi(x(), 2) * ln(x()) / g.clone(), nq(q(-c, 4 * a)) * ln(g.clone())]);
    let steps = vec![
        show(
            format!("$\\left(-\\frac{{1}}{{2({gt})}}\\right)'=\\frac{{x}}{{({gt})^2}}$ を積分する側、$\\log x$ を微分する側にして部分積分する"),
            format!("{} = {} + {}{}", indef_tex(&f, "x"), tex(&first), coef(&rat(c, 2)), indef_tex(&rest, "x")),
        ),
        show("残りの積分は部分分数に分ける", format!("{} = {}", tex(&rest), scaled(&rat(1, a), &format!("\\frac{{1}}{{x}}-\\frac{{x}}{{{gt}}}")))),
        show(format!("$\\frac{{x}}{{{gt}}}=\\frac{{1}}{{2}}\\cdot\\frac{{({gt})'}}{{{gt}}}$、$x>0$ なので"), with_c(&raw)),
        say("$\\log x$ の項を通分してまとめる。"),
    ];
    Ok(indefinite(f, steps, raw, fin, &points(POSITIVE)).statement(domain("x>0")))
}

fn log_sine_over_cos_squared(p: &Params) -> Result<Built, String> {
    let (s, c) = (p.i("s"), p.i("c"));
    let g = add(vec![one(), num(s) * sin(x())]);
    let gt = tex(&g);
    let conj = tex(&add(vec![one(), num(-s) * sin(x())]));
    let f = num(c) * ln(g.clone()) / powi(cos(x()), 2);
    let first = num(c) * tan(x()) * ln(g.clone());
    let rest = sin(x()) / g.clone();
    let recip_g = one() / g.clone();
    let part = add(vec![tan(x()), num(-s) / cos(x())]);
    let big = add(vec![first.clone(), num(-c) * x(), num(c) * tan(x()), num(-s * c) / cos(x())]);
    let steps = vec![
        show(
            format!("$(\\tan x)'=\\frac{{1}}{{\\cos^2x}}$ を積分する側にして部分積分すると、$\\tan x\\cos x=\\sin x$ なので"),
            format!("{} = {} {} {}{}", indef_tex(&f, "x"), tex(&first), if s > 0 { "-" } else { "+" }, cn(c), indef_tex(&rest, "x")),
        ),
        show("分子の次数を下げる", if s > 0 { format!("{} = 1-{}", tex(&rest), tex(&recip_g)) } else { format!("{} = -1+{}", tex(&rest), tex(&recip_g)) }),
        show(
            format!("$\\frac{{1}}{{{gt}}}$ は、分母・分子に ${conj}$ を掛けて分母を $\\cos^2x$ にする"),
            format!("{} = \\int \\left(\\frac{{1}}{{\\cos^2x}}{}\\frac{{\\sin x}}{{\\cos^2x}}\\right) dx = {}", indef_tex(&recip_g, "x"), if s > 0 { "-" } else { "+" }, with_c(&part)),
        ),
        show("合わせると", with_c(&big)),
    ];
    Ok(indefinite(f, steps, big.clone(), big, &points(|v| v.cos().abs() > 0.1)))
}

fn x_sine_over_cos_squared(p: &Params) -> Result<Built, String> {
    // x sin x/cos²x: (1/cos x)' ; x cos x/sin²x: (-1/sin x)'
    let (use_cos, c) = (p.i("cos") == 1, p.i("c"));
    let w = swap(use_cos);
    let sg = w.sign;
    let f = num(c) * x() * w.inner.clone() / powi(w.outer.clone(), 2);
    let first = num(sg * c) * x() / w.outer.clone();
    let rest = one() / w.outer.clone();
    let i = w.inner.clone();
    // ∫dx/outer = ±(1/2)log((1+inner)/(1-inner)); the outer sign cancels
    let half = nq(q(-c, 2));
    let raw = add(vec![first.clone(), half.clone() * ln_abs(one() + i.clone()), nq(q(c, 2)) * ln_abs(one() - i.clone())]);
    let fin = add(vec![first.clone(), nq(q(c, 2)) * ln((one() - i.clone()) / (one() + i.clone()))]);
    let (ot, it) = (tex(&w.outer), tex(&i));
    let minus = if sg < 0 { "-" } else { "" };
    let steps = vec![
        show(
            format!("$\\left({minus}\\frac{{1}}{{{ot}}}\\right)'=\\frac{{{it}}}{{{}}}$ を積分する側、$x$ を微分する側にして部分積分する", tex(&powi(w.outer.clone(), 2))),
            format!("{} = {} {} {}{}", indef_tex(&f, "x"), tex(&first), if sg > 0 { "-" } else { "+" }, cn(c), indef_tex(&rest, "x")),
        ),
        show(
            format!("残りの積分は、分母・分子に ${ot}$ を掛けて $t={it}$ とおき（$dt={minus}{ot}\\,dx$）、部分分数に分ける"),
            format!("{} = {minus}\\int \\frac{{1}}{{1-t^2}}\\,dt = {minus}\\frac{{1}}{{2}}\\int\\left(\\frac{{1}}{{1+t}}+\\frac{{1}}{{1-t}}\\right)dt", indef_tex(&rest, "x")),
        ),
        show(format!("積分して $t={it}$ を戻すと"), with_c(&raw)),
        say(format!("$1+{it}>0$、$1-{it}>0$ なので、log をまとめて絶対値を外せる。")),
    ];
    let o = w.outer.clone();
    Ok(indefinite(f, steps, raw, fin, &points(move |v| o.at('x', v).abs() > 0.1)))
}

fn x_exp_over_root(p: &Params) -> Result<Built, String> {
    let (k, c) = (p.i("k"), p.i("c"));
    let k2 = k * k;
    let r = sqrt(add(vec![exp(x()), num(k2)]));
    let rt = tex(&r);
    let f = num(c) * x() * exp(x()) / r.clone();
    let first = num(2 * c) * x() * r.clone();
    let log = |v: Expr| ln((v.clone() - num(k)) / (v + num(k)));
    let part = |v: Expr| add(vec![num(2) * v.clone(), num(k) * log(v)]);
    let raw = add(vec![first.clone(), num(-4 * c) * r.clone(), num(-2 * c * k) * log(r.clone())]);
    let fin = num(2 * c) * add(vec![(x() - num(2)) * r.clone(), num(-k) * log(r.clone())]);
    let steps = vec![
        show(
            format!("$\\left(2{rt}\\right)'=\\frac{{e^x}}{{{rt}}}$ を積分する側、$x$ を微分する側にして部分積分する"),
            format!("{} = {} - {}{}", indef_tex(&f, "x"), tex(&first), 2 * c, indef_tex(&r, "x")),
        ),
        show(
            format!("$t={rt}$ とおくと $e^x=t^2-{k2}$、$dx=\\frac{{2t}}{{t^2-{k2}}}dt$"),
            format!("{} = \\int \\frac{{2t^2}}{{t^2-{k2}}}\\,dt = \\int \\left(2+\\frac{{{}}}{{t^2-{k2}}}\\right) dt", indef_tex(&r, "x"), 2 * k2),
        ),
        show("部分分数に分ける", format!("\\frac{{{}}}{{t^2-{k2}}} = {}", 2 * k2, scaled(&num(k), &format!("\\frac{{1}}{{t-{k}}}-\\frac{{1}}{{t+{k}}}")))),
        show(format!("$t>{k}$ なので絶対値は不要で、$t$ を戻すと"), done(&r, "x", &part(r.clone()))),
        show("合わせると", with_c(&raw)),
    ];
    Ok(indefinite(f, steps, raw, fin, &points(ALL)))
}

fn log_root_over_square(p: &Params) -> Result<Built, String> {
    let (k, c) = (p.i("k"), p.i("c"));
    let k2 = k * k;
    let r = sqrt(lin(1, k2));
    let rt = tex(&r);
    let f = num(c) * ln(add(vec![r.clone(), num(k)])) / powi(x(), 2);
    let big = add(vec![
        num(-c) * ln(add(vec![r.clone(), num(k)])) / x(),
        nq(q(c, 4 * k2)) * ln((r.clone() - num(k)) / (r.clone() + num(k))),
        nq(q(c, 2 * k)) / (r.clone() + num(k)),
    ]);
    let whole = format!("\\frac{{1}}{{(t-{k})(t+{k})^2}}");
    let two = if c == 1 { "2".to_string() } else { (2 * c).to_string() };
    let steps = vec![
        show(
            format!("$t={rt}$ とおくと $x=t^2-{k2}$、$dx=2t\\,dt$"),
            format!("{} = {two}\\int \\frac{{t\\log(t+{k})}}{{(t^2-{k2})^2}}\\,dt", indef_tex(&f, "x")),
        ),
        show(
            format!("$\\left(-\\frac{{1}}{{t^2-{k2}}}\\right)'=\\frac{{2t}}{{(t^2-{k2})^2}}$ を積分する側にして部分積分する"),
            format!("\\int \\frac{{2t\\log(t+{k})}}{{(t^2-{k2})^2}}\\,dt = -\\frac{{\\log(t+{k})}}{{t^2-{k2}}} + \\int {whole}\\,dt"),
        ),
        show(
            "重複因数を含む部分分数に分ける",
            format!("{whole} = \\frac{{1}}{{{}}}\\left(\\frac{{1}}{{t-{k}}}-\\frac{{1}}{{t+{k}}}\\right)-\\frac{{1}}{{{}(t+{k})^2}}", 4 * k2, 2 * k),
        ),
        show(format!("$x>0$ より $t>{k}$ なので絶対値は不要で、$t$ を戻すと（$t^2-{k2}=x$）"), with_c(&big)),
    ];
    Ok(indefinite(f, steps, big.clone(), big, &points(POSITIVE)).statement(domain("x>0")))
}

// ---------- rational functions ----------

fn divide_then_double(p: &Params) -> Result<Built, String> {
    let (s, c) = (p.i("s"), p.i("c"));
    let (l, quad) = (lin(1, s), add(vec![powi(x(), 2), one()]));
    let f = num(c) * powi(x(), 4) / (powi(l.clone(), 2) * quad.clone());
    let first = num(c) * x();
    let last = nq(q(-c, 2)) / l.clone();
    let raw = add(vec![first.clone(), nq(q(-3 * s * c, 2)) * ln_abs(l.clone()), last.clone(), nq(q(-s * c, 4)) * ln(quad.clone())]);
    let fin = add(vec![first, last, nq(q(-s * c, 4)) * ln(powi(l.clone(), 6) * quad)]);
    let lt = tex(&l);
    let (b, m) = (format!("\\frac{{x^4}}{{({lt})^2(x^2+1)}}"), if s > 0 { "-" } else { "+" });
    let steps = vec![
        show(
            format!("分子と分母の次数が等しいので、割り算をして ${b}=1+\\frac{{A}}{{{lt}}}+\\frac{{B}}{{({lt})^2}}+\\frac{{Cx+D}}{{x^2+1}}$ とおき、分母を払って係数を比べると"),
            format!("A = {}\\frac{{3}}{{2}},\\quad B = \\frac{{1}}{{2}},\\quad C = {}\\frac{{1}}{{2}},\\quad D = 0", if s > 0 { "-" } else { "" }, if s > 0 { "-" } else { "" }),
        ),
        show("よって", format!("{b} = 1{m}\\frac{{3}}{{2({lt})}}+\\frac{{1}}{{2({lt})^2}}{m}\\frac{{x}}{{2(x^2+1)}}")),
        show("$\\frac{x}{x^2+1}=\\frac{1}{2}\\cdot\\frac{(x^2+1)'}{x^2+1}$ なので", with_c(&raw)),
    ];
    Ok(indefinite(f, steps, raw, fin, &points(move |v| (v + s as f64).abs() > 0.1)))
}

// ---------- roots ----------

fn square_times_root(p: &Params) -> Result<Built, String> {
    let (a, c) = (p.i("a"), p.i("c"));
    let a2 = a * a;
    let r = root(a2);
    let rt = tex(&r);
    let f = num(c) / (powi(x(), 2) * r.clone());
    let k = nq(q(c, a2));
    let big = nq(q(-c, a2)) * r.clone() / x();
    let steps = vec![
        show(
            format!("$x={}\\tan\\theta\\ \\left(-\\frac{{\\pi}}{{2}}<\\theta<\\frac{{\\pi}}{{2}}\\right)$ とおくと $dx=\\frac{{{a}}}{{\\cos^2\\theta}}d\\theta$、${rt}=\\frac{{{a}}}{{\\cos\\theta}}$ なので", cn(a)),
            format!("{} = {}\\int \\frac{{\\cos\\theta}}{{\\sin^2\\theta}}\\,d\\theta", indef_tex(&f, "x"), coef(&k)),
        ),
        show("$(\\sin\\theta)'=\\cos\\theta$ なので", format!("{}\\int \\frac{{\\cos\\theta}}{{\\sin^2\\theta}}\\,d\\theta = -{}\\frac{{1}}{{\\sin\\theta}} + C", coef(&k), if k == one() { String::new() } else { format!("{}\\cdot", tex(&k)) })),
        show(format!("$\\cos\\theta=\\frac{{{a}}}{{{rt}}}$ なので、$x$ に戻すと"), format!("\\sin\\theta = \\tan\\theta\\cos\\theta = \\frac{{x}}{{{rt}}}")),
        show("よって", with_c(&big)),
    ];
    Ok(indefinite(f, steps, big.clone(), big, &points(ALL)))
}

/// ∫ lead·t²/(t²-k²) dt = lead·t + (lead·k/2)·log((t-k)/(t+k)), written in three steps.
fn even_quotient(lead: i128, k: i128) -> (String, Vec<Step>) {
    let k2 = k * k;
    let top = lead * k2;
    let body = format!("\\frac{{{}t^2}}{{t^2-{k2}}}", cn(lead));
    let steps = vec![
        show("分子の次数を下げる", format!("{body} = {lead}+\\frac{{{top}}}{{t^2-{k2}}}")),
        show("部分分数に分ける", format!("\\frac{{{top}}}{{t^2-{k2}}} = {}", scaled(&nq(q(top, 2 * k)), &format!("\\frac{{1}}{{t-{k}}}-\\frac{{1}}{{t+{k}}}")))),
    ];
    (body, steps)
}
fn even_result(v: Expr, lead: i128, k: i128) -> Expr {
    add(vec![num(lead) * v.clone(), nq(q(lead * k, 2)) * ln((v.clone() - num(k)) / (v + num(k)))])
}

fn root_over_x(p: &Params) -> Result<Built, String> {
    let (a, c) = (p.i("a"), p.i("c"));
    let a2 = a * a;
    let r = root(a2);
    let rt = tex(&r);
    let f = num(c) * r.clone() / x();
    let big = even_result(r, c, a);
    let (body, rest) = even_quotient(c, a);
    let mut steps = vec![show(
        format!("$t={rt}$ とおくと $x^2=t^2-{a2}$、$x\\,dx=t\\,dt$ なので $\\frac{{dx}}{{x}}=\\frac{{x\\,dx}}{{x^2}}=\\frac{{t}}{{t^2-{a2}}}dt$"),
        format!("{} = \\int {body}\\,dt", indef_tex(&f, "x")),
    )];
    steps.extend(rest);
    steps.push(show(format!("$t>{a}$ なので絶対値は不要で、$t$ を戻すと"), with_c(&big)));
    Ok(indefinite(f, steps, big.clone(), big, &points(ALL)))
}

fn nested_root(p: &Params) -> Result<Built, String> {
    let (k, c) = (p.i("k"), p.i("c"));
    let k2 = k * k;
    let r = sqrt(add(vec![sqrt(x()), num(k2)]));
    let rt = tex(&r);
    let f = num(c) * r.clone() / x();
    let big = even_result(r, 4 * c, k);
    let (body, rest) = even_quotient(4 * c, k);
    let mut steps = vec![show(
        format!("$t={rt}$ とおくと $x=(t^2-{k2})^2$、$dx=4t(t^2-{k2})\\,dt$"),
        format!("{} = \\int {body}\\,dt", indef_tex(&f, "x")),
    )];
    steps.extend(rest);
    steps.push(show(format!("$t>{k}$ なので絶対値は不要で、$t$ を戻すと"), with_c(&big)));
    Ok(indefinite(f, steps, big.clone(), big, &points(POSITIVE)))
}

fn root_of_quotient(p: &Params) -> Result<Built, String> {
    let (a, c) = (p.i("a"), p.i("c"));
    let (s, r) = (sqrt(x()), sqrt(lin(1, a)));
    let f = num(c) * s.clone() / r.clone();
    let first = num(c) * s.clone() * r.clone();
    let raw = add(vec![first.clone(), nq(q(a * c, 2)) * ln((r.clone() - s.clone()) / (r.clone() + s.clone()))]);
    let fin = add(vec![first, num(-a * c) * ln(add(vec![s, r]))]);
    let lead = 2 * a * c;
    let whole = "\\frac{t^2}{(1-t^2)^2}";
    let k = nq(q(a * c, 2));
    let steps = vec![
        show(
            format!("$t=\\sqrt{{\\frac{{x}}{{x+{a}}}}}$ とおくと $x=\\frac{{{}t^2}}{{1-t^2}}$、$dx=\\frac{{{}t}}{{(1-t^2)^2}}dt$", cn(a), 2 * a),
            format!("{} = {lead}\\int {whole}\\,dt", indef_tex(&f, "x")),
        ),
        show("重複因数を含む部分分数に分ける", format!("{whole} = \\frac{{1}}{{4}}\\left\\{{\\frac{{1}}{{(1-t)^2}}+\\frac{{1}}{{(1+t)^2}}-\\frac{{1}}{{1-t}}-\\frac{{1}}{{1+t}}\\right\\}}")),
        show("$0<t<1$ に注意して積分する", format!("{lead}\\int {whole}\\,dt = {} + C", scaled(&k, "\\frac{2t}{1-t^2}+\\log\\frac{1-t}{1+t}"))),
        show(format!("$1-t^2=\\frac{{{a}}}{{x+{a}}}$ を使って $t$ を戻すと"), with_c(&raw)),
        say(format!("log の中の分母・分子に $\\sqrt{{x+{a}}}+\\sqrt{{x}}$ を掛けると、分子は ${a}$ になる。定数は $C$ に含める。")),
    ];
    Ok(indefinite(f, steps, raw, fin, &points(POSITIVE)).statement(domain("x>0")))
}

/// ∫ dx/√(x²+m) = log(x+√(x²+m)) + C by t = x + √(x²+m)
fn euler_step(m: i128) -> Step {
    let r = root(m);
    let rt = tex(&r);
    show(
        format!("$t=x+{rt}$ とおくと $\\frac{{dx}}{{{rt}}}=\\frac{{dt}}{{t}}$、$t>0$ なので"),
        done(&(one() / r.clone()), "x", &ln(add(vec![x(), r]))),
    )
}
/// ∫ √(x²+m)/x² dx = -√(x²+m)/x + ∫ dx/√(x²+m)
fn root_parts_step(m: i128) -> Step {
    let r = root(m);
    let rt = tex(&r);
    show(
        format!("$\\left(-\\frac{{1}}{{x}}\\right)'=\\frac{{1}}{{x^2}}$、$\\left({rt}\\right)'=\\frac{{x}}{{{rt}}}$ なので、部分積分すると"),
        format!("{} = {} + {}", indef_tex(&(r.clone() / powi(x(), 2)), "x"), tex(&(num(-1) * r.clone() / x())), indef_tex(&(one() / r), "x")),
    )
}

fn root_over_square(p: &Params) -> Result<Built, String> {
    let (m, c) = (p.i("m"), p.i("c"));
    let r = root(m);
    let f = num(c) * r.clone() / powi(x(), 2);
    let big = add(vec![num(c) * ln(add(vec![x(), r.clone()])), num(-c) * r / x()]);
    let steps = vec![root_parts_step(m), euler_step(m), show("よって", with_c(&big))];
    Ok(indefinite(f, steps, big.clone(), big, &points(ALL)))
}

fn root_conjugate(p: &Params) -> Result<Built, String> {
    let (a, c) = (p.i("a"), p.i("c"));
    let a2 = a * a;
    let r = root(a2);
    let rt = tex(&r);
    let f = num(c) / add(vec![r.clone(), num(a)]);
    let log = num(c) * ln(add(vec![x(), r.clone()]));
    let raw = add(vec![num(-c) * r.clone() / x(), log.clone(), num(a * c) / x()]);
    let fin = add(vec![log, num(-c) * x() / add(vec![r.clone(), num(a)])]);
    let steps = vec![
        show(
            format!("分母・分子に ${rt}-{a}$ を掛けると、分母は $(x^2+{a2})-{a2}=x^2$"),
            format!("{} = {}\\int \\frac{{{rt}}}{{x^2}}\\,dx - \\int \\frac{{{}}}{{x^2}}\\,dx", indef_tex(&f, "x"), cn(c), a * c),
        ),
        root_parts_step(a2),
        euler_step(a2),
        show("合わせると", with_c(&raw)),
        say(format!("$\\frac{{{rt}-{a}}}{{x}}=\\frac{{x}}{{{rt}+{a}}}$ とまとめると、$x=0$ でも成り立つ形になる。")),
    ];
    Ok(indefinite(f, steps, raw, fin, &points(ALL)))
}

fn square_root_product(p: &Params) -> Result<Built, String> {
    let (a, c) = (p.i("a"), p.i("c"));
    let (a2, a4) = (a * a, a * a * a * a);
    let r = root(a2);
    let rt = tex(&r);
    let f = num(c) * powi(x(), 2) * r.clone();
    let log = |d: i128| ln(add(vec![x(), r.clone()]) / num(d));
    let g = if a % 2 == 0 { 2 } else { 1 };
    let poly = add(vec![num(2 / g) * powi(x(), 2), num(a2 / g)]);
    let k = nq(q(c * g, 8));
    let of = |l: Expr| k.clone() * add(vec![x() * poly.clone() * r.clone(), num(-a4 / g) * l]);
    let (raw, fin) = (of(log(a)), of(log(1)));
    let ca = cn(a);
    let scale = |v: &str| if a == 1 { v.to_string() } else { format!("{ca}\\cdot {v}") };
    let u_tex = if a == 1 { format!("\\log\\left(x+{rt}\\right)") } else { format!("\\log\\frac{{x+{rt}}}{{{a}}}") };
    let back = x() * add(vec![num(2) * powi(x(), 2), num(a2)]) * r.clone() / num(8 * a4);
    let steps = vec![
        show(
            format!("$x={}$ とおくと $dx={}\\,du$、${rt}={}$ なので", scale("\\frac{e^u-e^{-u}}{2}"), scale("\\frac{e^u+e^{-u}}{2}"), scale("\\frac{e^u+e^{-u}}{2}")),
            format!("{} = {}\\int \\left(\\frac{{e^u-e^{{-u}}}}{{2}}\\cdot\\frac{{e^u+e^{{-u}}}}{{2}}\\right)^2 du = {}\\int \\left(\\frac{{e^{{2u}}-e^{{-2u}}}}{{4}}\\right)^2 du", indef_tex(&f, "x"), cn(c * a4), cn(c * a4)),
        ),
        show("展開して積分する", "\\int \\frac{e^{4u}-2+e^{-4u}}{16}\\,du = \\frac{e^{4u}-e^{-4u}}{64}-\\frac{u}{8} + C"),
        show(
            format!("$x+{rt}={ca}e^u$ より $u={u_tex}$。また $e^{{4u}}-e^{{-4u}}=(e^{{2u}}-e^{{-2u}})(e^{{2u}}+e^{{-2u}})$、$e^{{2u}}+e^{{-2u}}=(e^u-e^{{-u}})^2+2$ なので"),
            format!("\\frac{{e^{{4u}}-e^{{-4u}}}}{{64}} = {}", tex(&back)),
        ),
        show("$x$ に戻すと", with_c(&raw)),
    ];
    Ok(indefinite(f, steps, raw, fin, &points(ALL)))
}

fn x_log_root(p: &Params) -> Result<Built, String> {
    let (m, c) = (p.i("m"), p.i("c"));
    let r = root(m);
    let rt = tex(&r);
    let l = ln(add(vec![x(), r.clone()]));
    let f = num(c) * x() * l.clone();
    let first = nq(q(c, 2)) * powi(x(), 2) * l.clone();
    let sq = powi(x(), 2) / r.clone();
    let xr = x() * r.clone();
    let raw = add(vec![first.clone(), nq(q(-c, 4)) * xr.clone(), nq(q(m * c, 4)) * l.clone()]);
    let fin = nq(q(c, 4)) * add(vec![add(vec![num(2) * powi(x(), 2), num(m)]) * l, num(-1) * xr.clone()]);
    let steps = vec![
        show(
            format!("$\\left(\\log\\left(x+{rt}\\right)\\right)'=\\frac{{1}}{{{rt}}}$ に注意し、$x$ を積分する側にして部分積分する"),
            format!("{} = {} - {}{}", indef_tex(&f, "x"), tex(&first), coef(&rat(c, 2)), indef_tex(&sq, "x")),
        ),
        show(
            format!("$I={}$ とおき、$\\left({rt}\\right)'=\\frac{{x}}{{{rt}}}$ を使ってもう一度部分積分する", indef_tex(&sq, "x")),
            format!("I = {} - {}", tex(&xr), indef_tex(&r, "x")),
        ),
        show(
            format!("${rt}={}+{}$ を使うと、右辺に $I$ が現れる", tex(&sq), tex(&(num(m) / r.clone()))),
            format!("I = {} - I - {}{} \\quad\\text{{より}}\\quad 2I = {} - {}{}", tex(&xr), cn(m), indef_tex(&(one() / r.clone()), "x"), tex(&xr), cn(m), indef_tex(&(one() / r.clone()), "x")),
        ),
        euler_step(m),
        show("$I$ を求めて代入すると", with_c(&raw)),
    ];
    Ok(indefinite(f, steps, raw, fin, &points(ALL)))
}
