//! 複合問題（Lv4・5）：2つ以上の手法を続けて使う細分類。系統は既存のものに属する。
use super::{def, Def};
use crate::expr::*;
use crate::model::*;

pub fn defs() -> Vec<Def> {
    vec![
        def("half_angle", "sine_tangent", || grid(&[("b", vec![1, -1]), ("r", vec![0, 1, 2]), ("c", vec![1, 3])]), || params(&[("b", 1), ("r", 0), ("c", 1)]), sine_tangent),
        def("interval_reversal", "sum_to_one_trig", || grid(&[("cos", vec![0, 1]), ("hi", vec![3, 6, 12]), ("k", vec![1, 2])]), || params(&[("cos", 1), ("hi", 6), ("k", 1)]), sum_to_one_trig),
        def("interval_reversal", "sum_to_one_tangent", || grid(&[("a", vec![1, 2]), ("phi", vec![2, 3, 4]), ("k", vec![1, 2])]), || params(&[("a", 1), ("phi", 3), ("k", 1)]), sum_to_one_tangent),
        def("interval_reversal", "complementary_cubic", || grid(&[("cos", vec![0, 1]), ("c", vec![1, 2, 4])]), || params(&[("cos", 0), ("c", 1)]), complementary_cubic),
        def("interval_reversal", "x_over_sine", || grid(&[("kind", vec![0, 1]), ("c", vec![1, 2, 3])]), || params(&[("kind", 0), ("c", 1)]), x_over_sine),
        def("interval_reversal", "x_weighted_log", || grid(&[("d", vec![2, 3, 5]), ("c", vec![1, 2])]), || params(&[("d", 2), ("c", 1)]), x_weighted_log),
        def("parts_with_substitution", "log_quadratic_composed", || grid(&[("kind", vec![0, 1, 2, 3, 4, 5]), ("c", vec![1, 2])]), || params(&[("kind", 0), ("c", 1)]), log_quadratic_composed),
        def("rational_quadratic_factor", "even_power", || grid(&[("den", vec![0, 1, 2, 3]), ("iv", vec![0, 1, 2])]), || params(&[("den", 0), ("iv", 1)]), even_power),
        def("rational_quadratic_factor", "double_quadratic", || grid(&[("iv", vec![0, 1, 2, 3, 4, 5]), ("c", vec![1, 2])]), || params(&[("iv", 1), ("c", 1)]), double_quadratic),
        def("root_substitution", "root_to_tangent", || grid(&[("iv", vec![0, 1, 2, 3, 4, 5]), ("c", vec![1, 2])]), || params(&[("iv", 1), ("c", 1)]), root_to_tangent),
        def("root_substitution", "x_root_difference", || grid(&[("a", vec![1, 2, 3]), ("iv", vec![3, 4, 5])]), || params(&[("a", 1), ("iv", 3)]), x_root_difference),
    ]
}

// ---------- helpers ----------

pub fn simp(e: Expr) -> Expr {
    tidy(&expand(&e))
}
pub fn int(lo: &Expr, hi: &Expr, body: &str, v: &str) -> String {
    format!("\\int_{{{}}}^{{{}}} {body}\\,d{v}", tex(lo), tex(hi))
}
fn cn(c: i128) -> String {
    coef(&num(c))
}
fn tan_at(k: i128) -> Expr {
    simp(tan(pik(k)))
}
/// c(body), with no bracket when the coefficient is 1.
fn scaled(c: &Expr, body: &str) -> String {
    let c = coef(c);
    if c.is_empty() { body.to_string() } else { format!("{c}\\left({body}\\right)") }
}
/// The angle range (in units of π/12) of interval code iv.
pub fn angles(iv: i128) -> (i128, i128) {
    [(0, 2), (0, 3), (0, 4), (2, 3), (3, 4), (2, 4)][iv as usize]
}
pub fn theta_range(a: i128, b: i128) -> String {
    format!("$\\theta$ は ${}$ から ${}$ まで", tex(&pik(a)), tex(&pik(b)))
}
/// ∫dt/(t²+1) over tan(a), tan(b) as a step.
fn tangent_step(v: &str, a: i128, b: i128) -> Step {
    show(
        format!("${v}=\\tan\\theta$ とおくと $d{v}=\\frac{{d\\theta}}{{\\cos^2\\theta}}$、${v}^2+1=\\frac{{1}}{{\\cos^2\\theta}}$、{}", theta_range(a, b)),
        format!("{} = {} = {}", int(&tan_at(a), &tan_at(b), &format!("\\frac{{1}}{{{v}^2+1}}"), v), d_theta(a, b), tex(&pik(b - a))),
    )
}
fn d_theta(a: i128, b: i128) -> String {
    format!("\\int_{{{}}}^{{{}}} d\\theta", tex(&pik(a)), tex(&pik(b)))
}

