//! 三角関数：trig_identity, trig_odd_power, half_angle.
use super::basic::bracket_steps;
use super::{def, points, Def, ALL};
use crate::expr::*;
use crate::model::*;

pub fn defs() -> Vec<Def> {
    vec![
        def("trig_identity", "power_reduction", || grid(&[("cos", vec![0, 1]), ("a", vec![1, 2, 3]), ("c", vec![1, 2, 4])]), || params(&[("cos", 0), ("a", 1), ("c", 1)]), power_reduction),
        def("trig_identity", "product_to_sum", || grid(&[("kind", vec![0, 1, 2]), ("m", range(2, 4)), ("n", range(1, 3))]).into_iter().filter(|p| p.i("m") > p.i("n")).collect(), || params(&[("kind", 0), ("m", 3), ("n", 1)]), product_to_sum),
        def("trig_identity", "orthogonality_distinct", || grid(&[("kind", vec![0, 1, 2]), ("m", range(1, 4)), ("n", range(1, 4)), ("sym", vec![0, 1])]).into_iter().filter(|p| p.i("m") < p.i("n")).collect(), || params(&[("kind", 2), ("m", 2), ("n", 3), ("sym", 0)]), orthogonality_distinct),
        def("trig_identity", "orthogonality_equal", || grid(&[("cos", vec![0, 1]), ("m", range(1, 4)), ("sym", vec![0, 1])]), || params(&[("cos", 1), ("m", 3), ("sym", 0)]), orthogonality_equal),
        def("trig_identity", "fourth_power", || grid(&[("cos", vec![0, 1]), ("a", vec![1, 2])]), || params(&[("cos", 1), ("a", 1)]), fourth_power),
        def("trig_odd_power", "odd_power", || grid(&[("cos", vec![0, 1]), ("n", vec![3, 5]), ("c", vec![1, 3])]), || params(&[("cos", 0), ("n", 3), ("c", 1)]), odd_power),
        def("trig_odd_power", "mixed_odd", || grid(&[("m", range(1, 5)), ("n", range(1, 5))]).into_iter().filter(|p| (p.i("m") + p.i("n")) >= 4 && (p.i("m") % 2 == 1) != (p.i("n") % 2 == 1) && p.i("m") > 1 && p.i("n") > 1).collect(), || params(&[("m", 2), ("n", 3)]), mixed_odd),
        def("trig_odd_power", "reciprocal_sin", || grid(&[("c", vec![1, 2, 3])]), || params(&[("c", 1)]), reciprocal_sin),
        def("trig_odd_power", "reciprocal_cos", || grid(&[("c", vec![1, 2]), ("u", vec![2, 3, 4])]), || params(&[("c", 1), ("u", 3)]), reciprocal_cos),
        def("trig_odd_power", "reciprocal_cube", || grid(&[("cos", vec![1, 0]), ("u", vec![2, 3, 4]), ("c", vec![1, 2])]), || params(&[("cos", 1), ("u", 4), ("c", 1)]), reciprocal_cube),
        def("trig_odd_power", "conjugate", || grid(&[("s", vec![1, -1]), ("u", vec![2, 3, 4])]), || params(&[("s", 1), ("u", 3)]), conjugate),
        def("trig_odd_power", "tan_x_even", || tan_even_space(), || params(&[("a", 1), ("b", 3), ("u", 2)]), tan_x_even),
        def("half_angle", "log_value", || grid(&[("p", vec![1, 2]), ("q", vec![1, 2, 3])]), || params(&[("p", 1), ("q", 1)]), half_log),
        def("half_angle", "with_tangent", || half_tan_space(), || params(&[("a", 2), ("b", 1), ("u", 6)]), half_tan),
    ]
}

fn trig_fn(use_cos: bool, u: Expr) -> Expr {
    if use_cos {
        cos(u)
    } else {
        sin(u)
    }
}

