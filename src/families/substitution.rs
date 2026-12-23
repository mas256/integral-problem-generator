//! 置換：visible_composition, substitution_rewrite.
use super::basic::bracket_steps;
use super::{def, points, Def, ALL};
use crate::expr::*;
use crate::model::*;

pub fn defs() -> Vec<Def> {
    vec![
        def("visible_composition", "power_chain", || grid(&[("m", vec![2, 3]), ("k", vec![1, 2, 3, -1]), ("n", vec![2, 3, 4])]), || params(&[("m", 2), ("k", 1), ("n", 3)]), power_chain),
        def("visible_composition", "exp_chain", || grid(&[("m", vec![2, 3]), ("a", vec![1, -1, 2])]), || params(&[("m", 2), ("a", 1)]), exp_chain),
        def("visible_composition", "trig_chain", || grid(&[("cos", vec![0, 1]), ("n", vec![2, 3, 4])]), || params(&[("cos", 0), ("n", 3)]), trig_chain),
        def("visible_composition", "log_chain", || grid(&[("n", vec![1, 2, 3]), ("c", vec![1, 2, 3])]), || params(&[("n", 2), ("c", 1)]), log_chain),
        def("substitution_rewrite", "linear_product", || grid(&[("a", vec![1, 2, 3]), ("b", vec![1, 2, -1]), ("n", vec![3, 4, 5])]), || params(&[("a", 2), ("b", 1), ("n", 5)]), linear_product),
        def("substitution_rewrite", "linear_root", || grid(&[("b", vec![1, 2, 3, -1]), ("inv", vec![0, 1])]), || params(&[("b", 1), ("inv", 0)]), linear_root),
        def("substitution_rewrite", "definite_bounds", || grid(&[("k", vec![1, 2]), ("n", vec![2, 3]), ("u", vec![1, 2])]), || params(&[("k", 1), ("n", 3), ("u", 1)]), definite_bounds),
        def("substitution_rewrite", "exp_rational", || grid(&[("k", vec![1, 2, 3])]), || params(&[("k", 1)]), exp_rational),
        def("substitution_rewrite", "reciprocal_sum", || reciprocal_sum_space(), || params(&[("s", 1), ("iv", 0), ("k", 1)]), reciprocal_sum),
        def("substitution_rewrite", "reciprocal_difference", || grid(&[("a", vec![0, 1]), ("phi", vec![2, 3, 4])]), || params(&[("a", 0), ("phi", 3)]), reciprocal_difference),
    ]
}

fn power_chain(p: &Params) -> Result<Built, String> {
    let (m, k, n) = (p.i("m"), p.i("k"), p.i("n"));
    let g = add(vec![powi(x(), m), num(k)]);
    let f = powi(x(), m - 1) * powi(g.clone(), n);
    let big = nq(q(1, m * (n + 1))) * powi(g.clone(), n + 1);
    let steps = vec![
        show(format!("$t={}$ とおくと $dt={}\\,dx$", tex(&g), tex(&g.deriv('x'))), format!("{} = \\frac{{1}}{{{m}}}\\int t^{{{n}}}\\,dt", indef_tex(&f, "x"))),
        show("積分して $t$ を戻すと", format!("{} + C", tex(&big))),
    ];
    Ok(indefinite(f, steps, big.clone(), big, &points(ALL)))
}

fn exp_chain(p: &Params) -> Result<Built, String> {
    let (m, a) = (p.i("m"), p.i("a"));
    let g = num(a) * powi(x(), m);
    let f = powi(x(), m - 1) * exp(g.clone());
    let big = nq(q(1, a * m)) * exp(g.clone());
    let steps = vec![
        show(format!("$t={}$ とおくと $dt={}\\,dx$", tex(&g), tex(&g.deriv('x'))), format!("{} = {}\\int e^t\\,dt", indef_tex(&f, "x"), tex(&nq(q(1, a * m))))),
        show("積分して $t$ を戻すと", format!("{} + C", tex(&big))),
    ];
    Ok(indefinite(f, steps, big.clone(), big, &points(ALL)))
}

