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
        def("partial_fraction_linear", "linear_numerator", || grid(&[("r", range(-2, 3)), ("s", range(-3, 2)), ("a", vec![1, 2]), ("b", range(-5, 5))]).into_iter().filter(|p| p.i("r") > p.i("s") && p.i("a") * p.i("r") + p.i("b") != 0 && p.i("a") * p.i("s") + p.i("b") != 0).collect(), || params(&[("r", 1), ("s", -2), ("a", 1), ("b", 5)]), linear_numerator),
        def("partial_fraction_linear", "definite", || grid(&[("k", vec![1, 2]), ("dl", vec![1, 2]), ("w", vec![1, 2])]), || params(&[("k", 1), ("dl", 1), ("w", 1)]), pf_definite),
        def("partial_fraction_linear", "three_factors", || grid(&[("r", range(-2, 2)), ("s", range(-2, 2)), ("u", range(-2, 2)), ("c", vec![1, 2])]).into_iter().filter(|p| p.i("r") < p.i("s") && p.i("s") < p.i("u") && [p.i("r"), p.i("s"), p.i("u")].contains(&0)).collect(), || params(&[("r", -1), ("s", 0), ("u", 1), ("c", 1)]), three_factors),
        def("partial_fraction_linear", "division_then_fraction", || grid(&[("r", range(-1, 3)), ("s", range(-1, 3)), ("e", vec![0, 1, -1])]).into_iter().filter(|p| p.i("r") < p.i("s")).collect(), || params(&[("r", 1), ("s", 2), ("e", 0)]), division_then_fraction),
        def("partial_fraction_repeated", "squared_linear", || grid(&[("r", range(-2, 2)), ("s", range(-2, 2)), ("c", vec![1, 2])]).into_iter().filter(|p| p.i("r") != p.i("s")).collect(), || params(&[("r", 0), ("s", 1), ("c", 1)]), squared_linear),
        def("partial_fraction_repeated", "definite_repeated", || grid(&[("k", vec![1, 2]), ("l", vec![1, 2]), ("w", vec![1, 2])]), || params(&[("k", 1), ("l", 1), ("w", 1)]), definite_repeated),
        def("rational_quadratic_factor", "linear_quadratic", || grid(&[("r", vec![1, 2, 3]), ("a", vec![1, 2]), ("k", vec![1, 2])]), || params(&[("r", 1), ("a", 1), ("k", 1)]), linear_quadratic),
        def("rational_quadratic_factor", "cubic_sum", || grid(&[("k", vec![1, 2]), ("u", vec![1, 2]), ("c", vec![1, 3])]), || params(&[("k", 1), ("u", 1), ("c", 1)]), cubic_sum),
        def("rational_quadratic_factor", "quartic", || grid(&[("kind", vec![0, 1]), ("c", vec![1, 2])]), || params(&[("kind", 0), ("c", 1)]), quartic),
        def("complete_square_tangent", "monic_definite", || grid(&[("p", range(-2, 2)), ("q", vec![1, 2, 3]), ("span", vec![0, 1, 2]), ("c", vec![1, 2])]), || params(&[("p", 1), ("q", 1), ("span", 2), ("c", 1)]), monic_definite),
        def("complete_square_tangent", "nonmonic_definite", || grid(&[("m", vec![2, 3]), ("n", vec![-1, 1, 2]), ("q", vec![1, 2]), ("span", vec![0, 1, 2])]), || params(&[("m", 2), ("n", 1), ("q", 1), ("span", 2)]), nonmonic_definite),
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
/// (quotient, remainder) of a / b, ascending coefficients.
fn divide(a: &[Q], b: &[Q]) -> (Vec<Q>, Vec<Q>) {
    let mut r = a.to_vec();
    let db = b.len() - 1;
    if r.len() <= db {
        return (vec![qi(0)], r);
    }
    let mut quo = vec![qi(0); r.len() - db];
    for i in (0..quo.len()).rev() {
        let coef = r[i + db] / b[db];
        quo[i] = coef;
        for j in 0..=db {
            r[i + j] -= coef * b[j];
        }
    }
    r.truncate(db);
    (quo, r)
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

fn linear_numerator(p: &Params) -> Result<Built, String> {
    let (r, s, a, b) = (p.i("r"), p.i("s"), p.i("a"), p.i("b"));
    let den = poly_expr(&from_roots(&[r, s]));
    let f = lin(a, b) / den;
    let coefs = coverup(&[qi(b), qi(a)], &[r, s]);
    let lead = vec![show("分母を因数分解する", format!("{} = {}", tex(&f), tex(&(lin(a, b) / factors_tex(&[r, s])))))];
    Ok(pf_built(f, &[r, s], &coefs, None, lead))
}

fn pf_definite(p: &Params) -> Result<Built, String> {
    let (k, dl, w) = (p.i("k"), p.i("dl"), p.i("w"));
    let (lo, hi) = (k + dl, k + dl + w);
    let f = recip(add(vec![powi(x(), 2), num(-k * k)]));
    let big = nq(q(1, 2 * k)) * add(vec![ln(lin(1, -k)), -ln(lin(1, k))]);
    let (bracket, value) = eval_bracket(&big, 'x', &num(lo), &num(hi));
    let steps = vec![
        show("部分分数に分ける", format!("{} = \\frac{{1}}{{{}}}\\left(\\frac{{1}}{{x-{k}}}-\\frac{{1}}{{x+{k}}}\\right)", tex(&f), 2 * k)),
        show(format!("区間では $x>{k}$ なので絶対値は不要"), format!("{} = {} = {}", integral_tex(&f, &num(lo), &num(hi), "x"), bracket, tex(&tidy(&value)))),
    ];
    Ok(definite(f, num(lo), num(hi), value, steps))
}

fn three_factors(p: &Params) -> Result<Built, String> {
    let (r, s, u, c) = (p.i("r"), p.i("s"), p.i("u"), p.i("c"));
    let mut roots = vec![r, s, u];
    roots.sort_by_key(|v| if *v == 0 { (0, 0) } else { (1, -v) });
    let f = num(c) / factors_tex(&roots);
    let coefs = coverup(&[qi(c)], &roots);
    Ok(pf_built(f, &roots, &coefs, None, vec![]))
}

fn division_then_fraction(p: &Params) -> Result<Built, String> {
    let (r, s, e) = (p.i("r"), p.i("s"), p.i("e"));
    let den = from_roots(&[r, s]);
    let numer = vec![qi(e), qi(0), qi(0), qi(1)];
    let (quo, rem) = divide(&numer, &den);
    let coefs = coverup(&rem, &[r, s]);
    if coefs.iter().any(|a| *a == qi(0)) {
        return Err("除外".into());
    }
    let f = poly_expr(&numer) / poly_expr(&den);
    let lead = vec![show("分子を分母で割る", format!("{} = {} + {}", tex(&f), tex(&poly_expr(&quo)), tex(&(poly_expr(&rem) / factors_tex(&[r, s])))))];
    Ok(pf_built(f, &[r, s], &coefs, Some(poly_expr(&quo)), lead))
}

fn squared_linear(p: &Params) -> Result<Built, String> {
    let (r, s, c) = (p.i("r"), p.i("s"), p.i("c"));
    let f = num(c) / (lin(1, -r) * powi(lin(1, -s), 2));
    let a = q(c, (r - s) * (r - s));
    let cc = q(c, s - r);
    let decomposition = add(vec![nq(a) / lin(1, -r), nq(-a) / lin(1, -s), nq(cc) / powi(lin(1, -s), 2)]);
    let raw = add(vec![nq(a) * ln_abs(lin(1, -r)), nq(-a) * ln_abs(lin(1, -s)), nq(-cc) / lin(1, -s)]);
    let fin = add(vec![merge_logs(&[(a, lin(1, -r)), (-a, lin(1, -s))]), nq(-cc) / lin(1, -s)]);
    let steps = vec![
        show("2乗の因数には $\\frac{B}{x-s}+\\frac{C}{(x-s)^2}$ の2つを用意して部分分数に分ける", format!("{} = {}", tex(&f), tex(&decomposition))),
        show("項ごとに積分すると", format!("{} + C", tex(&raw))),
        say("log をまとめる。"),
    ];
    Ok(indefinite(f, steps, raw, fin, &points(away(&[r, s]))))
}

fn definite_repeated(p: &Params) -> Result<Built, String> {
    let (k, l, w) = (p.i("k"), p.i("l"), p.i("w"));
    let (lo, hi) = (num(l), num(l + w));
    let f = recip(powi(x(), 2) * lin(1, k));
    let (a, c) = (q(1, k * k), q(1, k));
    let decomposition = add(vec![nq(a) / lin(1, k), nq(-a) / x(), nq(c) / powi(x(), 2)]);
    let big = add(vec![nq(a) * ln(lin(1, k)), nq(-a) * ln(x()), nq(-c) / x()]);
    let (bracket, value) = eval_bracket(&big, 'x', &lo, &hi);
    let steps = vec![
        show("部分分数に分ける", format!("{} = {}", tex(&f), tex(&decomposition))),
        show("区間では $x>0$ なので絶対値は不要", format!("{} = {} = {}", integral_tex(&f, &lo, &hi, "x"), bracket, tex(&tidy(&value)))),
    ];
    Ok(definite(f, lo, hi, value, steps))
}

fn linear_quadratic(p: &Params) -> Result<Built, String> {
    let (r, a, k) = (p.i("r"), p.i("a"), p.i("k"));
    let c = k * (r * r + a * a);
    let hi = num(a);
    let f = num(c) / (lin(1, r) * add(vec![powi(x(), 2), num(a * a)]));
    let aa = qi(k);
    let (b, d) = (-aa, aa * qi(r));
    let decomposition = add(vec![nq(aa) / lin(1, r), add(vec![nq(b) * x(), nq(d)]) / add(vec![powi(x(), 2), num(a * a)])]);
    let log_part = add(vec![nq(aa) * ln(lin(1, r)), nq(b / qi(2)) * ln(add(vec![powi(x(), 2), num(a * a)]))]);
    let (bracket, logs) = eval_bracket(&log_part, 'x', &zero(), &hi);
    let value = expand(&add(vec![logs.clone(), nq(d / qi(a)) * pik(3)]));
    let steps = vec![
        show("部分分数に分ける", format!("{} = {}", tex(&f), tex(&decomposition))),
        show("log になる項を積分する", format!("{} = {}", bracket, tex(&tidy(&logs)))),
        show(format!("$\\frac{{1}}{{x^2+{}}}$ の項は $x={a}\\tan\\theta$ と置いて $\\theta$ は $0$ から $\\frac{{\\pi}}{{4}}$ まで", a * a), tex(&(nq(d / qi(a)) * pik(3)))),
        show("合わせると", tex(&tidy(&value))),
    ];
    Ok(definite(f, zero(), hi, value, steps))
}

fn cubic_sum(p: &Params) -> Result<Built, String> {
    let (k, u, c) = (p.i("k"), p.i("u"), p.i("c"));
    let hi = num(k * u);
    let f = num(c) / add(vec![powi(x(), 3), num(k * k * k)]);
    // 1/(x³+k³) = 1/(3k²)·{1/(x+k) − ½(2x−k)/(x²−kx+k²) + (3k/2)/(x²−kx+k²)}
    let quad = poly(&[(qi(1), 2), (qi(-k), 1), (qi(k * k), 0)]);
    let (log_part, theta_hi) = if u == 1 { (ln(num(2)), 2) } else { (rat(1, 2) * ln(num(3)), 4) };
    // ∫_0^{ku} dx/(x²−kx+k²) = 2/(√3 k)·(θ_hi + π/6)
    let tan_part = expand(&(nq(q(2, k)) / sqrt(num(3)) * pik(theta_hi + 2)));
    let value = expand(&(nq(q(c, 3 * k * k)) * add(vec![log_part.clone(), nq(q(3 * k, 2)) * tan_part.clone()])));
    let quad_t = tex(&quad);
    let half_k = tex(&rat(k, 2));
    let steps = vec![
        show(
            format!("$x^3+{}=(x+{k})({quad_t})$ と因数分解して部分分数に分ける", k * k * k),
            format!("\\frac{{1}}{{x^3+{}}} = \\frac{{1}}{{{}}}\\left(\\frac{{1}}{{x+{k}}} - \\frac{{x-{}}}{{{quad_t}}}\\right)", k * k * k, 3 * k * k, 2 * k),
        ),
        show(
            format!("後ろの項の分子を、分母の導関数 ${}$ の定数倍と定数に分ける", tex(&lin(2, -k))),
            format!("\\frac{{x-{}}}{{{quad_t}}} = \\frac{{1}}{{2}}\\cdot\\frac{{{}}}{{{quad_t}}} - \\frac{{{}}}{{{quad_t}}}", 2 * k, tex(&lin(2, -k)), tex(&rat(3 * k, 2))),
        ),
        show(
            "log になる項を積分する",
            format!("\\left[\\log(x+{k}) - \\frac{{1}}{{2}}\\log\\left({quad_t}\\right)\\right]_0^{{{}}} = {}", tex(&hi), tex(&tidy(&log_part))),
        ),
        show(
            format!("${quad_t}=\\left(x-{half_k}\\right)^2+{}$ と平方完成し、$x-{half_k}={}\\tan\\theta$ とおくと、$\\theta$ は $-\\frac{{\\pi}}{{6}}$ から ${}$ まで", tex(&rat(3 * k * k, 4)), tex(&(nq(q(k, 2)) * sqrt(num(3)))), tex(&pik(theta_hi))),
            format!("\\int_0^{{{}}} \\frac{{dx}}{{{quad_t}}} = {}\\int_{{-\\frac{{\\pi}}{{6}}}}^{{{}}} d\\theta = {}", tex(&hi), tex(&(nq(q(2, k)) / sqrt(num(3)))), tex(&pik(theta_hi)), tex(&tan_part)),
        ),
        show(
            "まとめると",
            {
                let inner = format!("{} + {}\\cdot {}", tex(&tidy(&log_part)), tex(&rat(3 * k, 2)), tex(&tan_part));
                let m = q(c, 3 * k * k);
                let scaled = if m == qi(1) { inner } else { format!("{}\\left({inner}\\right)", tex(&nq(m))) };
                format!("{} = {scaled} = {}", integral_tex(&f, &zero(), &hi, "x"), tex(&tidy(&value)))
            },
        ),
    ];
    Ok(definite(f, zero(), hi.clone(), value, steps).claim(Claim::Def { f: one() / quad, v: 'x', a: zero(), b: hi, value: tan_part }))
}

fn quartic(p: &Params) -> Result<Built, String> {
    let (kind, c) = (p.i("kind"), p.i("c"));
    let s = if kind == 0 { 1 } else { -1 };
    let f = if kind == 0 { num(c) / add(vec![powi(x(), 4), one()]) } else { num(c) * powi(x(), 2) / add(vec![powi(x(), 4), one()]) };
    let value = expand(&(nq(q(c, 4)) / sqrt(num(2)) * add(vec![pi(), num(2 * s) * ln(add(vec![one(), sqrt(num(2))]))])));
    let x4 = add(vec![powi(x(), 4), one()]);
    // S = ∫(1+x²)/(x⁴+1), D = ∫(1−x²)/(x⁴+1) on [0, 1]
    let big_s = expand(&(rat(1, 4) * sqrt(num(2)) * pi()));
    let big_d = expand(&(rat(1, 2) * sqrt(num(2)) * ln(add(vec![one(), sqrt(num(2))]))));
    let (name, combine) = if kind == 0 { ("\\frac{1}{x^4+1}", "\\frac{S+D}{2}") } else { ("\\frac{x^2}{x^4+1}", "\\frac{S-D}{2}") };
    let cc = if c == 1 { String::new() } else { format!("{c}\\cdot") };
    let steps = vec![
        say("$x^4+1=(x^2+1)^2-2x^2=(x^2+\\sqrt{2}x+1)(x^2-\\sqrt{2}x+1)$ と因数分解する。"),
        show(
            "$S=\\int_0^1\\frac{1+x^2}{x^4+1}\\,dx$、$D=\\int_0^1\\frac{1-x^2}{x^4+1}\\,dx$ とおくと、通分して確かめられるように",
            "\\frac{1+x^2}{x^4+1} = \\frac{1}{2}\\left(\\frac{1}{x^2+\\sqrt{2}x+1}+\\frac{1}{x^2-\\sqrt{2}x+1}\\right),\\quad \\frac{1-x^2}{x^4+1} = \\frac{1}{2\\sqrt{2}}\\left(\\frac{2x+\\sqrt{2}}{x^2+\\sqrt{2}x+1}-\\frac{2x-\\sqrt{2}}{x^2-\\sqrt{2}x+1}\\right)".to_string(),
        ),
        show(
            "$D$ は分子が分母の導関数なので log になる",
            format!("D = \\frac{{1}}{{2\\sqrt{{2}}}}\\left[\\log\\frac{{x^2+\\sqrt{{2}}x+1}}{{x^2-\\sqrt{{2}}x+1}}\\right]_0^1 = \\frac{{1}}{{2\\sqrt{{2}}}}\\log\\frac{{2+\\sqrt{{2}}}}{{2-\\sqrt{{2}}}} = \\frac{{1}}{{2\\sqrt{{2}}}}\\log\\left\\{{\\left(1+\\sqrt{{2}}\\right)^2\\right\\}} = \\frac{{1}}{{2\\sqrt{{2}}}}\\cdot 2\\log\\left(1+\\sqrt{{2}}\\right) = {}", tex(&big_d)),
        ),
        show(
            "$S$ は $x^2\\pm\\sqrt{2}x+1=\\left(x\\pm\\frac{\\sqrt{2}}{2}\\right)^2+\\frac{1}{2}$ と平方完成し、$x\\pm\\frac{\\sqrt{2}}{2}=\\frac{\\sqrt{2}}{2}\\tan\\theta$ とおく。$\\tan\\frac{\\pi}{8}=\\sqrt{2}-1$、$\\tan\\frac{3\\pi}{8}=\\sqrt{2}+1$（半角の公式）から、$\\theta$ はそれぞれ $\\frac{\\pi}{4}$ から $\\frac{3\\pi}{8}$、$-\\frac{\\pi}{4}$ から $\\frac{\\pi}{8}$ まで",
            format!("S = \\frac{{1}}{{2}}\\cdot\\sqrt{{2}}\\left\\{{\\left(\\frac{{3\\pi}}{{8}}-\\frac{{\\pi}}{{4}}\\right)+\\left(\\frac{{\\pi}}{{8}}+\\frac{{\\pi}}{{4}}\\right)\\right\\}} = {}", tex(&big_s)),
        ),
        show(
            format!("${name}$ は ${combine}$ の被積分関数なので"),
            format!("{} = {cc}{combine} = {}", integral_tex(&f, &zero(), &one(), "x"), tex(&tidy(&value))),
        ),
    ];
    Ok(definite(f, zero(), one(), value, steps)
        .claim(Claim::Def { f: add(vec![one(), powi(x(), 2)]) / x4.clone(), v: 'x', a: zero(), b: one(), value: big_s })
        .claim(Claim::Def { f: add(vec![one(), -powi(x(), 2)]) / x4, v: 'x', a: zero(), b: one(), value: big_d }))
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

fn nonmonic_definite(p: &Params) -> Result<Built, String> {
    let (m, n, qq, sp) = (p.i("m"), p.i("n"), p.i("q"), p.i("span"));
    let (l, u, tl, tu) = span(sp);
    let lo = nq(q(qq * l - n, m));
    let hi = nq(q(qq * u - n, m));
    let f = recip(poly(&[(qi(m * m), 2), (qi(2 * m * n), 1), (qi(n * n + qq * qq), 0)]));
    let value = nq(q(1, m * qq)) * pik(tu - tl);
    let steps = vec![
        show("分母を平方完成する", format!("{} = {}", tex(&f), tex(&recip(add(vec![powi(lin(m, n), 2), num(qq * qq)]))))),
        show(format!("${}={qq}\\tan\\theta$ とおくと $dx=\\frac{{{qq}}}{{{m}\\cos^2\\theta}}d\\theta$、$\\theta$ は ${}$ から ${}$ まで", tex(&lin(m, n)), tex(&pik(tl)), tex(&pik(tu))), format!("{} = {}\\int_{{{}}}^{{{}}} d\\theta = {}", integral_tex(&f, &lo, &hi, "x"), coef(&nq(q(1, m * qq))), tex(&pik(tl)), tex(&pik(tu)), tex(&value))),
    ];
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
