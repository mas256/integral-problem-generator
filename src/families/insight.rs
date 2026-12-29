//! 形を見抜いてから解く積分：共役・隠れた微分・逆数の置換・三角関数の恒等式などで、
//! 見た目の複雑な式を簡単な積分に直す。系統は既存のものに属する。
use super::antiderivative::{cn, scaled, with_c};
use super::combined::{angles, int, simp, theta_range};
use super::{def, points, Def, ALL};
use crate::expr::*;
use crate::model::*;

pub fn defs() -> Vec<Def> {
    vec![
        // indefinite
        def("trig_odd_power", "even_reciprocal", || grid(&[("code", (0..EVEN.len() as i128).collect()), ("c", vec![1, 2, 3])]), || params(&[("code", 0), ("c", 1)]), even_reciprocal),
        def("trig_odd_power", "conjugate_sum", || grid(&[("cos", vec![0, 1]), ("e", vec![1, -1]), ("c", vec![1, 2, 4])]), || params(&[("cos", 0), ("e", 1), ("c", 1)]), conjugate_sum),
        def("exp_trig_cyclic", "times_x", || grid(&[("cos", vec![0, 1]), ("a", vec![1, -1]), ("b", vec![1]), ("c", vec![1, 2])]), || params(&[("cos", 0), ("a", 1), ("b", 1), ("c", 1)]), times_x),
        def("product_rule_reverse", "hidden_quotient", || grid(&[("kind", vec![0, 1]), ("c", vec![1, 2, 3])]), || params(&[("kind", 0), ("c", 1)]), hidden_quotient),
        def("substitution_rewrite", "hidden_exp_quotient", || grid(&[("cos", vec![0, 1]), ("j", vec![1, 2, 3]), ("c", vec![1, 2])]), || params(&[("cos", 0), ("j", 2), ("c", 1)]), hidden_exp_quotient),
        def("partial_fraction_repeated", "high_power", || grid(&[("s", vec![1, -1]), ("n", vec![2, 3, 4, 5]), ("c", vec![1, 2])]).into_iter().filter(|p| p.i("s") == 1 || p.i("n") % 2 == 1).collect(), || params(&[("s", 1), ("n", 3), ("c", 1)]), high_power),
        // definite
        def("trig_identity", "orthogonal_square", || grid(&[("cos", vec![0, 1]), ("n", vec![2, 3, 4]), ("w", vec![1, 0]), ("half", vec![0, 1])]).into_iter().filter(|p| (p.i("n"), p.i("w"), p.i("half")) != (4, 1, 0)).collect(), || params(&[("cos", 0), ("n", 3), ("w", 1), ("half", 0)]), orthogonal_square),
        def("interval_reversal", "log_rational_square", || grid(&[("kind", vec![0, 1]), ("c", vec![1, 2, 4])]), || params(&[("kind", 0), ("c", 1)]), log_rational_square),
        def("interval_reversal", "cubic_weight", || grid(&[("den", vec![1, 2, 3]), ("c", vec![1, 2, 4])]).into_iter().filter(|p| p.i("den") < 3 || p.i("c") > 1).collect(), || params(&[("den", 1), ("c", 1)]), cubic_weight),
        def("interval_reversal", "half_sine_root", || grid(&[("cos", vec![0, 1]), ("c", vec![1, 2, 3, 4])]), || params(&[("cos", 0), ("c", 1)]), half_sine_root),
        def("interval_reversal", "sum_to_one_root", || grid(&[("n", vec![0, 1]), ("k", vec![1, 2, 3]), ("c", vec![1, 2])]), || params(&[("n", 1), ("k", 1), ("c", 1)]), sum_to_one_root),
        def("sine_substitution", "root_quotient", || grid(&[("a", vec![0, 1]), ("l", vec![1, 2, 4]), ("iv", vec![0, 1, 2, 3, 4, 5])]), || params(&[("a", 1), ("l", 1), ("iv", 3)]), root_quotient),
        def("reciprocal_substitution", "difference_cos", || grid(&[("code", (0..PAIRS.len() as i128).collect()), ("c", vec![1, 2])]), || params(&[("code", 0), ("c", 1)]), difference_cos),
        def("reciprocal_substitution", "difference_square", || grid(&[("a", vec![1, 2]), ("d", vec![1, 2]), ("c", vec![1, 2, 4])]), || params(&[("a", 1), ("d", 1), ("c", 1)]), difference_square),
        def("integral_reduction", "one_plus_trig", || grid(&[("cos", vec![0, 1]), ("n", vec![2, 3, 4])]), || params(&[("cos", 0), ("n", 3)]), one_plus_trig),
        def("integral_reduction", "power_root", || grid(&[("m", vec![3, 4, 5]), ("n", vec![1, 2, 3])]), || params(&[("m", 3), ("n", 1)]), power_root),
    ]
}

// ---------- helpers ----------

fn lead(s: i128) -> &'static str {
    if s > 0 { "" } else { "-" }
}
fn e_pow(k: i128) -> Expr {
    exp(num(k) * x())
}
/// ∫_0^{π/2} sin^{2n}θ dθ
fn wallis(n: i128) -> Expr {
    nq((1..=n).fold(q(1, 2), |v, k| v * q(2 * k - 1, 2 * k))) * pi()
}
fn wallis_product(n: i128) -> String {
    (1..=n).rev().map(|k| format!("\\frac{{{}}}{{{}}}", 2 * k - 1, 2 * k)).collect::<Vec<_>>().join("\\cdot") + "\\cdot\\frac{\\pi}{2}"
}

// ---------- trigonometric ----------