fn trig_chain(p: &Params) -> Result<Built, String> {
    let (use_cos, n) = (p.i("cos") == 1, p.i("n"));
    let (g, f, big, sub) = if use_cos {
        (cos(x()), powi(cos(x()), n) * sin(x()), nq(q(-1, n + 1)) * powi(cos(x()), n + 1), "t=\\cos x,\\ dt=-\\sin x\\,dx")
    } else {
        (sin(x()), powi(sin(x()), n) * cos(x()), nq(q(1, n + 1)) * powi(sin(x()), n + 1), "t=\\sin x,\\ dt=\\cos x\\,dx")
    };
    let _ = g;
    let steps = vec![
        show(format!("${sub}$ とおく"), format!("{} = {}\\int t^{{{n}}}\\,dt", indef_tex(&f, "x"), if use_cos { "-" } else { "" })),
        show("積分して $t$ を戻すと", format!("{} + C", tex(&big))),
    ];
    Ok(indefinite(f, steps, big.clone(), big, &points(ALL)))
}

fn log_chain(p: &Params) -> Result<Built, String> {
    let (n, c) = (p.i("n"), p.i("c"));
    let f = num(c) * powi(ln(x()), n) / x();
    let big = nq(q(c, n + 1)) * powi(ln(x()), n + 1);
    let steps = vec![
        show("$t=\\log x$ とおくと $dt=\\frac{dx}{x}$", format!("{} = {}\\int t^{{{n}}}\\,dt", indef_tex(&f, "x"), if c == 1 { String::new() } else { c.to_string() })),
        show("積分して $t$ を戻すと", format!("{} + C", tex(&big))),
    ];
    Ok(indefinite(f, steps, big.clone(), big, &points(|v| v > 0.0)).statement("次の不定積分を求めよ。ただし $x>0$ とする。"))
}

fn linear_product(p: &Params) -> Result<Built, String> {
    let (a, b, n) = (p.i("a"), p.i("b"), p.i("n"));
    let u = lin(a, b);
    let f = x() * powi(u.clone(), n);
    let tt = add(vec![nq(q(1, n + 2)) * powi(t(), n + 2), nq(q(-b, n + 1)) * powi(t(), n + 1)]);
    let big = nq(q(1, a * a)) * tt.subs('t', &u);
    let steps = vec![
        show(format!("$t={}$ とおくと $x={}$、$dx={}$", tex(&u), x_of_t(a, b), if a == 1 { "dt".to_string() } else { format!("\\frac{{dt}}{{{a}}}") }), format!("{} = {}\\int (t {} {})t^{{{n}}}\\,dt", indef_tex(&f, "x"), tex(&nq(q(1, a * a))), if b < 0 { "+" } else { "-" }, b.abs())),
        show("展開して積分する", format!("= {}\\left({}\\right) + C", coef(&nq(q(1, a * a))), tex(&tt))),
        show("$t$ を戻すと", format!("{} + C", tex(&big))),
    ];
    Ok(indefinite(f, steps, big.clone(), big, &points(ALL)))
}

fn linear_root(p: &Params) -> Result<Built, String> {
    let (b, inv) = (p.i("b"), p.i("inv") == 1);
    let u = lin(1, b);
    let (f, tt, integrand_t) = if inv {
        (x() / sqrt(u.clone()), add(vec![rat(2, 3) * powi(t(), 3), num(-2 * b) * t()]), add(vec![num(2) * powi(t(), 2), num(-2 * b)]))
    } else {
        (x() * sqrt(u.clone()), add(vec![rat(2, 5) * powi(t(), 5), nq(q(-2 * b, 3)) * powi(t(), 3)]), add(vec![num(2) * powi(t(), 4), num(-2 * b) * powi(t(), 2)]))
    };
    let big = tt.subs('t', &sqrt(u.clone()));
    let steps = vec![
        show(format!("$t=\\sqrt{{{}}}$ とおくと $x=t^2{}$、$dx=2t\\,dt$", tex(&u), if b > 0 { format!("-{b}") } else { format!("+{}", -b) }), format!("{} = \\int \\left({}\\right) dt", indef_tex(&f, "x"), tex(&integrand_t))),
        show("$t$ の多項式を積分する", format!("\\int \\left({}\\right) dt = {} + C", tex(&integrand_t), tex(&tt))),
        show("$t$ を戻すと", format!("{} + C", tex(&big))),
    ];
    let lo = -(b as f64);
    Ok(indefinite(f, steps, big.clone(), big, &points(|v| v > lo + 0.05)).statement(format!("次の不定積分を求めよ。ただし $x>{}$ とする。", -b)))
}