fn power_reduction(p: &Params) -> Result<Built, String> {
    let (use_cos, a, c) = (p.i("cos") == 1, p.i("a"), p.i("c"));
    let ax = num(a) * x();
    let f = num(c) * powi(trig_fn(use_cos, ax.clone()), 2);
    let s = if use_cos { 1 } else { -1 };
    let reduced = nq(q(c, 2)) * add(vec![one(), num(s) * cos(num(2 * a) * x())]);
    let big = add(vec![nq(q(c, 2)) * x(), nq(q(s * c, 4 * a)) * sin(num(2 * a) * x())]);
    let rule = if use_cos { "$\\cos^2\\theta=\\frac{1+\\cos 2\\theta}{2}$" } else { "$\\sin^2\\theta=\\frac{1-\\cos 2\\theta}{2}$" };
    let steps = vec![
        show(format!("半角の公式 {rule} で次数を下げる"), format!("{} = {}", tex(&f), tex(&reduced))),
        show("項ごとに積分すると", format!("{} + C", tex(&big))),
    ];
    Ok(indefinite(f, steps, big.clone(), big, &points(ALL)))
}

/// product of two trig functions as a half sum: (terms of ∫, rewritten)
fn product_parts(kind: i128, m: i128, n: i128) -> (Expr, Expr, Expr, &'static str) {
    let (mx, nx) = (num(m) * x(), num(n) * x());
    let (s, d) = (num(m + n) * x(), num(m - n) * x());
    match kind {
        0 => (
            sin(mx) * cos(nx),
            nq(q(1, 2)) * add(vec![sin(s.clone()), sin(d.clone())]),
            add(vec![nq(q(-1, 2 * (m + n))) * cos(s), nq(q(-1, 2 * (m - n))) * cos(d)]),
            "$\\sin A\\cos B=\\frac{1}{2}\\{\\sin(A+B)+\\sin(A-B)\\}$",
        ),
        1 => (
            cos(mx) * cos(nx),
            nq(q(1, 2)) * add(vec![cos(s.clone()), cos(d.clone())]),
            add(vec![nq(q(1, 2 * (m + n))) * sin(s), nq(q(1, 2 * (m - n))) * sin(d)]),
            "$\\cos A\\cos B=\\frac{1}{2}\\{\\cos(A+B)+\\cos(A-B)\\}$",
        ),
        _ => (
            sin(mx) * sin(nx),
            nq(q(1, 2)) * add(vec![cos(d.clone()), -cos(s.clone())]),
            add(vec![nq(q(1, 2 * (m - n))) * sin(d), nq(q(-1, 2 * (m + n))) * sin(s)]),
            "$\\sin A\\sin B=\\frac{1}{2}\\{\\cos(A-B)-\\cos(A+B)\\}$",
        ),
    }
}

fn product_to_sum(p: &Params) -> Result<Built, String> {
    let (kind, m, n) = (p.i("kind"), p.i("m"), p.i("n"));
    let (f, rewritten, big, rule) = product_parts(kind, m, n);
    let steps = vec![
        show(format!("積和の公式 {rule} で和に直す"), format!("{} = {}", tex(&f), tex(&rewritten))),
        show("項ごとに積分すると", format!("{} + C", tex(&big))),
    ];
    Ok(indefinite(f, steps, big.clone(), big, &points(ALL)))
}

fn period_bounds(sym: bool) -> (Expr, Expr) {
    if sym {
        (-pi(), pi())
    } else {
        (zero(), num(2) * pi())
    }
}

fn orthogonality_distinct(p: &Params) -> Result<Built, String> {
    let (kind, m, n, sym) = (p.i("kind"), p.i("m"), p.i("n"), p.i("sym") == 1);
    // display with the larger frequency first for sin·cos; m < n here
    let (f, rewritten, _, rule) = product_parts(kind, n, m);
    let (lo, hi) = period_bounds(sym);
    let steps = vec![
        show(format!("積和の公式 {rule} で和に直す"), format!("{} = {}", tex(&f), tex(&rewritten))),
        say("どの項も、整数の周波数の $\\sin$・$\\cos$ を長さ $2\\pi$ の区間で積分するので0になる（定数項は現れない）。"),
        show("よって", format!("{} = 0", integral_tex(&f, &lo, &hi, "x"))),
    ];
    Ok(definite(f, lo, hi, zero(), steps))
}