/// exponents (m, n) of 1/(sinᵐx cosⁿx), both even
const EVEN: [(i128, i128); 6] = [(4, 0), (0, 4), (2, 2), (4, 2), (2, 4), (6, 0)];
fn even_reciprocal(p: &Params) -> Result<Built, String> {
    let ((m, n), c) = (EVEN[p.i("code") as usize], p.i("c"));
    let f = num(c) / (powi(sin(x()), m) * powi(cos(x()), n));
    let e = (m + n) / 2 - 1;
    // (1+t²)^e / t^m, expanded with the highest power first
    let binom = |k: i128| (0..k).fold(1i128, |v, i| v * (e - i) / (i + 1));
    let terms: Vec<(Q, i128)> = (0..=e).rev().map(|k| (qi(binom(k)), 2 * k - m)).collect();
    let sum = poly_in(t(), &terms);
    let int_terms: Vec<(Q, i128)> = terms.iter().map(|(a, k)| (*a * qi(c) / qi(k + 1), k + 1)).collect();
    let big = poly_in(tan(x()), &int_terms);
    let top = if e == 1 { "1+t^2".to_string() } else { format!("(1+t^2)^{e}") };
    let whole = if m == 0 { top } else { format!("\\frac{{{top}}}{{t^{m}}}") };
    let sum_int = if terms.len() > 1 { format!("\\left({}\\right)", tex(&sum)) } else { tex(&sum) };
    let steps = vec![
        show(
            if m == 0 { "$t=\\tan x$ とおくと $dt=\\frac{dx}{\\cos^2x}$、$\\frac{1}{\\cos^2x}=1+t^2$ なので".to_string() } else { "$t=\\tan x$ とおくと $dt=\\frac{dx}{\\cos^2x}$、$\\frac{1}{\\cos^2x}=1+t^2$、$\\sin^2x=\\frac{t^2}{1+t^2}$ なので".to_string() },
            format!("{} = {}\\int {whole}\\,dt", indef_tex(&f, "x"), cn(c)),
        ),
        show("展開して項別に積分し、$t$ を戻すと", format!("{}\\int {sum_int}\\,dt = {}", cn(c), with_c(&big))),
    ];
    Ok(indefinite(f, steps, big.clone(), big, &points(|v| v.sin().abs() > 0.1 && v.cos().abs() > 0.1)))
}

fn conjugate_sum(p: &Params) -> Result<Built, String> {
    let (use_cos, e, c) = (p.i("cos") == 1, p.i("e"), p.i("c"));
    let (s, co) = (sin(x()), cos(x()));
    let k = nq(q(c, 2));
    let (top, a, b, body, big, other) = if use_cos {
        // cos²x/(1+sin x+e cos x)
        (powi(co.clone(), 2), one(), num(e), add(vec![one() - num(e) * co.clone()]) / s.clone(),
         add(vec![num(e) * s.clone(), co.clone(), num(-e) * ln(add(vec![one(), num(e) * co.clone()]))]), s.clone())
    } else {
        (powi(s.clone(), 2), num(e), one(), add(vec![one() - num(e) * s.clone()]) / co.clone(),
         add(vec![num(e) * ln(add(vec![one(), num(e) * s.clone()])), num(-1) * s.clone(), num(-e) * co.clone()]), co.clone())
    };
    let inner = add(vec![a.clone() * s.clone(), b.clone() * co.clone()]);
    let den = add(vec![one(), a * s.clone(), b * co.clone()]);
    let f = num(c) * top.clone() / den;
    // the remaining terms: -cos x + e sin x or e cos x - sin x
    let (first, trig) = if use_cos { (co.clone(), add(vec![num(e) * co.clone(), num(-1) * s.clone()])) } else { (s.clone(), add(vec![num(e) * s.clone(), num(-1) * co.clone()])) };
    // here the first sign: sin²: (1-e s)/c - c + e s ; cos²: (1-e c)/s - s + e c
    let simple = add(vec![body.clone(), trig]);
    let quotient = other.clone() / add(vec![one(), num(e) * first.clone()]);
    let raw = k.clone() * big;
    let it = tex(&inner);
    let steps = vec![
        show(
            format!("$\\left({it}\\right)^2-1={}\\sin x\\cos x$ なので、分母・分子に ${it}-1$ を掛けると", cn(2 * e)),
            format!("{} = {}\\cdot\\frac{{{}\\left({it}-1\\right)}}{{{}}}", tex(&f), if c == 1 { "\\frac{1}{2}".to_string() } else { tex(&k) }, tex(&first), tex(&(num(e) * other.clone()))),
        ),
        show(format!("展開し、${}={}$ を使って項に分ける", tex(&powi(first.clone(), 2)), tex(&add(vec![one(), num(-1) * powi(other.clone(), 2)]))), format!("{} = {}", tex(&f), scaled(&k, &tex(&simple)))),
        show(format!("$1-{}=(1-{})(1+{})$ なので", tex(&powi(first.clone(), 2)), tex(&first), tex(&first)), format!("{} = {}", tex(&body), tex(&quotient))),
        show("分子は分母の導関数の定数倍なので、積分すると", with_c(&raw)),
    ];
    Ok(indefinite(f.clone(), steps, raw.clone(), raw, &points(move |v| f.at('x', v).abs() < 30.0 && v.sin().abs() > 0.1 && v.cos().abs() > 0.1)))
}

fn times_x(p: &Params) -> Result<Built, String> {
    let (use_cos, a, b, c) = (p.i("cos") == 1, p.i("a"), p.i("b"), p.i("c"));
    let bx = num(b) * x();
    let (s, co) = (sin(bx.clone()), cos(bx));
    let ex = e_pow(a);
    let n = a * a + b * b;
    // ∫e^{ax}g dx = e^{ax}·one_/n,  ∫ of that = e^{ax}·two/n²
    let (g, one_, two) = if use_cos {
        (co.clone(), vec![num(a) * co.clone(), num(b) * s.clone()], vec![num(a * a - b * b) * co.clone(), num(2 * a * b) * s.clone()])
    } else {
        (s.clone(), vec![num(a) * s.clone(), num(-b) * co.clone()], vec![num(a * a - b * b) * s.clone(), num(-2 * a * b) * co.clone()])
    };
    let f = num(c) * x() * ex.clone() * g.clone();
    let i1 = rat(1, n) * ex.clone() * add(one_.clone());
    let i2 = rat(1, n * n) * ex.clone() * add(two.clone());
    let raw = add(vec![rat(c, n) * x() * ex.clone() * add(one_.clone()), num(-c) * i2.clone()]);
    // one bracket: the common factor c/n²
    let mut inner: Vec<Expr> = one_.iter().map(|e| num(n) * x() * e.clone()).collect();
    inner.extend(two.iter().map(|e| num(-1) * e.clone()));
    let g0 = inner.iter().map(|e| split_coeff(e).0).filter(|v| *v != qi(0)).fold(0, |g, v| super::reverse::gcd_int(g, *v.numer()));
    let inner = add(inner.into_iter().map(|e| rat(1, g0) * e).collect());
    let fin = rat(c * g0, n * n) * ex.clone() * inner;
    let plain = ex.clone() * g;
    let steps = vec![
        show("同型出現（部分積分を2回して、もとの積分について解く）により", format!("{} = {}", indef_tex(&plain, "x"), with_c(&i1))),
        show("同じ公式をもう一度使うと", format!("{} = {}", indef_tex(&i1, "x"), with_c(&i2))),
        show(format!("${}$ を積分する側、$x$ を微分する側にして部分積分する", tex(&plain)), format!("{} = {} - {}", indef_tex(&(x() * plain.clone()), "x"), tex(&(x() * i1.clone())), indef_tex(&i1, "x"))),
        show("代入すると", with_c(&raw)),
    ];
    Ok(indefinite(f, steps, raw, fin, &points(ALL)))
}