fn definite_bounds(p: &Params) -> Result<Built, String> {
    let (k, n, u) = (p.i("k"), p.i("n"), p.i("u"));
    let f = x() / powi(lin(1, k), n);
    let integrand_t = add(vec![powi(t(), 1 - n), num(-k) * powi(t(), -n)]);
    let big_t = if n == 2 { add(vec![ln(t()), num(k) / t()]) } else { add(vec![nq(q(1, 2 - n)) * powi(t(), 2 - n), nq(q(-k, 1 - n)) * powi(t(), 1 - n)]) };
    let (bracket, value) = eval_bracket(&big_t, 't', &num(k), &num(u + k));
    let steps = vec![
        show(format!("$t=x+{k}$ とおくと、$x$ が $0\\to{u}$ のとき $t$ は ${k}\\to{}$", u + k), format!("{} = \\int_{{{k}}}^{{{}}} \\left({}\\right) dt", integral_tex(&f, &zero(), &num(u), "x"), u + k, tex(&integrand_t))),
        show("積分して代入する", format!("= {} = {}", bracket, tex(&value))),
    ];
    Ok(definite(f, zero(), num(u), value, steps))
}

fn exp_rational(p: &Params) -> Result<Built, String> {
    let k = p.i("k");
    let f = recip(add(vec![exp(x()), num(k)]));
    let raw = nq(q(1, k)) * add(vec![ln_abs(t()), -ln_abs(add(vec![t(), num(k)]))]).subs('t', &exp(x()));
    let fin = nq(q(1, k)) * add(vec![x(), -ln(add(vec![exp(x()), num(k)]))]);
    let steps = vec![
        show("$t=e^x$ とおくと $dx=\\frac{dt}{t}$", format!("{} = \\int \\frac{{dt}}{{t(t+{k})}} = \\frac{{1}}{{{k}}}\\int\\left(\\frac{{1}}{{t}}-\\frac{{1}}{{t+{k}}}\\right)dt", indef_tex(&f, "x"))),
        show("積分して $t=e^x$ を戻すと", format!("{} + C", tex(&raw))),
        say(format!("$\\log e^x=x$、$e^x+{k}>0$ で整理する。")),
    ];
    Ok(indefinite(f, steps, raw, fin, &points(ALL)))
}

fn reciprocal_difference(p: &Params) -> Result<Built, String> {
    // ∫_1^U (x²+1)/(x⁴+ax²+1) dx, t = x - 1/x, ∫_0^T dt/(t² + c), c = a + 2, T = √c tan φ
    let (a, phi) = (p.i("a"), p.i("phi"));
    let c = a + 2;
    let big_t = expand(&(sqrt(num(c)) * tan(pik(phi))));
    let disc = expand(&(powi(big_t.clone(), 2) + num(4)));
    let hi = expand(&(rat(1, 2) * add(vec![big_t.clone(), sqrt(disc)])));
    let f = add(vec![powi(x(), 2), one()]) / add(vec![powi(x(), 4), num(a) * powi(x(), 2), one()]);
    let value = pik(phi) / sqrt(num(c));
    let steps = vec![
        show("分母・分子を $x^2$ で割る", format!("{} = \\frac{{1+\\frac{{1}}{{x^2}}}}{{\\left(x-\\frac{{1}}{{x}}\\right)^2+{c}}}", tex(&f))),
        show(format!("$t=x-\\frac{{1}}{{x}}$ とおくと $dt=\\left(1+\\frac{{1}}{{x^2}}\\right)dx$、$t$ は $0$ から ${}$ まで", tex(&big_t)), format!("{} = \\int_0^{{{}}} \\frac{{dt}}{{t^2+{c}}}", integral_tex(&f, &one(), &hi, "x"), tex(&big_t))),
        show(format!("$t=\\sqrt{{{c}}}\\tan\\theta$ とおくと $\\theta$ は $0$ から ${}$ まで", tex(&pik(phi))), format!("= \\frac{{1}}{{\\sqrt{{{c}}}}}\\int_0^{{{}}} d\\theta = {}", tex(&pik(phi)), tex(&value))),
    ];
    Ok(definite(f, one(), hi, value, steps).statement("$t=x-\\frac{1}{x}$ とおいて、次の定積分を求めよ。"))
}

#[allow(dead_code)]
fn keep() {
    let _ = bracket_steps;
}

fn x_of_t(a: i128, b: i128) -> String {
    let top = tex(&add(vec![t(), num(-b)]));
    if a == 1 {
        top
    } else {
        format!("\\frac{{{top}}}{{{a}}}")
    }
}