fn orthogonality_equal(p: &Params) -> Result<Built, String> {
    let (use_cos, m, sym) = (p.i("cos") == 1, p.i("m"), p.i("sym") == 1);
    let f = powi(trig_fn(use_cos, num(m) * x()), 2);
    let s = if use_cos { 1 } else { -1 };
    let reduced = nq(q(1, 2)) * add(vec![one(), num(s) * cos(num(2 * m) * x())]);
    let (lo, hi) = period_bounds(sym);
    let steps = vec![
        show("半角の公式で次数を下げる", format!("{} = {}", tex(&f), tex(&reduced))),
        say(format!("$\\cos {}x$ の項は長さ $2\\pi$ の区間で積分すると0になり、定数 $\\frac{{1}}{{2}}$ の項だけが残る。", 2 * m)),
        show("よって", format!("{} = \\frac{{1}}{{2}} \\cdot 2\\pi = \\pi", integral_tex(&f, &lo, &hi, "x"))),
    ];
    Ok(definite(f, lo, hi, pi(), steps))
}

fn fourth_power(p: &Params) -> Result<Built, String> {
    let (use_cos, a) = (p.i("cos") == 1, p.i("a"));
    let ax = num(a) * x();
    let f = powi(trig_fn(use_cos, ax.clone()), 4);
    let s = if use_cos { 1 } else { -1 };
    let once = nq(q(1, 4)) * powi(add(vec![one(), num(s) * cos(num(2 * a) * x())]), 2);
    let twice = add(vec![rat(3, 8), nq(q(s, 2)) * cos(num(2 * a) * x()), rat(1, 8) * cos(num(4 * a) * x())]);
    let big = add(vec![rat(3, 8) * x(), nq(q(s, 4 * a)) * sin(num(2 * a) * x()), nq(q(1, 32 * a)) * sin(num(4 * a) * x())]);
    let steps = vec![
        show("半角の公式で1回次数を下げる", format!("{} = {}", tex(&f), tex(&once))),
        show(format!("展開して、$\\cos^2 {}x$ にもう一度半角の公式を使う", 2 * a), format!("= {}", tex(&twice))),
        show("項ごとに積分すると", format!("{} + C", tex(&big))),
    ];
    Ok(indefinite(f, steps, big.clone(), big, &points(ALL)))
}

fn odd_power(p: &Params) -> Result<Built, String> {
    let (use_cos, n, c) = (p.i("cos") == 1, p.i("n"), p.i("c"));
    let f = num(c) * powi(trig_fn(use_cos, x()), n);
    // sinⁿ = (1 - cos²)^k sin, t = cos x, dt = -sin x dx
    let k = (n - 1) / 2;
    let tpoly = expand(&(num(c) * powi(add(vec![one(), -powi(t(), 2)]), k)));
    let sign = if use_cos { 1 } else { -1 };
    let big_t = integrate_poly(&(num(sign) * tpoly.clone()), 't');
    let back = if use_cos { sin(x()) } else { cos(x()) };
    let big = big_t.subs('t', &back);
    let (other, other_name) = if use_cos { ("\\sin", "\\cos") } else { ("\\cos", "\\sin") };
    let steps = vec![
        show(
            format!("${other_name}^{{{n}}}x$ を ${other_name} x$ 1つと残りに分け、残りを $1-{other}^2 x$ で書く"),
            format!("{} = \\left({}\\right){} x", tex(&f), tex(&tpoly.subs('t', &back)), other_name),
        ),
        show(format!("$t={other} x$ とおくと $dt={}{} x\\,dx$", if use_cos { "" } else { "-" }, other_name), format!("{} = \\int \\left({}\\right) dt", indef_tex(&f, "x"), tex(&expand(&(num(sign) * tpoly))))),
        show("$t$ の多項式を積分して戻すと", format!("{} + C", tex(&big))),
    ];
    Ok(indefinite(f, steps, big.clone(), big, &points(ALL)))
}