// ---------- half angle ----------

fn sine_tangent(p: &Params) -> Result<Built, String> {
    let (b, r, c) = (p.i("b"), p.i("r"), p.i("c"));
    let (t0, t1) = [(0, 1), (-1, 0), (-1, 1)][r as usize];
    // t + b/2 = (√3/2) tan θ
    let angle = |t: i128| match 2 * t + b {
        -3 => -4,
        -1 => -2,
        1 => 2,
        _ => 4,
    };
    let (th0, th1) = (angle(t0), angle(t1));
    let (lo, hi) = (pik(6 * t0), pik(6 * t1));
    let f = num(c) / add(vec![num(2), num(b) * sin(x())]);
    let k = simp(num(2 * c) / sqrt(num(3)));
    let value = simp(k.clone() * pik(th1 - th0));
    let op = if b > 0 { "+" } else { "-" };
    let quad = format!("t^2{op}t+1");
    let inner = int(&num(t0), &num(t1), &format!("\\frac{{{c}}}{{{quad}}}"), "t");
    let steps = vec![
        show(
            format!("$t=\\tan\\frac{{x}}{{2}}$ とおくと $\\sin x=\\frac{{2t}}{{1+t^2}}$、$dx=\\frac{{2}}{{1+t^2}}dt$、$t$ は ${t0}$ から ${t1}$ まで。分母を払うと"),
            format!("{} = {} = {inner}", integral_tex(&f, &lo, &hi, "x"), int(&num(t0), &num(t1), &format!("\\frac{{{}}}{{2(1+t^2){op}2t}}", 2 * c), "t")),
        ),
        show("分母を平方完成する", format!("{quad} = \\left(t{op}\\frac{{1}}{{2}}\\right)^2+\\frac{{3}}{{4}}")),
        show(
            format!("$t{op}\\frac{{1}}{{2}}=\\frac{{\\sqrt{{3}}}}{{2}}\\tan\\theta$ とおくと $dt=\\frac{{\\sqrt{{3}}}}{{2\\cos^2\\theta}}d\\theta$、${quad}=\\frac{{3}}{{4\\cos^2\\theta}}$、{}", theta_range(th0, th1)),
            format!("{inner} = {}{} = {}", coef(&k), d_theta(th0, th1), tex(&value)),
        ),
    ];
    Ok(definite(f, lo, hi, value, steps))
}

// ---------- interval reversal combined with another technique ----------

/// The first two steps for ∫_{-a}^{a} g(x)/(1+e^{kx}) dx = ∫_0^a g(x) dx, g even.
fn sum_to_one_steps(a: &Expr, k: i128, top: &str, bottom: &str, g_tex: &str) -> Vec<Step> {
    let ex = if k == 1 { "x".to_string() } else { format!("{k}x") };
    let et = ex.replace('x', "t");
    let neg = simp(-a.clone());
    let top_e = if top == "1" { format!("e^{{{ex}}}") } else { format!("e^{{{ex}}}{top}") };
    vec![
        show(
            format!("求める積分を $I$ とする。$x=-t$ とおくと $\\frac{{1}}{{1+e^{{-{et}}}}}=\\frac{{e^{{{et}}}}}{{1+e^{{{et}}}}}$ で、残りの因数は偶関数なので変わらない。文字を $x$ に戻すと"),
            format!("I = {}", int(&neg, a, &if bottom.is_empty() { format!("\\frac{{{top_e}}}{{1+e^{{{ex}}}}}") } else { format!("\\frac{{{top_e}}}{{\\left(1+e^{{{ex}}}\\right){bottom}}}") }, "x")),
        ),
        show("もとの式と足すと $1+e^{ex}$ が約分できる。偶関数の積分なので".replace("{ex}", &format!("{{{ex}}}")), format!("2I = {} = 2{}", int(&neg, a, g_tex, "x"), int(&zero(), a, g_tex, "x"))),
    ]
}