// ---------- hidden derivatives ----------

fn hidden_quotient(p: &Params) -> Result<Built, String> {
    let (kind, c) = (p.i("kind"), p.i("c"));
    let (s, co) = (sin(x()), cos(x()));
    let d0 = add(vec![x() * co.clone(), num(-1) * s.clone()]);
    let d1 = add(vec![x() * s.clone(), co.clone()]);
    let (d, n, w, dd, tail, sg) = if kind == 0 {
        (d0, d1, s.clone(), "-x\\sin x", num(-1) * co.clone() / s.clone(), 1)
    } else {
        (d1, add(vec![s.clone(), num(-1) * x() * co.clone()]), co.clone(), "x\\cos x", s.clone() / co.clone(), -1)
    };
    let f = num(c) * powi(x(), 2) / powi(d.clone(), 2);
    let first = num(sg) * x() / (w.clone() * d.clone());
    let raw = num(c) * add(vec![first.clone(), tail.clone()]);
    let fin = num(c) * n / d.clone();
    let (dt, wt) = (tex(&d), tex(&w));
    let front = if sg > 0 { format!("\\left(\\frac{{1}}{{{dt}}}\\right)'") } else { format!("\\left(-\\frac{{1}}{{{dt}}}\\right)'") };
    let xw = if sg > 0 { "\\frac{x\\sin x}" } else { "\\frac{x\\cos x}" };
    let wd = if kind == 0 { format!("\\left(\\frac{{x}}{{\\sin x}}\\right)'=\\frac{{\\sin x-x\\cos x}}{{\\sin^2x}}=-\\frac{{{dt}}}{{\\sin^2x}}") } else { format!("\\left(\\frac{{x}}{{\\cos x}}\\right)'=\\frac{{\\cos x+x\\sin x}}{{\\cos^2x}}=\\frac{{{dt}}}{{\\cos^2x}}") };
    let steps = vec![
        show(format!("$\\left({dt}\\right)'={dd}$ に注目すると"), format!("{front} = {xw}{{\\left({dt}\\right)^2}}")),
        show(
            format!("被積分関数を $\\frac{{x}}{{{wt}}}$ と {} の積とみて部分積分する。${wd}$ なので、分母の ${dt}$ が約分できる", dm(format!("{xw}{{\\left({dt}\\right)^2}}"))),
            format!("{} = {} + \\int \\frac{{1}}{{{}}}\\,dx", indef_tex(&(powi(x(), 2) / powi(d.clone(), 2)), "x"), tex(&first), tex(&powi(w.clone(), 2))),
        ),
        show("残りの積分をして", with_c(&raw)),
        say(format!("通分して ${}$ を使うと、分母・分子の ${wt}$ が約分できる。", if kind == 0 { "1-\\cos^2x=\\sin^2x" } else { "1-\\sin^2x=\\cos^2x" })),
    ];
    let (d2, w2) = (d, w);
    Ok(indefinite(f, steps, raw, fin, &points(move |v| d2.at('x', v).abs() > 0.1 && w2.at('x', v).abs() > 0.1)))
}

fn hidden_exp_quotient(p: &Params) -> Result<Built, String> {
    let (use_cos, j, c) = (p.i("cos") == 1, p.i("j"), p.i("c"));
    let (g, h, sg) = if use_cos { (cos(x()), sin(x()), -1) } else { (sin(x()), cos(x()), 1) };
    // j - g² = (j-1) + h²
    let top = if j == 1 { powi(h.clone(), 3) } else { h.clone() * add(vec![num(j - 1), powi(h.clone(), 2)]) };
    let f = num(c) * exp(powi(g.clone(), 2)) * top / powi(g.clone(), 2 * j + 1);
    let big = nq(q(-sg * c, 2)) * exp(powi(g.clone(), 2)) / powi(g.clone(), 2 * j);
    let (gt, ht) = (tex(&g), tex(&h));
    let l = lead(sg);
    let front = coef(&nq(q(sg * c, 2)));
    let den = if j == 1 { "u^2".to_string() } else { format!("u^{}", j + 1) };
    let uj = if j == 1 { "u".to_string() } else { format!("u^{j}") };
    let steps = vec![
        show(
            format!("$t={gt}$ とおく（$dt={l}{ht}\\,dx$）。${}=1-t^2$ なので", tex(&powi(h.clone(), 2))),
            format!("{} = {}\\int \\frac{{e^{{t^2}}({j}-t^2)}}{{t^{}}}\\,dt", indef_tex(&f, "x"), cn(sg * c), 2 * j + 1),
        ),
        show("さらに $u=t^2$ とおくと $du=2t\\,dt$", format!("{}\\int \\frac{{e^{{t^2}}({j}-t^2)}}{{t^{}}}\\,dt = {front}\\int \\frac{{e^u({j}-u)}}{{{den}}}\\,du", cn(sg * c), 2 * j + 1)),
        show("商の微分の逆向きの形になっている", format!("\\left(\\frac{{e^u}}{{{uj}}}\\right)' = \\frac{{e^u(u-{j})}}{{{den}}}")),
        show("よって、$u$ と $t$ を戻すと", with_c(&big)),
    ];
    let square = tex(&powi(g.clone(), 2));
    let tj = uj.replace('u', "t");
    let td = den.replace('u', "t");
    let once = vec![
        show(
            format!("$t={square}$ とおく（$dt={}2{}{}\\,dx$）。${}=1-t$ なので", if sg < 0 { "-" } else { "" }, gt, ht, tex(&powi(h.clone(), 2))),
            format!("{} = {front}\\int \\frac{{e^t({j}-t)}}{{{td}}}\\,dt", indef_tex(&f, "x")),
        ),
        show("商の微分の逆向きの形になっている", format!("\\left(\\frac{{e^t}}{{{tj}}}\\right)' = \\frac{{e^t(t-{j})}}{{{td}}}")),
        show("よって、$t$ を戻すと", with_c(&big)),
    ];
    let key = format!("指数の中の式を $t={square}$ とおくと、$\\frac{{e^{{t}}}}{{{tj}}}$ の微分の形が現れる");
    Ok(indefinite(f, steps, big.clone(), big, &points(move |v| g.at('x', v).abs() > 0.3)).alt_with_key(key, once))
}