fn mixed_odd(p: &Params) -> Result<Built, String> {
    let (m, n) = (p.i("m"), p.i("n"));
    let f = powi(sin(x()), m) * powi(cos(x()), n);
    let (tpoly, back, sign, sub) = if n % 2 == 1 {
        (expand(&(powi(t(), m) * powi(add(vec![one(), -powi(t(), 2)]), (n - 1) / 2))), sin(x()), 1, "t=\\sin x,\\ dt=\\cos x\\,dx")
    } else {
        (expand(&(powi(t(), n) * powi(add(vec![one(), -powi(t(), 2)]), (m - 1) / 2))), cos(x()), -1, "t=\\cos x,\\ dt=-\\sin x\\,dx")
    };
    let integrand_t = expand(&(num(sign) * tpoly));
    let big = integrate_poly(&integrand_t, 't').subs('t', &back);
    let steps = vec![
        show(format!("奇数乗の側を1つ残し、残りを $\\sin^2x+\\cos^2x=1$ で書き換えて ${sub}$ とおく"), format!("{} = \\int \\left({}\\right) dt", indef_tex(&f, "x"), tex(&integrand_t))),
        show("$t$ の多項式を積分する", format!("\\int \\left({}\\right) dt = {} + C", tex(&integrand_t), tex(&integrate_poly(&integrand_t, 't')))),
        show("$t$ を戻すと", format!("{} + C", tex(&big))),
    ];
    Ok(indefinite(f, steps, big.clone(), big, &points(ALL)))
}

fn reciprocal_sin(p: &Params) -> Result<Built, String> {
    let c = p.i("c");
    let f = num(c) / sin(x());
    let raw = add(vec![nq(q(c, 2)) * ln_abs(cos(x()) - one()), nq(q(-c, 2)) * ln_abs(cos(x()) + one())]);
    let fin = nq(q(c, 2)) * ln(add(vec![one(), -cos(x())]) / add(vec![one(), cos(x())]));
    let steps = vec![
        show("分母・分子に $\\sin x$ を掛ける", format!("{} = {}", tex(&f), tex(&(num(c) * sin(x()) / add(vec![one(), -powi(cos(x()), 2)]))))),
        show("$t=\\cos x$ とおくと $dt=-\\sin x\\,dx$ で、部分分数に分ける", format!("{} = \\int \\frac{{{c}}}{{t^2-1}}\\,dt = {}\\int\\left(\\frac{{1}}{{t-1}}-\\frac{{1}}{{t+1}}\\right)dt", indef_tex(&f, "x"), coef(&rat(c, 2)))),
        show("積分して $t=\\cos x$ に戻す", format!("{} + C", tex(&raw))),
        say("$1-\\cos x\\ge 0$、$1+\\cos x\\ge 0$ なので、log をまとめて絶対値を外せる。"),
    ];
    Ok(indefinite(f, steps, raw, fin, &points(|v| (v.sin()).abs() > 0.1)))
}