fn sum_to_one_trig(p: &Params) -> Result<Built, String> {
    let (use_cos, h, k) = (p.i("cos") == 1, p.i("hi"), p.i("k"));
    let a = pik(h);
    let base = if use_cos { cos(x()) } else { sin(x()) };
    let g = powi(base, 2);
    let f = g.clone() / add(vec![one(), exp(num(k) * x())]);
    let s = if use_cos { 1 } else { -1 };
    let big = add(vec![rat(1, 2) * x(), rat(s, 4) * sin(num(2) * x())]);
    let (bracket, value) = eval_bracket(&big, 'x', &zero(), &a);
    let gt = tex(&g);
    let mut steps = sum_to_one_steps(&a, k, &gt, "", &gt);
    steps.push(show(
        "次数を下げて積分すると",
        format!("I = {} = {} = {bracket} = {}", int(&zero(), &a, &gt, "x"), int(&zero(), &a, &format!("\\frac{{1{}\\cos 2x}}{{2}}", if use_cos { "+" } else { "-" }), "x"), tex(&value)),
    ));
    Ok(definite(f, simp(-a.clone()), a, value, steps))
}

fn sum_to_one_tangent(p: &Params) -> Result<Built, String> {
    let (a, phi, k) = (p.i("a"), p.i("phi"), p.i("k"));
    let hi = simp(num(a) * tan(pik(phi)));
    let g = add(vec![powi(x(), 2), num(a * a)]);
    let f = one() / (add(vec![exp(num(k) * x()), one()]) * g.clone());
    let value = simp(nq(q(1, a)) * pik(phi));
    let gt = tex(&g);
    let body = format!("\\frac{{1}}{{{gt}}}");
    let mut steps = sum_to_one_steps(&hi, k, "1", &format!("\\left({gt}\\right)"), &body);
    steps.push(show(
        format!("$x={}\\tan\\theta$ とおくと $dx=\\frac{{{a}}}{{\\cos^2\\theta}}d\\theta$、${gt}=\\frac{{{}}}{{\\cos^2\\theta}}$、{}", cn(a), a * a, theta_range(0, phi)),
        format!("I = {} = {}{} = {}", int(&zero(), &hi, &body, "x"), coef(&rat(1, a)), d_theta(0, phi), tex(&value)),
    ));
    Ok(definite(f, simp(-hi.clone()), hi, value, steps))
}

fn complementary_cubic(p: &Params) -> Result<Built, String> {
    let (use_cos, c) = (p.i("cos") == 1, p.i("c"));
    let (s, co) = (sin(x()), cos(x()));
    let (first, other) = if use_cos { (co.clone(), s.clone()) } else { (s.clone(), co.clone()) };
    let den = add(vec![s.clone(), co.clone()]);
    let f = num(c) * powi(first, 3) / den.clone();
    let swapped = num(c) * powi(other, 3) / den;
    let hi = pik(6);
    let value = simp(add(vec![nq(q(c, 4)) * pi(), rat(-c, 4)]));
    let whole = add(vec![rat(1, 2) * pi(), rat(-1, 2)]);
    let steps = vec![
        show(
            "求める積分を $I$ とする。$x=\\frac{\\pi}{2}-t$ とおくと $\\sin$ と $\\cos$ が入れ替わる。文字を $x$ に戻すと",
            format!("I = {}", integral_tex(&swapped, &zero(), &hi, "x")),
        ),
        show("$\\sin^3x+\\cos^3x=(\\sin x+\\cos x)(\\sin^2x-\\sin x\\cos x+\\cos^2x)$ を使うと、分母と約分できる", "\\frac{\\sin^{3} x+\\cos^{3} x}{\\sin x+\\cos x} = 1-\\sin x\\cos x"),
        show(
            "もとの式と足して、$\\sin x\\cos x=\\left(\\frac{\\sin^2x}{2}\\right)'$ を使うと",
            format!("2I = {}\\int_0^{{\\frac{{\\pi}}{{2}}}} \\left(1-\\sin x\\cos x\\right)dx = {}\\left[x-\\frac{{\\sin^{{2}} x}}{{2}}\\right]_0^{{\\frac{{\\pi}}{{2}}}} = {}", cn(c), cn(c), tex(&simp(num(c) * whole))),
        ),
        show("よって", format!("I = {}", tex(&value))),
    ];
    Ok(definite(f, zero(), hi, value, steps))
}

