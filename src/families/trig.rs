//! 三角関数：trig_identity, trig_odd_power, half_angle.
use super::{def, points, Def, ALL};
use crate::expr::*;
use crate::model::*;

pub fn defs() -> Vec<Def> {
    vec![
        def("trig_identity", "power_reduction", || grid(&[("cos", vec![0, 1]), ("a", vec![1, 2, 3]), ("c", vec![1, 2, 4])]), || params(&[("cos", 0), ("a", 1), ("c", 1)]), power_reduction),
        def("trig_identity", "product_to_sum", || grid(&[("kind", vec![0, 1, 2]), ("m", range(2, 4)), ("n", range(1, 3))]).into_iter().filter(|p| p.i("m") > p.i("n") && p.i("m") + p.i("n") != 7).collect(), || params(&[("kind", 0), ("m", 3), ("n", 1)]), product_to_sum),
        def("trig_odd_power", "odd_power", || grid(&[("cos", vec![0, 1]), ("n", vec![3, 5]), ("c", vec![1, 3])]), || params(&[("cos", 0), ("n", 3), ("c", 1)]), odd_power),
        def("trig_odd_power", "mixed_odd", || grid(&[("m", range(1, 5)), ("n", range(1, 5))]).into_iter().filter(|p| (p.i("m") + p.i("n")) >= 4 && (p.i("m") % 2 == 1) != (p.i("n") % 2 == 1) && p.i("m") > 1 && p.i("n") > 1 && p.i("m") != 5 && p.i("n") != 5).collect(), || params(&[("m", 2), ("n", 3)]), mixed_odd),
        def("trig_odd_power", "reciprocal_sin", || grid(&[("c", vec![1, 2, 3])]), || params(&[("c", 1)]), reciprocal_sin),
        def("trig_odd_power", "tan_x_even", || tan_even_space(), || params(&[("a", 1), ("b", 3), ("u", 2)]), tan_x_even),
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
    let (s, c) = (sin(num(n) * x()), cos(num(n) * x()));
    let third = nq(q(2, 3 * n));
    // sin 2A cos A, cos 2A cos A, sin 2A sin A: one of sin A, cos A is t
    let (rule, inner, t_is, short) = match kind {
        0 => (format!("\\sin {}=2{}{}", tex(&(num(m) * x())), tex(&s), tex(&c)), num(2) * powi(c.clone(), 2) * s.clone(), c.clone(), -(third * powi(c, 3))),
        1 => (
            format!("\\cos {}=1-2{}", tex(&(num(m) * x())), tex(&powi(s.clone(), 2))),
            add(vec![one(), -(num(2) * powi(s.clone(), 2))]) * c,
            s.clone(),
            add(vec![nq(q(1, n)) * s.clone(), -(third * powi(s, 3))]),
        ),
        _ => (format!("\\sin {}=2{}{}", tex(&(num(m) * x())), tex(&s), tex(&c)), num(2) * powi(s.clone(), 2) * c, s.clone(), third * powi(s, 3)),
    };
    let double = if m == 2 * n {
        vec![
            show(format!("2倍角の公式 ${rule}$ より"), format!("{} = {}", tex(&f), tex(&inner))),
            show(format!("$t={}$ とおいて積分し、$x$ に戻すと", tex(&t_is)), format!("{} = {} + C", indef_tex(&f, "x"), tex(&short))),
            show("3倍角の公式で1次の式に直すと", format!("{} = {}", tex(&short), tex(&big))),
        ]
    } else {
        vec![]
    };
    Ok(indefinite(f, steps, big.clone(), big, &points(ALL)).alt_with_key("角がちょうど2倍なので、2倍角の公式で $f(g(x))g'(x)$ の形にする", double))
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
        show(format!("$t={other} x$ とおくと $dt={}{} x\\,dx$", if use_cos { "" } else { "-" }, other_name), format!("{} = \\int {} dt", indef_tex(&f, "x"), tex_integrand(&expand(&(num(sign) * tpoly))))),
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
        show(format!("奇数乗の側を1つ残し、残りを $\\sin^2x+\\cos^2x=1$ で書き換えて ${sub}$ とおく"), format!("{} = \\int {} dt", indef_tex(&f, "x"), tex_integrand(&integrand_t))),
        show("$t$ の多項式を積分する", format!("\\int {} dt = {} + C", tex_integrand(&integrand_t), tex(&integrate_poly(&integrand_t, 't')))),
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
    Ok(definite(f, zero(), hi, value, steps))
}