fn reciprocal_cos(p: &Params) -> Result<Built, String> {
    let (c, u) = (p.i("c"), p.i("u"));
    let hi = pik(u);
    let s = sin(hi.clone());
    let value_one = match u {
        2 => rat(1, 2) * ln(num(3)),
        3 => ln(add(vec![one(), sqrt(num(2))])),
        _ => ln(add(vec![num(2), sqrt(num(3))])),
    };
    let value = num(c) * value_one;
    let f = num(c) / cos(x());
    let steps = vec![
        show("分母・分子に $\\cos x$ を掛け、$t=\\sin x$ とおく", format!("{} = \\int_0^{{{}}} \\frac{{{c}}}{{1-t^2}}\\,dt", integral_tex(&f, &zero(), &hi, "x"), tex(&s))),
        show("部分分数に分けて積分する", format!("= {}\\left[\\log\\frac{{1+t}}{{1-t}}\\right]_0^{{{}}}", coef(&rat(c, 2)), tex(&s))),
        show("整理すると", tex(&value)),
    ];
    Ok(definite(f, zero(), hi, value, steps))
}

fn conjugate(p: &Params) -> Result<Built, String> {
    let (s, u) = (p.i("s"), p.i("u"));
    let hi = pik(u);
    let f = recip(add(vec![one(), num(s) * sin(x())]));
    // (1 - s sin x)/cos² x → tan x - s/cos x
    let big = add(vec![tan(x()), num(-s) / cos(x())]);
    let (bracket, value) = eval_bracket(&big, 'x', &zero(), &hi);
    let steps = vec![
        show(
            format!("分母・分子に $1{}\\sin x$ を掛けると、分母は $1-\\sin^2x=\\cos^2x$", if s > 0 { "-" } else { "+" }),
            format!("{} = {}", tex(&f), tex(&add(vec![recip(powi(cos(x()), 2)), num(-s) * sin(x()) / powi(cos(x()), 2)]))),
        ),
        show("$\\frac{\\sin x}{\\cos^2 x}=\\left(\\frac{1}{\\cos x}\\right)'$ を使って積分する", format!("{} = {} = {}", integral_tex(&f, &zero(), &hi, "x"), bracket, tex(&value))),
    ];
    Ok(definite(f, zero(), hi, value, steps))
}

fn tan_even_space() -> Vec<Params> {
    grid(&[("a", vec![1, 2, 3, 4, 9]), ("b", vec![1, 2, 3, 4, 9]), ("u", vec![2, 3, 4])])
        .into_iter()
        .filter(|p| p.i("a") != p.i("b") && tan_even_phi(p).is_some())
        .collect()
}
/// φ (in twelfths of π) with tan φ = √(b/a)·tan β
fn tan_even_phi(p: &Params) -> Option<i128> {
    let tan2 = match p.i("u") {
        2 => q(1, 3),
        3 => qi(1),
        _ => qi(3),
    };
    let r = q(p.i("b"), p.i("a")) * tan2;
    if r == q(1, 3) {
        Some(2)
    } else if r == qi(1) {
        Some(3)
    } else if r == qi(3) {
        Some(4)
    } else {
        None
    }
}

fn tan_x_even(p: &Params) -> Result<Built, String> {
    let (a, b, u) = (p.i("a"), p.i("b"), p.i("u"));
    let phi = tan_even_phi(p).ok_or("除外")?;
    let hi = pik(u);
    let f = recip(add(vec![num(a) * powi(cos(x()), 2), num(b) * powi(sin(x()), 2)]));
    let value = pik(phi) / sqrt(num(a * b));
    let steps = vec![
        show("分母・分子を $\\cos^2 x$ で割り、$t=\\tan x$ とおく（$dt=\\frac{dx}{\\cos^2 x}$）", format!("{} = \\int_0^{{{}}} \\frac{{dt}}{{{a} + {b}t^2}}", integral_tex(&f, &zero(), &hi, "x"), tex(&tan(hi.clone())))),
        show(format!("$t={}\\tan\\theta$ とおくと、$\\theta$ は $0$ から ${}$ まで", tex(&sqrt(nq(q(a, b)))), tex(&pik(phi))), format!("= {}\\int_0^{{{}}} d\\theta = {}", tex(&recip(sqrt(num(a * b)))), tex(&pik(phi)), tex(&value))),
    ];
    Ok(definite(f, zero(), hi, value, steps))
}