fn x_over_sine(p: &Params) -> Result<Built, String> {
    let (kind, c) = (p.i("kind"), p.i("c"));
    let den = add(vec![one(), sin(x())]);
    let top = if kind == 0 { x() } else { x() * sin(x()) };
    let f = num(c) * top / den;
    let (value, whole) = if kind == 0 { (simp(num(c) * pi()), num(2)) } else { (simp(add(vec![nq(q(c, 2)) * powi(pi(), 2), num(-c) * pi()])), add(vec![pi(), num(-2)])) };
    let (t_top, x_top) = if kind == 0 { ("\\pi-t", "1") } else { ("(\\pi-t)\\sin t", "\\sin x") };
    let reduced = format!("\\int_0^{{\\pi}} \\frac{{{x_top}}}{{1+\\sin x}}\\,dx");
    let mut steps = vec![
        show(
            "求める積分を $I$ とする。$x=\\pi-t$ とおくと $\\sin(\\pi-t)=\\sin t$ なので",
            format!("I = {}\\int_0^{{\\pi}} \\frac{{{t_top}}}{{1+\\sin t}}\\,dt = {}\\pi{reduced} - I", cn(c), cn(c)),
        ),
        show("移項すると $x$ が外れる", format!("2I = {}\\pi{reduced}", cn(c))),
        show("$1+\\sin x=1+\\cos\\left(x-\\frac{\\pi}{2}\\right)$ に半角の公式を使う", "1+\\sin x = 2\\cos^2\\left(\\frac{x}{2}-\\frac{\\pi}{4}\\right)"),
        show("$\\frac{x}{2}-\\frac{\\pi}{4}$ は $-\\frac{\\pi}{4}$ から $\\frac{\\pi}{4}$ まで動き、分母は $0$ にならない", "\\int_0^{\\pi} \\frac{1}{1+\\sin x}\\,dx = \\left[\\tan\\left(\\frac{x}{2}-\\frac{\\pi}{4}\\right)\\right]_0^{\\pi} = 2"),
    ];
    if kind == 1 {
        steps.push(show("$\\frac{\\sin x}{1+\\sin x}=1-\\frac{1}{1+\\sin x}$ なので", format!("{reduced} = \\pi - 2")));
    }
    steps.push(show("よって", if kind == 0 { format!("I = {}\\cdot 2 = {}", tex(&(rat(c, 2) * pi())), tex(&value)) } else { format!("I = {}\\left({}\\right) = {}", tex(&(rat(c, 2) * pi())), tex(&whole), tex(&value)) }));
    Ok(definite(f, zero(), pi(), value, steps))
}

fn x_weighted_log(p: &Params) -> Result<Built, String> {
    let (d, c) = (p.i("d"), p.i("c"));
    let d2 = d * d;
    let f = num(c) * x() * sin(x()) / add(vec![num(d2), -powi(cos(x()), 2)]);
    let inner = simp(nq(q(1, d)) * ln(rat(d + 1, d - 1)));
    let value = pi() * simp(nq(q(c, 2 * d)) * ln(rat(d + 1, d - 1))); // logs are merged before π is multiplied in
    let reduced = format!("\\int_0^{{\\pi}} \\frac{{\\sin x}}{{{d2}-\\cos^2 x}}\\,dx");
    let half = tex(&rat(1, 2 * d));
    let steps = vec![
        show(
            "求める積分を $I$ とする。$x=\\pi-t$ とおくと $\\sin(\\pi-t)=\\sin t$、$\\cos^2(\\pi-t)=\\cos^2 t$ なので",
            format!("I = {}\\int_0^{{\\pi}} \\frac{{(\\pi-t)\\sin t}}{{{d2}-\\cos^2 t}}\\,dt = {}\\pi{reduced} - I", cn(c), cn(c)),
        ),
        show("移項すると $x$ が外れる", format!("2I = {}\\pi{reduced}", cn(c))),
        show("$u=\\cos x$ とおくと $du=-\\sin x\\,dx$、$u$ は $1$ から $-1$ まで", format!("{reduced} = \\int_{{-1}}^{{1}} \\frac{{1}}{{{d2}-u^2}}\\,du")),
        show("部分分数に分ける", format!("\\frac{{1}}{{{d2}-u^2}} = {half}\\left(\\frac{{1}}{{{d}+u}}+\\frac{{1}}{{{d}-u}}\\right)")),
        show("$|u|\\le 1$ では真数は正で", format!("\\int_{{-1}}^{{1}} \\frac{{1}}{{{d2}-u^2}}\\,du = {half}\\left[\\log\\frac{{{d}+u}}{{{d}-u}}\\right]_{{-1}}^{{1}} = {}", tex(&inner))),
        show("よって", format!("I = {}\\cdot {} = {}", tex(&(rat(c, 2) * pi())), tex(&inner), tex(&value))),
    ];
    Ok(definite(f, zero(), pi(), value, steps))
}