/// (lower, upper) of x for interval code iv.
fn reciprocal_sum_bounds(iv: i128) -> (Q, Q) {
    match iv {
        0 => (qi(1), qi(2)),
        1 => (qi(1), qi(3)),
        2 => (qi(2), qi(3)),
        _ => (q(1, 2), qi(1)),
    }
}
fn reciprocal_sum_space() -> Vec<Params> {
    grid(&[
        ("s", vec![1, 3]),
        ("iv", vec![0, 1, 2, 3]),
        ("k", vec![1, 2]),
    ])
    .into_iter()
    .filter(|p| {
        // t = x + 1/x must stay on one side of √c = s
        let (lo, hi) = reciprocal_sum_bounds(p.i("iv"));
        let s = qi(p.i("s"));
        let (t0, t1) = (lo + qi(1) / lo, hi + qi(1) / hi);
        (t0 - s) * (t1 - s) > qi(0)
    })
    .collect()
}

fn reciprocal_sum(p: &Params) -> Result<Built, String> {
    // ∫ k(x²-1)/(x⁴+ax²+1) dx, a = 2 - s², t = x + 1/x → ∫ k dt/(t² - s²)
    let (s, iv, k) = (p.i("s"), p.i("iv"), p.i("k"));
    let c = s * s;
    let a = 2 - c;
    let (lo, hi) = reciprocal_sum_bounds(iv);
    let (t0, t1) = (lo + qi(1) / lo, hi + qi(1) / hi);
    let ratio = |t: Q| {
        let r = (t - qi(s)) / (t + qi(s));
        if r < qi(0) {
            -r
        } else {
            r
        }
    };
    let (r0, r1) = (ratio(t0), ratio(t1));
    let f = num(k) * add(vec![powi(x(), 2), num(-1)])
        / add(vec![powi(x(), 4), num(a) * powi(x(), 2), one()]);
    let coef = q(k, 2 * s);
    let value = tidy(&expand(&(nq(coef) * ln(nq(r1 / r0)))));
    let ct = if coef == qi(1) {
        String::new()
    } else {
        tex(&nq(coef))
    };
    let logq = |r: Q| format!("\\log {}", tex(&nq(r)));
    let numer = if k == 1 {
        "1-\\frac{1}{x^2}".to_string()
    } else {
        format!("{k}\\left(1-\\frac{{1}}{{x^2}}\\right)")
    };
    let (lt, ht, t0t, t1t) = (tex(&nq(lo)), tex(&nq(hi)), tex(&nq(t0)), tex(&nq(t1)));
    let steps = vec![
        show(
            "分母・分子を $x^2$ で割ると、分母は $x+\\frac{1}{x}$ の2乗で表せる",
            format!("{} = \\frac{{{numer}}}{{\\left(x+\\frac{{1}}{{x}}\\right)^2-{c}}}", tex(&f)),
        ),
        show(
            format!("$t=x+\\frac{{1}}{{x}}$ とおくと $dt=\\left(1-\\frac{{1}}{{x^2}}\\right)dx$ で、$x$ が ${lt}$ から ${ht}$ まで動くとき $t$ は ${t0t}$ から ${t1t}$ まで"),
            format!("{} = \\int_{{{t0t}}}^{{{t1t}}} \\frac{{{}}}{{t^2-{c}}}\\,dt", integral_tex(&f, &nq(lo), &nq(hi), "x"), k),
        ),
        show(
            "部分分数に分ける",
            if ct.is_empty() { format!("\\frac{{{k}}}{{t^2-{c}}} = \\frac{{1}}{{t-{s}}}-\\frac{{1}}{{t+{s}}}") } else { format!("\\frac{{{k}}}{{t^2-{c}}} = {ct}\\left(\\frac{{1}}{{t-{s}}}-\\frac{{1}}{{t+{s}}}\\right)") },
        ),
        show(
            "積分して端点を代入する",
            format!(
                "{ct}\\left[\\log\\left|\\frac{{t-{s}}}{{t+{s}}}\\right|\\right]_{{{t0t}}}^{{{t1t}}} = {}",
                if ct.is_empty() { format!("{} - {}", logq(r1), logq(r0)) } else { format!("{ct}\\left({} - {}\\right)", logq(r1), logq(r0)) }
            ),
        ),
        show("log をまとめると", tex(&value)),
    ];
    Ok(definite(f, nq(lo), nq(hi), value, steps)
        .statement("$t=x+\\frac{1}{x}$ とおいて、次の定積分を求めよ。"))
}