fn half_log(p: &Params) -> Result<Built, String> {
    // 1/(p + q sin x + p cos x) on [0, π/2]: t = tan(x/2) → ∫ dt/(p + q t)
    let (pp, qq) = (p.i("p"), p.i("q"));
    let hi = pik(6);
    let f = recip(add(vec![num(pp), num(qq) * sin(x()), num(pp) * cos(x())]));
    let value = tidy(&expand(&(nq(q(1, qq)) * ln(nq(q(pp + qq, pp))))));
    let steps = vec![
        show(
            "$t=\\tan\\frac{x}{2}$ とおくと $\\sin x=\\frac{2t}{1+t^2}$、$\\cos x=\\frac{1-t^2}{1+t^2}$、$dx=\\frac{2}{1+t^2}dt$",
            format!("{} = \\int_0^1 \\frac{{2\\,dt}}{{{} + {}t}}", integral_tex(&f, &zero(), &hi, "x"), 2 * pp, 2 * qq),
        ),
        show("$t\\ge 0$ で分母は正なので", format!("{}\\left[\\log({pp}+{qq}t)\\right]_0^1 = {}", if qq == 1 { String::new() } else { format!("\\frac{{1}}{{{qq}}}") }, tex(&value))),
    ];
    Ok(definite(f, zero(), hi, value, steps).statement("$t=\\tan\\frac{x}{2}$ とおいて、次の定積分を求めよ。"))
}

fn half_tan_space() -> Vec<Params> {
    grid(&[("a", vec![2, 3, 5]), ("b", vec![1, -1, 2, -2, 4, -4]), ("u", vec![4, 6, 8])])
        .into_iter()
        .filter(|p| p.i("a") > p.i("b").abs() && half_tan_phi(p).is_some())
        .collect()
}
fn half_tan_phi(p: &Params) -> Option<i128> {
    let (a, b) = (p.i("a"), p.i("b"));
    let t2 = match p.i("u") {
        4 => q(1, 3),
        6 => qi(1),
        _ => qi(3),
    };
    let r = q(a - b, a + b) * t2;
    if r == q(1, 3) {
        Some(2)
    } else if r == qi(1) {
        Some(3)
    } else if r == qi(3) {
        Some(4)
    } else {
        None
    }
}

fn half_tan(p: &Params) -> Result<Built, String> {
    let (a, b, u) = (p.i("a"), p.i("b"), p.i("u"));
    let phi = half_tan_phi(p).ok_or("除外")?;
    let hi = pik(u);
    let big_t = tan(pik(u / 2));
    let f = recip(add(vec![num(a), num(b) * cos(x())]));
    let value = num(2) * pik(phi) / sqrt(num((a + b) * (a - b)));
    let steps = vec![
        show(
            format!("$t=\\tan\\frac{{x}}{{2}}$ とおくと $\\cos x=\\frac{{1-t^2}}{{1+t^2}}$、$dx=\\frac{{2}}{{1+t^2}}dt$、$t$ は $0$ から ${}$ まで", tex(&big_t)),
            format!("{} = \\int_0^{{{}}} \\frac{{2\\,dt}}{{{} + {}t^2}}", integral_tex(&f, &zero(), &hi, "x"), tex(&big_t), a + b, a - b),
        ),
        show(
            format!("$t={}\\tan\\theta$ とおくと ${} + {}t^2=\\frac{{{}}}{{\\cos^2\\theta}}$、$dt=\\frac{{{}}}{{\\cos^2\\theta}}d\\theta$、$\\theta$ は $0$ から ${}$ まで", tex(&sqrt(nq(q(a + b, a - b)))), a + b, a - b, a + b, tex(&sqrt(nq(q(a + b, a - b)))), tex(&pik(phi))).replace("+ 1t^2", "+ t^2"),
            format!("= {}\\int_0^{{{}}} d\\theta = {}", tex(&(num(2) / sqrt(num((a + b) * (a - b))))), tex(&pik(phi)), tex(&value)),
        ),
    ];
    Ok(definite(f, zero(), hi, value, steps).statement("$t=\\tan\\frac{x}{2}$ とおいて、次の定積分を求めよ。"))
}