// ---------- integration by parts after or before a substitution ----------

fn log_quadratic_composed(p: &Params) -> Result<Built, String> {
    let (kind, c) = (p.i("kind"), p.i("c"));
    let half_log = || simp(rat(1, 2) * ln(num(3)));
    let (f, lo, hi, k0, k1, sub) = match kind {
        0 => (cos(x()) * ln(add(vec![one(), powi(sin(x()), 2)])), zero(), pik(6), 0, 3, "$t=\\sin x$ とおくと $dt=\\cos x\\,dx$"),
        1 => (sin(x()) * ln(add(vec![one(), powi(cos(x()), 2)])), zero(), pik(6), 0, 3, "$t=\\cos x$ とおくと $dt=-\\sin x\\,dx$ で、区間の向きが入れかわる"),
        5 => (num(2) * x() * ln(add(vec![powi(x(), 4), one()])), zero(), one(), 0, 3, "$t=x^2$ とおくと $dt=2x\\,dx$"),
        k => {
            let (lo, hi, a, b) = match k {
                2 => (zero(), half_log(), 3, 4),
                3 => (simp(-half_log()), zero(), 2, 3),
                _ => (simp(-half_log()), half_log(), 2, 4),
            };
            (exp(x()) * ln(add(vec![exp(num(2) * x()), one()])), lo, hi, a, b, "$t=e^x$ とおくと $dt=e^x\\,dx$")
        }
    };
    let f = num(c) * f;
    let (t0, t1) = (tan_at(k0), tan_at(k1));
    let big = add(vec![t() * ln(add(vec![powi(t(), 2), one()])), num(-2) * t()]);
    let (_, part) = eval_bracket(&big, 't', &t0, &t1);
    let angle = pik(k1 - k0);
    let one_value = simp(add(vec![part.clone(), num(2) * angle.clone()]));
    let value = simp(num(c) * one_value.clone());
    let main = int(&t0, &t1, "\\log(t^2+1)", "t");
    let rest = int(&t0, &t1, "\\frac{1}{t^2+1}", "t");
    let (t0t, t1t) = (tex(&t0), tex(&t1));
    let mut steps = vec![
        show(format!("{sub}。$t$ の範囲は ${t0t}$ から ${t1t}$ まで"), format!("{} = {}{main}", integral_tex(&f, &lo, &hi, "x"), cn(c))),
        show("$1=(t)'$ とみて部分積分する", format!("{main} = \\left[t\\log(t^2+1)\\right]_{{{t0t}}}^{{{t1t}}} - {}", int(&t0, &t1, "\\frac{2t^2}{t^2+1}", "t"))),
        show("$\\frac{2t^2}{t^2+1}=2-\\frac{2}{t^2+1}$ と分ける", format!("{main} = \\left[t\\log(t^2+1)-2t\\right]_{{{t0t}}}^{{{t1t}}} + 2{rest} = {} + 2{rest}", tex(&part))),
        tangent_step("t", k0, k1),
        show("合わせると", format!("{main} = {}", tex(&one_value))),
    ];
    if c != 1 {
        steps.push(show(format!("${c}$ 倍して"), tex(&value)));
    }
    Ok(definite(f, lo, hi, value, steps))
}

// ---------- rational functions ----------