fn high_power(p: &Params) -> Result<Built, String> {
    let (s, n, c) = (p.i("s"), p.i("n"), p.i("c"));
    let quad = add(vec![powi(x(), 2), num(-s)]);
    let f = num(c) / (powi(x(), n) * quad.clone());
    let m = (n + 1) / 2;
    let sg = |k: i128| if s > 0 || k % 2 == 0 { 1 } else { -1 };
    let mut parts: Vec<Expr> = Vec::new(); // the partial fractions
    let mut powers: Vec<Expr> = Vec::new(); // the integrated powers
    let (raw_logs, log);
    if n % 2 == 1 {
        parts.push(num(sg(m)) * x() / quad.clone());
        for i in 1..=m {
            parts.push(num(-sg(m - i + 1)) * powi(x(), -(2 * i - 1)));
            if i > 1 {
                powers.push(nq(q(c * sg(m - i + 1), 2 * (i - 1))) * powi(x(), -(2 * i - 2)));
            }
        }
        let k = c * sg(m);
        raw_logs = vec![rat(k, 2) * if s > 0 { ln_abs(quad.clone()) } else { ln(quad.clone()) }, num(-k) * ln_abs(x())];
        log = rat(k, 2) * if s > 0 { ln_abs(quad.clone() / powi(x(), 2)) } else { ln(quad.clone() / powi(x(), 2)) };
    } else {
        parts.push(one() / quad.clone());
        for i in 1..=n / 2 {
            parts.push(num(-1) * powi(x(), -2 * i));
            powers.push(nq(q(c, 2 * i - 1)) * powi(x(), -(2 * i - 1)));
        }
        raw_logs = vec![rat(c, 2) * ln_abs(lin(1, -1)), rat(-c, 2) * ln_abs(lin(1, 1))];
        log = rat(c, 2) * ln_abs(lin(1, -1) / lin(1, 1));
    }
    let raw = add(raw_logs.into_iter().chain(powers.clone()).collect());
    let fin = add(std::iter::once(log).chain(powers).collect());
    let split = add(parts);
    let base = one() / (powi(x(), n) * quad.clone());
    let qt = tex(&quad);
    let id = if s > 0 { "1=x^2-(x^2-1)" } else { "1=(x^2+1)-x^2" };
    let steps = vec![
        show(format!("分子を ${id}$ と書いて分けると、$x$ の次数が $2$ 下がる。これを繰り返すと"), format!("{} = {}", tex(&base), tex(&split))),
        if n % 2 == 1 {
            show(format!("$\\frac{{x}}{{{qt}}}=\\frac{{1}}{{2}}\\cdot\\frac{{({qt})'}}{{{qt}}}$ なので、項別に積分すると"), with_c(&raw))
        } else {
            show("$\\frac{1}{x^2-1}=\\frac{1}{2}\\left(\\frac{1}{x-1}-\\frac{1}{x+1}\\right)$ なので、項別に積分すると", with_c(&raw))
        },
    ];
    Ok(indefinite(f, steps, raw, fin, &points(move |v| s < 0 || (v * v - 1.0).abs() > 0.1)))
}

// ---------- definite integrals ----------

fn orthogonal_square(p: &Params) -> Result<Built, String> {
    let (use_cos, n, weighted, half) = (p.i("cos") == 1, p.i("n"), p.i("w") == 1, p.i("half") == 1);
    let g = |k: i128| { let u = num(k) * x(); if use_cos { cos(u) } else { sin(u) } };
    let a = |k: i128| if weighted { k } else { 1 };
    let sum = add((1..=n).map(|k| num(a(k)) * g(k)).collect());
    let f = powi(sum, 2);
    let hi = if half { pi() } else { num(2) * pi() };
    let l = if half { rat(1, 2) * pi() } else { pi() };
    let total: i128 = (1..=n).map(|k| a(k) * a(k)).sum();
    let value = num(total) * l.clone();
    let (ht, lt) = (tex(&hi), tex(&l));
    let name = if use_cos { "\\cos" } else { "\\sin" };
    let op = if use_cos { "+" } else { "-" };
    let squares = (1..=n).map(|k| if a(k) == 1 { "1".to_string() } else { format!("{}^2", a(k)) }).collect::<Vec<_>>().join("+");
    let steps = vec![
        show(
            "展開すると積 $@mx@nx$ の和になる。$m$ と $n$ が異なるとき、積和の公式から".replace('@', &format!("{name} ")),
            format!("\\int_0^{{{ht}}} {name} mx{name} nx\\,dx = \\frac{{1}}{{2}}\\int_0^{{{ht}}} \\left\\{{\\cos(m-n)x{op}\\cos(m+n)x\\right\\}}dx = 0"),
        ),
        show("$m$ と $n$ が等しいとき、次数を下げて", format!("\\int_0^{{{ht}}} {name}^2 nx\\,dx = \\int_0^{{{ht}}} \\frac{{1{op}\\cos 2nx}}{{2}}\\,dx = {lt}")),
        show("よって、残るのは2乗の項だけで", format!("{} = {}\\left({squares}\\right) = {}", integral_tex(&f, &zero(), &hi, "x"), coef(&l), tex(&value))),
    ];
    Ok(definite(f, zero(), hi, value, steps))
}