#[allow(dead_code)]
fn unused() -> Vec<Step> {
    let (_s, _v) = bracket_steps(&x(), &x(), &zero(), &one());
    _s
}

fn reciprocal_cube(p: &Params) -> Result<Built, String> {
    // ∫_0^β c/cos³x dx (or ∫_{π/2-β}^{π/2} c/sin³x dx): t = sin x (cos x), c∫_0^s dt/(1-t²)²
    let (use_cos, u, c) = (p.i("cos") == 1, p.i("u"), p.i("c"));
    // s = sin β, R = (1+s)/(1-s), Q = 2s/(1-s²), and the tidy value of (log R + Q)/4
    let (s_tex, r_tex, q_tex, note, one_value) = match u {
        2 => (
            "\\frac{1}{2}",
            "\\log 3",
            "\\frac{4}{3}",
            "",
            add(vec![rat(1, 3), rat(1, 4) * ln(num(3))]),
        ),
        3 => (
            "\\frac{\\sqrt{2}}{2}",
            "\\log(3+2\\sqrt{2})",
            "2\\sqrt{2}",
            "$3+2\\sqrt{2}=(1+\\sqrt{2})^2$ なので、",
            add(vec![
                rat(1, 2) * sqrt(num(2)),
                rat(1, 2) * ln(add(vec![one(), sqrt(num(2))])),
            ]),
        ),
        _ => (
            "\\frac{\\sqrt{3}}{2}",
            "\\log(7+4\\sqrt{3})",
            "4\\sqrt{3}",
            "$7+4\\sqrt{3}=(2+\\sqrt{3})^2$ なので、",
            add(vec![
                sqrt(num(3)),
                rat(1, 2) * ln(add(vec![num(2), sqrt(num(3))])),
            ]),
        ),
    };
    let value = expand(&(num(c) * one_value));
    let (f, lo, hi, first) = if use_cos {
        (
            num(c) / powi(cos(x()), 3),
            zero(),
            pik(u),
            "分母・分子に $\\cos x$ を掛け、$\\cos^2x=1-\\sin^2x$ と書いて $t=\\sin x$ とおく（$dt=\\cos x\\,dx$）",
        )
    } else {
        (
            num(c) / powi(sin(x()), 3),
            pik(6 - u),
            pik(6),
            "分母・分子に $\\sin x$ を掛け、$\\sin^2x=1-\\cos^2x$ と書いて $t=\\cos x$ とおく（$dt=-\\sin x\\,dx$ で、区間の向きが入れかわる）",
        )
    };
    let cc = tex(&rat(c, 4));
    let steps = vec![
        show(first, format!("{} = \\int_0^{{{s_tex}}} \\frac{{{c}}}{{(1-t^2)^2}}\\,dt", integral_tex(&f, &lo, &hi, "x"))),
        show(
            "$(1-t^2)^2=(1-t)^2(1+t)^2$ なので、重複因数を含む部分分数に分ける",
            "\\frac{1}{(1-t^2)^2} = \\frac{1}{4}\\left\\{\\frac{1}{1+t}+\\frac{1}{1-t}+\\frac{1}{(1+t)^2}+\\frac{1}{(1-t)^2}\\right\\}".to_string(),
        ),
        show(
            "積分して端点を代入する",
            format!("{cc}\\left[\\log\\frac{{1+t}}{{1-t}}+\\frac{{2t}}{{1-t^2}}\\right]_0^{{{s_tex}}} = {cc}\\left({r_tex}+{q_tex}\\right)"),
        ),
        show(format!("{note}整理すると"), tex(&value)),
    ];
    Ok(definite(f, lo, hi, value, steps))
}