fn even_power(p: &Params) -> Result<Built, String> {
    let (den, iv) = (p.i("den"), p.i("iv"));
    let (a2, m) = [(1, 2), (3, 2), (4, 2), (1, 4)][den as usize];
    let (k0, k1) = angles(iv + 3);
    let a = sqrt(num(a2));
    let (lo, hi) = (simp(a.clone() * tan(pik(k0))), simp(a.clone() * tan(pik(k1))));
    let g = add(vec![powi(x(), 2), num(a2)]);
    let f = one() / (powi(x(), m) * g.clone());
    let tan_int = simp(pik(k1 - k0) / a.clone());
    let gt = tex(&g);
    let (big, sign) = if m == 2 { (nq(q(-1, a2)) / x(), q(-1, a2)) } else { (add(vec![rat(-1, 3) * powi(x(), -3), powi(x(), -1)]), qi(1)) };
    let split_tex = if m == 2 { scaled(&rat(1, a2), &format!("\\frac{{1}}{{x^2}}-\\frac{{1}}{{{gt}}}")) } else { format!("\\frac{{1}}{{x^4}}-\\frac{{1}}{{x^2}}+\\frac{{1}}{{{gt}}}") };
    let (bracket, part) = eval_bracket(&big, 'x', &lo, &hi);
    let value = simp(add(vec![part.clone(), nq(sign) * tan_int.clone()]));
    let power_tex = if m == 2 { format!("\\frac{{1}}{{{}x^2}}", if a2 == 1 { String::new() } else { a2.to_string() }) } else { "\\left(\\frac{1}{x^4}-\\frac{1}{x^2}\\right)".into() };
    let at = tex(&a);
    let steps = vec![
        show(if m == 2 { "$x^2$ を1つの文字とみて部分分数に分ける" } else { "$x^2$ を1つの文字とみて、部分分数に分けることを繰り返す" }, format!("{} = {split_tex}", tex(&f))),
        show("べき関数の部分は", format!("{} = {bracket} = {}", int(&lo, &hi, &power_tex, "x"), tex(&part))),
        show(
            format!("残りは $x={}\\tan\\theta$ とおくと $dx=\\frac{{{at}}}{{\\cos^2\\theta}}d\\theta$、${gt}=\\frac{{{a2}}}{{\\cos^2\\theta}}$、{}", coef(&a), theta_range(k0, k1)),
            format!("{} = {}{} = {}", int(&lo, &hi, &format!("\\frac{{1}}{{{gt}}}"), "x"), coef(&simp(one() / a.clone())), d_theta(k0, k1), tex(&tan_int)),
        ),
        show("合わせると", format!("{} = {}", integral_tex(&f, &lo, &hi, "x"), tex(&value))),
    ];
    Ok(definite(f, lo.clone(), hi.clone(), value, steps).claim(Claim::Def { f: one() / g, v: 'x', a: lo, b: hi, value: tan_int }))
}

/// 1/(1+tan(kπ/12)) with a rational denominator.
fn recip_one_plus_tan(k: i128) -> Expr {
    match k {
        0 => one(),
        2 => rat(1, 2) * add(vec![num(3), -sqrt(num(3))]),
        3 => rat(1, 2),
        _ => rat(1, 2) * add(vec![sqrt(num(3)), num(-1)]),
    }
}

fn double_quadratic(p: &Params) -> Result<Built, String> {
    let (iv, c) = (p.i("iv"), p.i("c"));
    let (k0, k1) = angles(iv);
    let (lo, hi) = (tan_at(k0), tan_at(k1));
    let f = num(c) * x() / (powi(lin(1, 1), 2) * add(vec![powi(x(), 2), one()]));
    // ∫dx/(x+1)²
    let part = simp(recip_one_plus_tan(k0) - recip_one_plus_tan(k1));
    let angle = pik(k1 - k0);
    let value = simp(nq(q(c, 2)) * add(vec![angle.clone(), -part.clone()]));
    let ch = coef(&rat(c, 2));
    let steps = vec![
        show("$(x+1)^2-(x^2+1)=2x$ に注目して部分分数に分ける", format!("{} = {}", tex(&f), scaled(&rat(c, 2), "\\frac{1}{x^2+1}-\\frac{1}{(x+1)^2}"))),
        tangent_step("x", k0, k1),
        show("もう一方は", format!("{} = \\left[-\\frac{{1}}{{x+1}}\\right]_{{{}}}^{{{}}} = {}", int(&lo, &hi, "\\frac{1}{(x+1)^2}", "x"), tex(&lo), tex(&hi), tex(&part))),
        show("合わせると", format!("{} = {} = {}", integral_tex(&f, &lo, &hi, "x"), if part == rat(1, 2) { scaled(&rat(c, 2), &format!("{} - \\frac{{1}}{{2}}", tex(&angle))) } else if ch.is_empty() { format!("{} - \\left({}\\right)", tex(&angle), tex(&part)) } else { format!("{ch}\\left\\{{{} - \\left({}\\right)\\right\\}}", tex(&angle), tex(&part)) }, tex(&value))),
    ];
    Ok(definite(f, lo, hi, value, steps))
}