fn log_rational_square(p: &Params) -> Result<Built, String> {
    let (kind, c) = (p.i("kind"), p.i("c"));
    let quad = add(vec![powi(x(), 2), one()]);
    let l = ln(add(vec![x(), one()]));
    let f = num(c) * if kind == 0 { powi(x(), 2) * l } else { l } / powi(quad, 2);
    let l2 = ln(num(2));
    // A = ∫x²log(x+1)/(x²+1)² = (π/16)(1+log 2) - (3/8)log 2
    let (sg, value1) = if kind == 0 { (1, rat(-3, 8)) } else { (-1, rat(3, 8)) };
    let one_value = add(vec![rat(1, 16) * pi() * l2.clone(), rat(sg, 16) * pi(), value1 * l2.clone()]);
    let value = simp(num(c) * one_value.clone());
    let a = "\\int_0^1 \\frac{x^2\\log(x+1)}{(x^2+1)^2}\\,dx";
    let kk = "\\int_0^1 \\frac{\\log(x+1)}{x^2+1}\\,dx";
    let mut steps = vec![
        show(
            "$\\left(-\\frac{1}{2(x^2+1)}\\right)'=\\frac{x}{(x^2+1)^2}$ を積分する側、$x\\log(x+1)$ を微分する側にして部分積分する",
            format!("{a} = -\\frac{{\\log 2}}{{4}} + \\frac{{1}}{{2}}{kk} + \\frac{{1}}{{2}}\\int_0^1 \\frac{{x}}{{(x+1)(x^2+1)}}\\,dx"),
        ),
        show(
            "右辺の2つの積分を順に $J$、$K$ とおく。どちらも $x=\\frac{1-t}{1+t}$ とおくと $\\frac{dx}{x^2+1}=-\\frac{dt}{t^2+1}$、$x+1=\\frac{2}{1+t}$、$\\frac{x}{x+1}=\\frac{1-t}{2}$ で、区間 $0\\le x\\le 1$ が反転する（$x=\\tan\\theta$ とおいて $\\theta$ を $\\frac{\\pi}{4}-\\theta$ に変えるのと同じ）",
            "J = \\log 2\\int_0^1 \\frac{1}{t^2+1}\\,dt - J, \\quad K = \\frac{1}{2}\\int_0^1 \\frac{1-t}{t^2+1}\\,dt",
        ),
        show("$t=\\tan\\theta$ とおくと $\\int_0^1 \\frac{1}{t^2+1}\\,dt=\\int_0^{\\frac{\\pi}{4}} d\\theta=\\frac{\\pi}{4}$ なので", "J = \\frac{\\pi\\log 2}{8}, \\quad K = \\frac{\\pi}{8}-\\frac{\\log 2}{4}"),
        show("合わせると", format!("{a} = {}", tex(&tidy(&add(vec![rat(1, 16) * pi() * l2.clone(), rat(1, 16) * pi(), rat(-3, 8) * l2.clone()]))))),
    ];
    if kind == 1 {
        steps.insert(0, show("分子を $1=(x^2+1)-x^2$ と書いて分ける", format!("\\int_0^1 \\frac{{\\log(x+1)}}{{(x^2+1)^2}}\\,dx = {kk} - {a}")));
        steps.push(show("これを $J$ から引くと", format!("\\int_0^1 \\frac{{\\log(x+1)}}{{(x^2+1)^2}}\\,dx = {}", tex(&tidy(&one_value)))));
    }
    if c != 1 {
        steps.push(show(format!("${c}$ 倍して"), tex(&tidy(&value))));
    }
    Ok(definite(f, zero(), one(), value, steps))
}

fn cubic_weight(p: &Params) -> Result<Built, String> {
    let (d, c) = (p.i("den"), p.i("c"));
    let c2 = powi(cos(x()), 2);
    let den = if d == 1 { add(vec![one(), c2]) } else { add(vec![num(d * d), num(-1) * c2]) };
    let f = num(c) * add(vec![num(3) * pi(), num(-2) * x()]) * powi(x(), 2) * sin(x()) / den.clone();
    let dt = tex(&den);
    let p3 = powi(pi(), 3);
    let inner = if d == 1 { rat(1, 2) * pi() } else { simp(rat(1, d) * ln(rat(d + 1, d - 1))) };
    let value = nq(q(c, 2)) * p3 * inner.clone();
    let reduced = format!("\\int_0^{{\\pi}} \\frac{{\\sin x}}{{{dt}}}\\,dx");
    let mut steps = vec![
        show(
            "求める積分を $I$ とする。$x=\\pi-t$ とおくと $\\sin x$ と $\\cos^2x$ は変わらない。文字を $x$ に戻すと",
            format!("I = {}\\int_0^{{\\pi}} \\frac{{(\\pi+2x)(\\pi-x)^2\\sin x}}{{{dt}}}\\,dx", cn(c)),
        ),
        show("2つの式の、$x$ の多項式の部分を足すと定数になる", "(3\\pi-2x)x^2+(\\pi+2x)(\\pi-x)^2 = \\pi^3"),
        show("もとの式と足すと", format!("2I = {}\\pi^3{reduced}", cn(c))),
    ];
    if d == 1 {
        steps.push(show("$u=\\cos x$、さらに $u=\\tan\\theta$ とおくと", format!("{reduced} = \\int_{{-1}}^1 \\frac{{1}}{{1+u^2}}\\,du = \\int_{{-\\frac{{\\pi}}{{4}}}}^{{\\frac{{\\pi}}{{4}}}} d\\theta = \\frac{{\\pi}}{{2}}")));
    } else {
        let h = tex(&rat(1, 2 * d));
        steps.push(show("$u=\\cos x$ とおいて部分分数に分けると", format!("{reduced} = \\int_{{-1}}^1 \\frac{{1}}{{{}-u^2}}\\,du = {h}\\int_{{-1}}^1 \\left(\\frac{{1}}{{{d}+u}}+\\frac{{1}}{{{d}-u}}\\right)du = {}", d * d, tex(&inner))));
    }
    steps.push(show("よって", format!("I = {}", tex(&tidy(&value)))));
    Ok(definite(f, zero(), pi(), value, steps))
}