// ---------- roots ----------

fn root_to_tangent(p: &Params) -> Result<Built, String> {
    let (iv, c) = (p.i("iv"), p.i("c"));
    let (k0, k1) = angles(iv);
    let (t0, t1) = (tan_at(k0), tan_at(k1));
    let (lo, hi) = (simp(powi(t0.clone(), 2)), simp(powi(t1.clone(), 2)));
    let f = num(c) * sqrt(x()) / lin(1, 1);
    let len = simp(t1.clone() - t0.clone());
    let value = simp(num(2 * c) * add(vec![len.clone(), -pik(k1 - k0)]));
    let rest = int(&t0, &t1, "\\frac{1}{t^2+1}", "t");
    let steps = vec![
        show(
            format!("$t=\\sqrt{{x}}$ とおくと $x=t^2$、$dx=2t\\,dt$、$t$ は ${}$ から ${}$ まで", tex(&t0), tex(&t1)),
            format!("{} = {}{}", integral_tex(&f, &lo, &hi, "x"), 2 * c, int(&t0, &t1, "\\frac{t^2}{t^2+1}", "t")),
        ),
        show("$\\frac{t^2}{t^2+1}=1-\\frac{1}{t^2+1}$ と分ける", format!("{} = {} - {rest}", int(&t0, &t1, "\\frac{t^2}{t^2+1}", "t"), tex(&len))),
        tangent_step("t", k0, k1),
        show("よって", format!("{}\\left({} - {}\\right) = {}", 2 * c, tex(&len), tex(&pik(k1 - k0)), tex(&value))),
    ];
    Ok(definite(f, lo, hi, value, steps))
}

fn x_root_difference(p: &Params) -> Result<Built, String> {
    let (a, iv) = (p.i("a"), p.i("iv"));
    let (k0, k1) = angles(iv);
    let end = |k: i128| match k {
        2 => simp(rat(2 * a, 3) * sqrt(num(3))),
        3 => simp(num(a) * sqrt(num(2))),
        _ => num(2 * a),
    };
    let (lo, hi) = (end(k0), end(k1));
    let (t0, t1) = (simp(num(a) * tan(pik(k0))), simp(num(a) * tan(pik(k1))));
    let a2 = a * a;
    let root = sqrt(add(vec![powi(x(), 2), num(-a2)]));
    let f = one() / (x() * root.clone());
    let value = simp(rat(1, a) * pik(k1 - k0));
    let inner = int(&t0, &t1, &format!("\\frac{{1}}{{t^2+{a2}}}"), "t");
    let steps = vec![
        show(
            format!("$t={}$ とおくと $x^2=t^2+{a2}$、$x\\,dx=t\\,dt$ なので $\\frac{{dx}}{{x}}=\\frac{{x\\,dx}}{{x^2}}=\\frac{{t\\,dt}}{{t^2+{a2}}}$。$t$ は ${}$ から ${}$ まで", tex(&root), tex(&t0), tex(&t1)),
            format!("{} = {} = {inner}", integral_tex(&f, &lo, &hi, "x"), int(&t0, &t1, &format!("\\frac{{1}}{{t}}\\cdot\\frac{{t}}{{t^2+{a2}}}"), "t")),
        ),
        show(
            format!("$t={}\\tan\\theta$ とおくと $dt=\\frac{{{a}}}{{\\cos^2\\theta}}d\\theta$、$t^2+{a2}=\\frac{{{a2}}}{{\\cos^2\\theta}}$、{}", cn(a), theta_range(k0, k1)),
            format!("{inner} = {}{} = {}", coef(&rat(1, a)), d_theta(k0, k1), tex(&value)),
        ),
    ];
    Ok(definite(f, lo, hi, value, steps))
}