fn half_sine_root(p: &Params) -> Result<Built, String> {
    let (use_cos, c) = (p.i("cos") == 1, p.i("c"));
    let h = rat(1, 2) * x();
    let (s, co) = (sin(h.clone()), cos(h));
    let (g, o) = if use_cos { (co, s) } else { (s, co) };
    let f = num(c) * g * sqrt(sin(x()));
    let value = nq(q(c, 2)) * pi();
    let gt = |e: &Expr| tex(&(num(c) * e.clone() * sqrt(sin(x()))));
    let steps = vec![
        show("求める積分を $I$ とする。$x=\\pi-t$ とおくと $\\sin x$ は変わらず、$\\sin\\frac{x}{2}$ と $\\cos\\frac{x}{2}$ が入れ替わる。文字を $x$ に戻すと", format!("I = \\int_0^{{\\pi}} {}\\,dx", gt(&o))),
        show("もとの式と足すと", format!("2I = {}\\int_0^{{\\pi}} \\left(\\sin\\frac{{x}}{{2}}+\\cos\\frac{{x}}{{2}}\\right)\\sqrt{{\\sin x}}\\,dx", cn(c))),
        show(
            "$u=\\sin\\frac{x}{2}-\\cos\\frac{x}{2}$ とおくと $du=\\frac{1}{2}\\left(\\cos\\frac{x}{2}+\\sin\\frac{x}{2}\\right)dx$、$u^2=1-\\sin x$、$u$ は $-1$ から $1$ まで",
            format!("2I = {}\\int_{{-1}}^1 \\sqrt{{1-u^2}}\\,du", 2 * c),
        ),
        show("$u=\\sin\\theta$ とおくと", "\\int_{-1}^1 \\sqrt{1-u^2}\\,du = \\int_{-\\frac{\\pi}{2}}^{\\frac{\\pi}{2}} \\cos^2\\theta\\,d\\theta = \\frac{\\pi}{2}"),
        show("よって", format!("I = {}", tex(&value))),
    ];
    Ok(definite(f, zero(), pi(), value, steps))
}

fn sum_to_one_root(p: &Params) -> Result<Built, String> {
    let (n, k, c) = (p.i("n"), p.i("k"), p.i("c"));
    let ek = e_pow(k);
    let g = powi(sin(x()), 2 * n) * sqrt(add(vec![one(), cos(x())]));
    let f = num(c) * g.clone() / add(vec![one(), ek.clone()]);
    let s2 = sqrt(num(2));
    let front = 2 * 4i128.pow(n as u32);
    let value = nq(if n == 0 { qi(front * c) } else { q(2 * front * c, 15) }) * s2.clone();
    let (gt, et) = (tex(&g), tex(&ek));
    let mut steps = vec![show(
        format!("求める積分を $I$ とする。$x=-t$ とおくと、$1+{et}$ 以外は偶関数なので変わらない。$\\frac{{1}}{{1+{et}}}+\\frac{{1}}{{1+{}}}=1$ なので、2つの式を足すと", tex(&e_pow(-k))),
        format!("2I = {}\\int_{{-\\pi}}^{{\\pi}} {gt}\\,dx = {}\\int_0^{{\\pi}} {gt}\\,dx", cn(c), 2 * c),
    )];
    if n == 0 {
        steps.push(show(
            "$0\\le x\\le\\pi$ では $\\sqrt{1+\\cos x}=\\sqrt{2}\\cos\\frac{x}{2}$ なので",
            format!("I = {r}\\int_0^{{\\pi}} \\cos\\frac{{x}}{{2}}\\,dx = {r}\\left[2\\sin\\frac{{x}}{{2}}\\right]_0^{{\\pi}} = {}", tex(&value), r = tex(&(num(c) * s2))),
        ));
    } else {
        steps.push(show(
            "$0\\le x\\le\\pi$ では $\\sqrt{1+\\cos x}=\\sqrt{2}\\cos\\frac{x}{2}$、$\\sin x=2\\sin\\frac{x}{2}\\cos\\frac{x}{2}$ なので",
            format!("I = {}\\int_0^{{\\pi}} \\sin^2\\frac{{x}}{{2}}\\cos^3\\frac{{x}}{{2}}\\,dx", tex(&(num(4 * c) * s2.clone()))),
        ));
        let lead = tex(&(num(front * c) * s2));
        steps.push(show(
            "$s=\\sin\\frac{x}{2}$ とおくと $ds=\\frac{1}{2}\\cos\\frac{x}{2}\\,dx$",
            format!("I = {lead}\\int_0^1 \\left(s^2-s^4\\right)ds = {lead}\\left(\\frac{{1}}{{3}}-\\frac{{1}}{{5}}\\right) = {}", tex(&value)),
        ));
    }
    Ok(definite(f, num(-1) * pi(), pi(), value, steps))
}

fn root_quotient(p: &Params) -> Result<Built, String> {
    // x = a + l sin²θ
    let (a, l, iv) = (p.i("a"), p.i("l"), p.i("iv"));
    let (k0, k1) = angles(iv);
    let end = |k: i128| simp(add(vec![num(a), num(l) * powi(sin(pik(k)), 2)]));
    let (lo, hi) = (end(k0), end(k1));
    let b = a + l;
    let up = lin(1, -a);
    let down = add(vec![num(b), num(-1) * x()]);
    let f = sqrt(up.clone()) / sqrt(down.clone());
    let big = |k: i128| add(vec![num(l) * pik(k), rat(-l, 2) * sin(pik(2 * k))]);
    let value = simp(big(k1) - big(k0));
    let (ut, dt) = (tex(&up), tex(&down));
    let range = format!("_{{{}}}^{{{}}}", tex(&pik(k0)), tex(&pik(k1)));
    let steps = vec![
        show(
            format!("$x={}{}\\sin^2\\theta\\ \\left(0\\le\\theta<\\frac{{\\pi}}{{2}}\\right)$ とおくと ${ut}={}\\sin^2\\theta$、${dt}={}\\cos^2\\theta$、$dx={}\\sin\\theta\\cos\\theta\\,d\\theta$、{}", if a == 0 { String::new() } else { format!("{a}+") }, cn(l), cn(l), cn(l), 2 * l, theta_range(k0, k1)),
            format!("{} = {}\\int{range} \\frac{{\\sin\\theta}}{{\\cos\\theta}}\\cdot\\sin\\theta\\cos\\theta\\,d\\theta = {}\\int{range} \\sin^2\\theta\\,d\\theta", int(&lo, &hi, &format!("\\sqrt{{\\frac{{{ut}}}{{{dt}}}}}"), "x"), 2 * l, 2 * l),
        ),
        show("次数を下げて積分すると", format!("{}\\int{range} \\left(1-\\cos 2\\theta\\right)d\\theta = {}\\left[\\theta-\\frac{{\\sin 2\\theta}}{{2}}\\right]{range} = {}", cn(l), cn(l), tex(&value))),
    ];
    Ok(definite(f, lo, hi, value, steps).shown(&format!("\\sqrt{{\\frac{{{ut}}}{{{dt}}}}}")))
}

/// end points (a, b) as (numerator, denominator, is it a multiple of π)
const PAIRS: [((i128, i128), (i128, i128), bool); 7] = [
    ((1, 1), (2, 1), false),
    ((1, 1), (3, 1), false),
    ((2, 1), (3, 1), false),
    ((1, 6), (1, 3), true),
    ((1, 4), (1, 2), true),
    ((1, 2), (1, 1), true),
    ((1, 3), (2, 3), true),
];
fn difference_cos(p: &Params) -> Result<Built, String> {
    let ((an, ad), (bn, bd), with_pi) = PAIRS[p.i("code") as usize];
    let c = p.i("c");
    let end = |n: i128, d: i128| if with_pi { rat(n, d) * pi() } else { rat(n, d) };
    let (a, b) = (end(an, ad), end(bn, bd));
    let ab = a.clone() * b.clone();
    let u = add(vec![x(), num(-1) * ab.clone() / x()]);
    let f = num(c) * cos(u.clone());
    let len = simp(b.clone() - a.clone());
    let value = simp(num(c) * sin(len.clone()));
    let (at, bt, ut) = (tex(&a), tex(&b), tex(&u));
    let xt = tex(&(ab.clone() / t()));
    let lt = tex(&len);
    let ratio = tex(&(ab.clone() / powi(x(), 2)));
    let first = integral_tex(&f, &a, &b, "x");
    let steps = vec![
        show(
            format!("求める積分を $I$ とする。$x={xt}$ とおくと区間の端が入れ替わり、${ut}=-\\left(t-{xt}\\right)$ なので、余弦の値は変わらない。文字を $x$ に戻すと"),
            format!("I = {first} = {}\\int_{{{at}}}^{{{bt}}} {ratio}\\cos\\left({ut}\\right)dx", cn(c)),
        ),
        show(
            format!("2つの式を足すと、$\\left({ut}\\right)'=1+{ratio}$ なので"),
            format!("2I = {}\\int_{{{at}}}^{{{bt}}} \\left(1+{ratio}\\right)\\cos\\left({ut}\\right)dx = {}\\left[\\sin\\left({ut}\\right)\\right]_{{{at}}}^{{{bt}}}", cn(c), cn(c)),
        ),
        show(format!("括弧の中の値は、上端で ${lt}$、下端で ${}$ なので", tex(&simp(num(-1) * len.clone()))), format!("2I = {}{} \\quad\\text{{より}}\\quad I = {}", 2 * c, tex(&fun_sin(&len)), tex(&value))),
    ];
    Ok(definite(f, a, b, value, steps))
}
/// sin(len) without evaluating it at a multiple of π
fn fun_sin(len: &Expr) -> Expr {
    Expr::F(Fun::Sin, Box::new(len.clone()))
}

fn difference_square(p: &Params) -> Result<Built, String> {
    let (a, d, c) = (p.i("a"), p.i("d"), p.i("c"));
    let b = a + d;
    let ab = a * b;
    let u = add(vec![x(), num(-ab) / x()]);
    let f = num(c) / add(vec![powi(u.clone(), 2), num(d * d)]);
    let value = rat(c, 4 * d) * pi();
    let ut = tex(&u);
    let den = format!("\\left({ut}\\right)^2+{}", d * d);
    let (at, bt) = (a, b);
    let steps = vec![
        show(
            format!("求める積分を $I$ とする。$x=\\frac{{{ab}}}{{t}}$ とおくと区間の端が入れ替わり、$x-\\frac{{{ab}}}{{x}}=-\\left(t-\\frac{{{ab}}}{{t}}\\right)$ なので、分母は変わらない。文字を $x$ に戻すと"),
            format!("I = {}\\int_{{{at}}}^{{{bt}}} \\frac{{{ab}}}{{x^2}}\\cdot\\frac{{1}}{{{den}}}\\,dx", cn(c)),
        ),
        show(
            format!("もとの式と足し、$u={ut}$ とおくと $du=\\left(1+\\frac{{{ab}}}{{x^2}}\\right)dx$、$u$ は ${}$ から ${d}$ まで", -d),
            format!("2I = {}\\int_{{{}}}^{{{d}}} \\frac{{1}}{{u^2+{}}}\\,du", cn(c), -d, d * d),
        ),
        show(format!("$u={}\\tan\\theta$ とおくと", cn(d)), format!("2I = {}\\int_{{-\\frac{{\\pi}}{{4}}}}^{{\\frac{{\\pi}}{{4}}}} d\\theta = {}", coef(&rat(c, d)), tex(&(rat(c, 2 * d) * pi())))),
        show("よって", format!("I = {}", tex(&value))),
    ];
    Ok(definite(f, num(a), num(b), value, steps))
}

fn one_plus_trig(p: &Params) -> Result<Built, String> {
    let (use_cos, n) = (p.i("cos") == 1, p.i("n"));
    let g = if use_cos { cos(x()) } else { sin(x()) };
    let f = powi(add(vec![one(), g]), n);
    let (lo, hi) = if use_cos { (zero(), pi()) } else { (rat(-1, 2) * pi(), rat(1, 2) * pi()) };
    let k = 2i128.pow(n as u32 + 1);
    let value = simp(num(k) * wallis(n));
    let two = 2 * n;
    let start = if use_cos {
        "$1+\\cos x=2\\cos^2\\frac{x}{2}$ なので、$\\theta=\\frac{x}{2}$ とおくと"
    } else {
        "$1+\\sin x=1+\\cos\\left(\\frac{\\pi}{2}-x\\right)=2\\cos^2\\left(\\frac{\\pi}{4}-\\frac{x}{2}\\right)$ なので、$\\theta=\\frac{\\pi}{4}-\\frac{x}{2}$ とおくと"
    };
    let steps = vec![
        show(start, format!("{} = {k}\\int_0^{{\\frac{{\\pi}}{{2}}}} \\cos^{{{two}}}\\theta\\,d\\theta", integral_tex(&f, &lo, &hi, "x"))),
        show("$C_m=\\int_0^{\\frac{\\pi}{2}} \\cos^m\\theta\\,d\\theta$ とおき、$\\cos^m\\theta=\\cos^{m-1}\\theta(\\sin\\theta)'$ とみて部分積分すると", "C_m = (m-1)(C_{m-2}-C_m) \\quad\\text{より}\\quad C_m = \\frac{m-1}{m}C_{m-2}"),
        show("$C_0=\\frac{\\pi}{2}$ なので", format!("C_{{{two}}} = {} = {}", wallis_product(n), tex(&wallis(n)))),
        show("よって", format!("{k}\\cdot {} = {}", tex(&wallis(n)), tex(&value))),
    ];
    // for n = 2, 3 the expansion leaves only the constant and the square
    let (name, why, ends) = if use_cos {
        ("\\cos", "のグラフは点 $\\left(\\frac{\\pi}{2},\\ 0\\right)$ について対称なので", "_{0}^{\\pi}")
    } else {
        ("\\sin", "は奇関数なので", "_{-\\frac{\\pi}{2}}^{\\frac{\\pi}{2}}")
    };
    let odd = if n == 2 { format!("${name} x$ ") } else { format!("${name} x$ と ${name}^{{3}}x$ ") };
    let sign = if use_cos { "+" } else { "-" };
    let expanded = match n {
        2 => Some((format!("1+2{name} x+{name}^{{2}}x"), "", format!("\\pi+\\frac{{\\pi}}{{2}}"))),
        3 => Some((format!("1+3{name} x+3{name}^{{2}}x+{name}^{{3}}x"), "3", format!("\\pi+\\frac{{3\\pi}}{{2}}"))),
        _ => None,
    };
    let short = expanded.map_or(vec![], |(terms, c, sum)| {
        vec![
            show("展開すると", format!("{} = {terms}", tex(&f))),
            show(format!("{odd}{why}、その積分は $0$ になり"), format!("{} = \\int{ends} (1+{c}{name}^{{2}}x) \\, dx", integral_tex(&f, &lo, &hi, "x"))),
            show(format!("${name}^{{2}}x=\\frac{{1{sign}\\cos 2x}}{{2}}$ より"), format!("\\int{ends} {name}^{{2}}x \\, dx = \\frac{{\\pi}}{{2}}")),
            show("よって", format!("{} = {sum} = {}", integral_tex(&f, &lo, &hi, "x"), tex(&value))),
        ]
    });
    Ok(definite(f, lo, hi, value, steps).alt_with_key("指数が小さいので展開し、対称性で奇数乗の項を消す", short))
}

fn power_root(p: &Params) -> Result<Built, String> {
    // x^{mn}√(x^{m-2}-x^{2m-2}) = x^{mn+m/2-1}√(1-x^m), x^{m/2} = sin θ
    let (m, n) = (p.i("m"), p.i("n"));
    let r = sqrt(add(vec![powi(x(), m - 2), num(-1) * powi(x(), 2 * m - 2)]));
    let f = powi(x(), m * n) * r.clone();
    let value = simp(rat(2, m) * rat(1, 2 * n + 2) * wallis(n));
    let half = pow(x(), q(m, 2));
    let low = pow(x(), q(m - 2, 2));
    let (ht, lt) = (tex(&half), tex(&low));
    let two = 2 * n;
    let steps = vec![
        show("根号の中から外に出せる因数をくくり出す", format!("{} = {lt}\\sqrt{{1-x^{m}}}", tex(&r))),
        show(
            format!("${ht}=\\sin\\theta$ とおくと ${}{lt}\\,dx=\\cos\\theta\\,d\\theta$、$x^{m}=\\sin^2\\theta$、$\\theta$ は $0$ から $\\frac{{\\pi}}{{2}}$ まで", tex(&rat(m, 2))),
            format!("{} = {}\\int_0^{{\\frac{{\\pi}}{{2}}}} \\sin^{{{two}}}\\theta\\cos^2\\theta\\,d\\theta", integral_tex(&f, &zero(), &one(), "x"), coef(&rat(2, m))),
        ),
        show("$S_k=\\int_0^{\\frac{\\pi}{2}} \\sin^k\\theta\\,d\\theta$ とおく。$\\cos^2\\theta=1-\\sin^2\\theta$ と、部分積分から出る漸化式 $S_k=\\frac{k-1}{k}S_{k-2}$ を使うと", format!("\\int_0^{{\\frac{{\\pi}}{{2}}}} \\sin^{{{two}}}\\theta\\cos^2\\theta\\,d\\theta = S_{{{two}}}-S_{{{}}} = \\frac{{1}}{{{}}}S_{{{two}}}", two + 2, two + 2)),
        show(format!("$S_{{{two}}}={}={}$ なので", wallis_product(n), tex(&wallis(n))), format!("{}\\cdot\\frac{{1}}{{{}}}\\cdot {} = {}", tex(&rat(2, m)), two + 2, tex(&wallis(n)), tex(&value))),
    ];
    Ok(definite(f, zero(), one(), value, steps))
}
