//! 複合問題（Lv4・5）：2つ以上の手法を続けて使う細分類。系統は既存のものに属する。
use super::{def, Def};
use crate::expr::*;
use crate::model::*;

pub fn defs() -> Vec<Def> {
    vec![
        def("half_angle", "sine_tangent", || grid(&[("b", vec![1, -1]), ("r", vec![0, 1, 2]), ("c", vec![1, 3])]), || params(&[("b", 1), ("r", 0), ("c", 1)]), sine_tangent),
        def("half_angle", "perfect_square", || grid(&[("code", (0..PERFECT.len() as i128).collect()), ("c", vec![1, 2])]), || params(&[("code", 0), ("c", 1)]), perfect_square),
        def("interval_reversal", "sum_to_one_trig", || grid(&[("cos", vec![0, 1]), ("hi", vec![3, 6, 12]), ("k", vec![1, 2])]), || params(&[("cos", 1), ("hi", 6), ("k", 1)]), sum_to_one_trig),
        def("interval_reversal", "sum_to_one_tangent", || grid(&[("a", vec![1, 2]), ("phi", vec![2, 3, 4]), ("k", vec![1, 2])]), || params(&[("a", 1), ("phi", 3), ("k", 1)]), sum_to_one_tangent),
        def("interval_reversal", "complementary_cubic", || grid(&[("cos", vec![0, 1]), ("c", vec![1, 2, 4])]), || params(&[("cos", 0), ("c", 1)]), complementary_cubic),
        def("interval_reversal", "x_over_sine", || grid(&[("kind", vec![0, 1]), ("c", vec![1, 2, 3])]), || params(&[("kind", 0), ("c", 1)]), x_over_sine),
        def("interval_reversal", "x_weighted_log", || grid(&[("d", vec![2, 3, 5]), ("c", vec![1, 2])]), || params(&[("d", 2), ("c", 1)]), x_weighted_log),
        def("parts_with_substitution", "exp_quotient_square", || grid(&[("a", vec![1, 2]), ("m", vec![2, 3, 4]), ("c", vec![1, 2])]).into_iter().filter(|p| (p.i("a"), p.i("m")) != (1, 4)).collect(), || params(&[("a", 1), ("m", 2), ("c", 1)]), exp_quotient_square),
        def("parts_with_substitution", "root_parts_twice", || grid(&[("g", vec![0, 1, 2]), ("h", vec![1, 2]), ("c", vec![1, 2])]), || params(&[("g", 0), ("h", 2), ("c", 1)]), root_parts_twice),
        def("parts_with_substitution", "log_quadratic_composed", || grid(&[("kind", vec![0, 1, 2, 3, 4, 5]), ("c", vec![1, 2])]), || params(&[("kind", 0), ("c", 1)]), log_quadratic_composed),
        def("rational_quadratic_factor", "even_power", || grid(&[("den", vec![0, 1, 2, 3]), ("iv", vec![0, 1, 2])]), || params(&[("den", 0), ("iv", 1)]), even_power),
        def("rational_quadratic_factor", "double_quadratic", || grid(&[("iv", vec![0, 1, 2, 3, 4, 5]), ("c", vec![1, 2])]), || params(&[("iv", 1), ("c", 1)]), double_quadratic),
        def("rational_quadratic_factor", "double_quadratic_log", || grid(&[("j", vec![0, 2]), ("u", vec![1, 2, 3]), ("c", vec![1, 2])]), || params(&[("j", 0), ("u", 1), ("c", 1)]), double_quadratic_log),
        def("root_substitution", "root_to_tangent", || grid(&[("iv", vec![0, 1, 2, 3, 4, 5]), ("c", vec![1, 2])]), || params(&[("iv", 1), ("c", 1)]), root_to_tangent),
        def("root_substitution", "x_root_difference", || grid(&[("a", vec![1, 2, 3]), ("iv", vec![3, 4, 5])]), || params(&[("a", 1), ("iv", 3)]), x_root_difference),
        def("root_substitution", "exp_root_log", || grid(&[("iv", vec![0, 1, 2]), ("c", vec![1, 2])]), || params(&[("iv", 0), ("c", 1)]), exp_root_log),
        def("root_substitution", "exp_root_split", || grid(&[("iv", vec![0, 1, 2]), ("c", vec![1, 2])]), || params(&[("iv", 0), ("c", 1)]), exp_root_split),
        def("area_between", "astroid_area", || grid(&[("a", vec![1, 2, 3]), ("quarter", vec![0, 1])]), || params(&[("a", 1), ("quarter", 0)]), astroid_area),
        def("volume_rotation", "x_trig", || grid(&[("kind", vec![0, 1, 2]), ("c", vec![1, 2, 3])]), || params(&[("kind", 0), ("c", 1)]), x_trig),
        def("volume_rotation", "tangent_profile", || grid(&[("phi", vec![2, 3, 4]), ("sym", vec![0, 1]), ("c", vec![1, 2])]), || params(&[("phi", 3), ("sym", 0), ("c", 1)]), tangent_profile),
        def("volume_rotation", "cycloid", || grid(&[("a", vec![1, 2, 3]), ("half", vec![0, 1])]), || params(&[("a", 1), ("half", 0)]), cycloid_volume),
        def("volume_rotation", "astroid", || grid(&[("a", vec![1, 2, 3]), ("half", vec![0, 1])]), || params(&[("a", 1), ("half", 0)]), astroid_volume),
        def("volume_shell", "circle_product", || grid(&[("a", vec![1, 2, 3]), ("c", vec![1, 2])]), || params(&[("a", 1), ("c", 1)]), circle_product),
        def("curve_length", "log_curve", || grid(&[("iv", vec![0, 1, 2, 3]), ("exp", vec![0, 1])]), || params(&[("iv", 0), ("exp", 0)]), log_curve_length),
        def("curve_length", "log_cosine", || grid(&[("phi", vec![2, 3, 4]), ("sin", vec![0, 1])]), || params(&[("phi", 2), ("sin", 0)]), log_cosine),
    ]
}

// ---------- helpers ----------

fn simp(e: Expr) -> Expr {
    tidy(&expand(&e))
}
fn int(lo: &Expr, hi: &Expr, body: &str, v: &str) -> String {
    format!("\\int_{{{}}}^{{{}}} {body}\\,d{v}", tex(lo), tex(hi))
}
fn cn(c: i128) -> String {
    coef(&num(c))
}
fn tan_at(k: i128) -> Expr {
    simp(tan(pik(k)))
}
fn app(statement: String, value: Expr, steps: Vec<Step>, expr: Expr) -> Built {
    valued(statement, value.clone(), steps).claim(Claim::Val { expr, value })
}
/// c(body), with no bracket when the coefficient is 1.
fn scaled(c: &Expr, body: &str) -> String {
    let c = coef(c);
    if c.is_empty() { body.to_string() } else { format!("{c}\\left({body}\\right)") }
}
/// The angle range (in units of π/12) of interval code iv.
fn angles(iv: i128) -> (i128, i128) {
    [(0, 2), (0, 3), (0, 4), (2, 3), (3, 4), (2, 4)][iv as usize]
}
fn theta_range(a: i128, b: i128) -> String {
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
    Ok(definite(f, lo, hi, value, steps).statement("$t=\\tan\\frac{x}{2}$ とおいて、次の定積分を求めよ。"))
}

/// a + p cos x + q sin x with a² = p² + q²; (a+p) + 2qt + (a-p)t² = k(mt+n)².
const PERFECT: [(i128, i128, i128, i128, i128, i128); 8] = [
    (5, 3, 4, 2, 1, 2),
    (5, 3, -4, 2, 1, -2),
    (5, 4, 3, 1, 1, 3),
    (5, 4, -3, 1, 1, -3),
    (5, -3, 4, 2, 2, 1),
    (5, -4, 3, 1, 3, 1),
    (13, 12, 5, 1, 1, 5),
    (13, 5, 12, 2, 2, 3),
];
fn perfect_square(p: &Params) -> Result<Built, String> {
    let c = p.i("c");
    let (a, pc, qs, k, m, n) = PERFECT[p.i("code") as usize];
    let f = num(c) / add(vec![num(a), num(pc) * cos(x()), num(qs) * sin(x())]);
    let kk = q(2 * c, k);
    let g = poly_in(t(), &[(qi(m), 1), (qi(n), 0)]);
    let quad = poly_in(t(), &[(qi(a - pc), 2), (qi(2 * qs), 1), (qi(a + pc), 0)]);
    let value = nq(kk / qi(n * (m + n)));
    let red = nq(kk) / powi(g.clone(), 2);
    let big = nq(-kk / qi(m)) / g;
    let (bracket, _) = eval_bracket(&big, 't', &zero(), &one());
    let steps = vec![
        show(
            "$t=\\tan\\frac{x}{2}$ とおくと $\\sin x=\\frac{2t}{1+t^2}$、$\\cos x=\\frac{1-t^2}{1+t^2}$、$dx=\\frac{2}{1+t^2}dt$、$t$ は $0$ から $1$ まで",
            format!("{} = {}", integral_tex(&f, &zero(), &pik(6), "x"), int(&zero(), &one(), &format!("\\frac{{{}}}{{{}}}", 2 * c, tex(&quad)), "t")),
        ),
        show("分母は完全平方になる", format!("\\frac{{{}}}{{{}}} = {}", 2 * c, tex(&quad), tex(&red))),
        show("積分して端点を代入する", format!("{} = {bracket} = {}", int(&zero(), &one(), &tex(&red), "t"), tex(&value))),
    ];
    Ok(definite(f, zero(), pik(6), value, steps).statement("$t=\\tan\\frac{x}{2}$ とおいて、次の定積分を求めよ。"))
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

fn exp_quotient_square(p: &Params) -> Result<Built, String> {
    let (a, m, c) = (p.i("a"), p.i("m"), p.i("c"));
    let g = add(vec![exp(x()), num(a)]);
    let f = num(c) * x() * exp(x()) / powi(g.clone(), 2);
    let hi = ln(num(m));
    let second = simp(nq(q(1, a)) * ln(rat(m * (1 + a), m + a)));
    let first = simp(nq(q(-1, m + a)) * ln(num(m)));
    let value = simp(num(c) * add(vec![second.clone(), first.clone()]));
    let (gt, ht) = (tex(&g), tex(&hi));
    let rest = format!("\\int_0^{{{ht}}} \\frac{{1}}{{{gt}}}\\,dx");
    let ca = coef(&rat(1, a));
    let steps = vec![
        show(
            format!("$\\left(-\\frac{{1}}{{{gt}}}\\right)'=\\frac{{e^x}}{{({gt})^2}}$ を積分する側、$x$ を微分する側にして部分積分する"),
            format!("\\int_0^{{{ht}}} \\frac{{x e^x}}{{({gt})^2}}\\,dx = \\left[-\\frac{{x}}{{{gt}}}\\right]_0^{{{ht}}} + {rest} = {} + {rest}", tex(&first)),
        ),
        show(
            format!("$t=e^x$ とおくと $dx=\\frac{{dt}}{{t}}$、$t$ は $1$ から ${m}$ まで。部分分数に分けると"),
            format!("{rest} = \\int_1^{{{m}}} \\frac{{1}}{{t(t+{a})}}\\,dt = {ca}\\int_1^{{{m}}} \\left(\\frac{{1}}{{t}}-\\frac{{1}}{{t+{a}}}\\right)dt"),
        ),
        show("積分して端点を代入する", format!("{ca}\\left[\\log\\frac{{t}}{{t+{a}}}\\right]_1^{{{m}}} = {} = {}", scaled(&rat(1, a), &format!("\\log {} - \\log {}", tex(&rat(m, m + a)), tex(&rat(1, 1 + a)))), tex(&second))),
        show(
            "合わせると",
            if c == 1 { format!("{} + {} = {}", tex(&first), tex(&second), tex(&value)) } else { format!("{c}\\left({} + {}\\right) = {}", tex(&first), tex(&second), tex(&value)) },
        ),
    ];
    Ok(definite(f, zero(), hi, value, steps))
}

fn root_parts_twice(p: &Params) -> Result<Built, String> {
    let (g, hc, c) = (p.i("g"), p.i("h"), p.i("c"));
    let h = if g == 2 { num(hc) } else { pik(6 * hc) };
    let hi = simp(powi(h.clone(), 2));
    let s = sqrt(x());
    let (gx, gt, v, sign, w, inner_big, inner_tex) = match g {
        0 => (sin(s.clone()), "\\sin t", num(-1) * powi(t(), 2) * cos(t()), 1, "\\cos t", add(vec![t() * sin(t()), cos(t())]), "\\left[t\\sin t+\\cos t\\right]"),
        1 => (cos(s.clone()), "\\cos t", powi(t(), 2) * sin(t()), -1, "\\sin t", add(vec![num(-1) * t() * cos(t()), sin(t())]), "\\left[-t\\cos t+\\sin t\\right]"),
        _ => (exp(s.clone()), "e^t", powi(t(), 2) * exp(t()), -1, "e^t", add(vec![t(), num(-1)]) * exp(t()), "\\left[(t-1)e^t\\right]"),
    };
    let f = num(c) * s * gx;
    let (vb, a) = eval_bracket(&v, 't', &zero(), &h);
    let (_, b) = eval_bracket(&inner_big, 't', &zero(), &h);
    let whole = simp(add(vec![a.clone(), num(2 * sign) * b.clone()]));
    let value = simp(num(2 * c) * whole.clone());
    let ht = tex(&h);
    let op = if sign > 0 { "+" } else { "-" };
    let square = format!("\\int_0^{{{ht}}} t^2 {gt}\\,dt");
    let linear = format!("\\int_0^{{{ht}}} t {w}\\,dt");
    let steps = vec![
        show(
            format!("$t=\\sqrt{{x}}$ とおくと $x=t^2$、$dx=2t\\,dt$、$t$ は $0$ から ${ht}$ まで"),
            format!("{} = {}{square}", integral_tex(&f, &zero(), &hi, "x"), 2 * c),
        ),
        show(format!("$t^2$ を微分する側、${gt}$ を積分する側にして部分積分する"), format!("{square} = {vb} {op} 2{linear} = {} {op} 2{linear}", tex(&a)).replace("= 0 - 2", "= -2").replace("= 0 + 2", "= 2")),
        show("もう一度部分積分する", format!("{linear} = {inner_tex}_0^{{{ht}}} = {}", tex(&b))),
        show("よって", format!("{square} = {}", tex(&whole))),
        show(format!("${}$ 倍して", 2 * c), tex(&value)),
    ];
    Ok(definite(f, zero(), hi, value, steps))
}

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

fn double_quadratic_log(p: &Params) -> Result<Built, String> {
    let (j, u, c) = (p.i("j"), p.i("u"), p.i("c"));
    let s = if j == 0 { 1 } else { -1 };
    let f = num(c) * powi(x(), j) / (powi(lin(1, 1), 2) * add(vec![powi(x(), 2), one()]));
    let big = add(vec![num(s) * ln(lin(1, 1)), -recip(lin(1, 1)), rat(-s, 2) * ln(add(vec![powi(x(), 2), one()]))]);
    let (bracket, whole) = eval_bracket(&big, 'x', &zero(), &num(u));
    let value = simp(nq(q(c, 2)) * whole.clone());
    let ch = coef(&rat(c, 2));
    let split = if j == 0 { "\\frac{1}{x+1}+\\frac{1}{(x+1)^2}-\\frac{x}{x^2+1}" } else { "-\\frac{1}{x+1}+\\frac{1}{(x+1)^2}+\\frac{x}{x^2+1}" };
    let top = if j == 0 { "1" } else { "x^2" };
    let steps = vec![
        show(
            format!("$\\frac{{{top}}}{{(x+1)^2(x^2+1)}}=\\frac{{A}}{{x+1}}+\\frac{{B}}{{(x+1)^2}}+\\frac{{Cx+D}}{{x^2+1}}$ とおき、分母を払って係数を比べると"),
            if s > 0 { "A = \\frac{1}{2},\\quad B = \\frac{1}{2},\\quad C = -\\frac{1}{2},\\quad D = 0" } else { "A = -\\frac{1}{2},\\quad B = \\frac{1}{2},\\quad C = \\frac{1}{2},\\quad D = 0" },
        ),
        show("よって", format!("{} = {}", tex(&f), scaled(&rat(c, 2), split))),
        show("$\\frac{x}{x^2+1}=\\frac{1}{2}\\cdot\\frac{(x^2+1)'}{x^2+1}$ なので", format!("{} = {ch}{bracket}", integral_tex(&f, &zero(), &num(u), "x"))),
        show("端点を代入して整理すると", tex(&value)),
    ];
    Ok(definite(f, zero(), num(u), value, steps))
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

fn exp_root(p: &Params, split: bool) -> Result<Built, String> {
    let (iv, c) = (p.i("iv"), p.i("c"));
    let (t0, t1) = [(2, 3), (2, 4), (3, 4)][iv as usize];
    let (lo, hi) = (simp(ln(num(t0 * t0 - 1))), simp(ln(num(t1 * t1 - 1))));
    let root = sqrt(add(vec![exp(x()), one()]));
    let f = if split { num(c) * root } else { num(c) / root };
    let r = |t: i128| q(t - 1, t + 1);
    let log = simp(ln(nq(r(t1) / r(t0))));
    let value = simp(num(c) * if split { add(vec![num(2 * (t1 - t0)), log.clone()]) } else { log.clone() });
    let (nt0, nt1) = (num(t0), num(t1));
    let body = if split { "\\frac{2t^2}{t^2-1}" } else { "\\frac{2}{t^2-1}" };
    let inner = int(&nt0, &nt1, body, "t");
    let mut steps = vec![show(
        format!("$t=\\sqrt{{e^x+1}}$ とおくと $e^x=t^2-1$、$e^x\\,dx=2t\\,dt$ なので $dx=\\frac{{2t}}{{t^2-1}}dt$、$t$ は ${t0}$ から ${t1}$ まで"),
        format!("{} = {}{inner}", integral_tex(&f, &lo, &hi, "x"), cn(c)),
    )];
    if split {
        steps.push(show("分子の次数を下げる", "\\frac{2t^2}{t^2-1} = 2+\\frac{2}{t^2-1}"));
    }
    steps.push(show("部分分数に分ける", "\\frac{2}{t^2-1} = \\frac{1}{t-1}-\\frac{1}{t+1}"));
    steps.push(show(
        "$t>1$ なので絶対値は不要で",
        format!("{inner} = \\left[{}\\log\\frac{{t-1}}{{t+1}}\\right]_{{{t0}}}^{{{t1}}} = {}\\log {} - \\log {}", if split { "2t+" } else { "" }, if split { format!("{} + ", 2 * (t1 - t0)) } else { String::new() }, tex(&nq(r(t1))), tex(&nq(r(t0)))),
    ));
    steps.push(show("log をまとめると", format!("{} = {}", integral_tex(&f, &lo, &hi, "x"), tex(&value))));
    Ok(definite(f, lo, hi, value, steps))
}
fn exp_root_log(p: &Params) -> Result<Built, String> {
    exp_root(p, false)
}
fn exp_root_split(p: &Params) -> Result<Built, String> {
    exp_root(p, true)
}

// ---------- areas and volumes ----------

fn pre(c: i128) -> String {
    cn(c)
}

fn astroid_area(p: &Params) -> Result<Built, String> {
    let (a, quarter) = (p.i("a"), p.i("quarter") == 1);
    let value = simp(nq(q(3 * a * a, if quarter { 32 } else { 8 })) * pi());
    let aa = pre(a);
    let statement = if quarter {
        format!("曲線 $x={aa}\\cos^3\\theta,\\ y={aa}\\sin^3\\theta\\ \\left(0\\le\\theta\\le \\frac{{\\pi}}{{2}}\\right)$ と $x$ 軸、$y$ 軸で囲まれた部分の面積を求めよ。")
    } else {
        format!("曲線 $x={aa}\\cos^3\\theta,\\ y={aa}\\sin^3\\theta\\ (0\\le\\theta\\le 2\\pi)$ で囲まれた部分の面積を求めよ。")
    };
    let k = if quarter { 3 * a * a } else { 12 * a * a };
    let four = if quarter { "" } else { "4" };
    let mut steps = vec![];
    if !quarter {
        steps.push(say("曲線は $x$ 軸、$y$ 軸のどちらについても対称なので、第1象限の部分の面積を4倍する。"));
    }
    steps.extend([
        show(
            format!("$x$ が $0$ から ${a}$ まで動くとき、$\\theta$ は $\\frac{{\\pi}}{{2}}$ から $0$ まで動く。$dx=-{}\\cos^2\\theta\\sin\\theta\\,d\\theta$ なので", 3 * a),
            format!("{four}\\int_0^{{{a}}} y\\,dx = {k}\\int_0^{{\\frac{{\\pi}}{{2}}}} \\sin^4\\theta\\cos^2\\theta\\,d\\theta"),
        ),
        show("$\\sin\\theta\\cos\\theta=\\frac{\\sin 2\\theta}{2}$ と半角の公式で次数を下げる", "\\sin^4\\theta\\cos^2\\theta = \\frac{\\sin^2 2\\theta}{4}\\cdot\\frac{1-\\cos 2\\theta}{2} = \\frac{1-\\cos 4\\theta}{16}-\\frac{\\sin^2 2\\theta\\cos 2\\theta}{8}"),
        show("$\\left(\\sin^3 2\\theta\\right)'=6\\sin^2 2\\theta\\cos 2\\theta$ なので", "\\int_0^{\\frac{\\pi}{2}} \\sin^4\\theta\\cos^2\\theta\\,d\\theta = \\left[\\frac{\\theta}{16}-\\frac{\\sin 4\\theta}{64}-\\frac{\\sin^3 2\\theta}{48}\\right]_0^{\\frac{\\pi}{2}} = \\frac{\\pi}{32}"),
        show("よって、面積は", format!("{k}\\cdot\\frac{{\\pi}}{{32}} = {}", tex(&value))),
    ]);
    let expr = integral(num(k) * powi(sin(t()), 4) * powi(cos(t()), 2), 't', zero(), pik(6));
    Ok(app(statement, value, steps, expr))
}

fn x_trig(p: &Params) -> Result<Built, String> {
    let (kind, c) = (p.i("kind"), p.i("c"));
    let (use_cos, h) = [(false, 12), (false, 6), (true, 6)][kind as usize];
    let hi = pik(h);
    let g = if use_cos { cos(x()) } else { sin(x()) };
    let f = num(c) * x() * g.clone();
    let ht = tex(&hi);
    let cube = simp(rat(1, 3) * powi(hi.clone(), 3));
    let j = if h == 12 { rat(1, 2) * pi() } else { rat(-1, 4) * pi() }; // ∫_0^h x² cos 2x dx
    let s = if use_cos { 1 } else { -1 };
    let value = simp(rat(c * c, 2) * pi() * add(vec![cube.clone(), num(s) * j.clone()]));
    let border = if kind == 1 { format!("、$x$ 軸、直線 $x={ht}$ で囲まれた部分") } else { "と $x$ 軸で囲まれた部分".to_string() };
    let statement = format!("曲線 $y={}\\ \\left(0\\le x\\le {ht}\\right)$ {border}を、$x$ 軸の周りに 1 回転してできる立体の体積を求めよ。", tex(&f)).replace("$ 、", "$、").replace("\\left(0\\le x\\le \\pi\\right)", "(0\\le x\\le \\pi)");
    let op = if use_cos { "+" } else { "-" };
    let j_tex = format!("\\int_0^{{{ht}}} x^2\\cos 2x\\,dx");
    let k_tex = format!("\\int_0^{{{ht}}} x\\sin 2x\\,dx");
    let k_val = simp(num(-1) * j.clone());
    let ch = tex(&(rat(c * c, 2) * pi()));
    let steps = vec![
        show(
            "断面の円の面積を積分する。半角の公式で次数を下げると",
            format!("V = {}\\int_0^{{{ht}}} x^2{}\\,dx = {ch}\\left(\\int_0^{{{ht}}} x^2\\,dx {op} {j_tex}\\right)", tex(&(num(c * c) * pi())), tex(&powi(g, 2))),
        ),
        show("前の積分は", format!("\\int_0^{{{ht}}} x^2\\,dx = {}", tex(&cube))),
        show("後ろの積分は、$x^2$ を微分する側にして部分積分する。$\\sin 2x$ は両端で $0$ なので", format!("{j_tex} = \\left[\\frac{{x^2\\sin 2x}}{{2}}\\right]_0^{{{ht}}} - {k_tex} = -{k_tex}")),
        show("もう一度部分積分する", format!("{k_tex} = \\left[-\\frac{{x\\cos 2x}}{{2}}+\\frac{{\\sin 2x}}{{4}}\\right]_0^{{{ht}}} = {}", tex(&k_val))),
        show("合わせると", format!("V = {ch}\\left({}\\right) = {}", tex(&add(vec![cube, num(s) * j])), tex(&value))),
    ];
    Ok(app(statement, value, steps, pi() * integral(powi(f, 2), 'x', zero(), hi)))
}

fn tangent_profile(p: &Params) -> Result<Built, String> {
    let (phi, sym, c) = (p.i("phi"), p.i("sym") == 1, p.i("c"));
    let hi = tan_at(phi);
    let lo = if sym { simp(-hi.clone()) } else { zero() };
    let f = num(c) / add(vec![powi(x(), 2), one()]);
    let big = add(vec![rat(1, 2) * t(), rat(1, 4) * sin(num(2) * t())]);
    let (_, half) = eval_bracket(&big, 't', &zero(), &pik(phi));
    let k = if sym { 2 * c * c } else { c * c };
    let value = simp(num(k) * pi() * half.clone());
    let lines = if sym { format!("2 直線 $x={}$、$x={}$", tex(&lo), tex(&hi)) } else { format!("$y$ 軸、直線 $x={}$", tex(&hi)) };
    let statement = format!("曲線 $y={}$、$x$ 軸、{lines} で囲まれた部分を、$x$ 軸の周りに 1 回転してできる立体の体積を求めよ。", tex(&f));
    let kp = tex(&(num(k) * pi()));
    let main = int(&zero(), &hi, "\\frac{1}{(x^2+1)^2}", "x");
    let first = if sym {
        show("断面の円の面積を積分する。偶関数なので", format!("V = \\pi{} = {kp}{main}", int(&lo, &hi, &format!("\\frac{{{}}}{{(x^2+1)^2}}", c * c), "x")))
    } else {
        show("断面の円の面積を積分する", format!("V = {kp}{main}"))
    };
    let pt = tex(&pik(phi));
    let steps = vec![
        first,
        show(
            format!("$x=\\tan\\theta$ とおくと $dx=\\frac{{d\\theta}}{{\\cos^2\\theta}}$、$(x^2+1)^2=\\frac{{1}}{{\\cos^4\\theta}}$、{}", theta_range(0, phi)),
            format!("{main} = \\int_0^{{{pt}}} \\cos^2\\theta\\,d\\theta"),
        ),
        show("半角の公式で次数を下げて積分する", format!("\\int_0^{{{pt}}} \\frac{{1+\\cos 2\\theta}}{{2}}\\,d\\theta = \\left[\\frac{{\\theta}}{{2}}+\\frac{{\\sin 2\\theta}}{{4}}\\right]_0^{{{pt}}} = {}", tex(&half))),
        show("よって", format!("V = {kp}\\left({}\\right) = {}", tex(&half), tex(&value))),
    ];
    Ok(app(statement, value, steps, pi() * integral(powi(f, 2), 'x', lo, hi)))
}

fn cycloid_volume(p: &Params) -> Result<Built, String> {
    let (a, half) = (p.i("a"), p.i("half") == 1);
    let hi = if half { pi() } else { num(2) * pi() };
    let base = if half { rat(5, 2) * pi() } else { num(5) * pi() };
    let a3 = a * a * a;
    let value = simp(num(a3) * pi() * base.clone());
    let curve = if a == 1 { "x=\\theta-\\sin\\theta,\\ y=1-\\cos\\theta".to_string() } else { format!("x={a}(\\theta-\\sin\\theta),\\ y={a}(1-\\cos\\theta)") };
    let ht = tex(&hi);
    let border = if half { format!("、$x$ 軸、直線 $x={}$ で囲まれた部分", tex(&simp(num(a) * pi()))) } else { " と $x$ 軸で囲まれた部分".into() };
    let statement = format!("曲線 ${curve}\\ (0\\le\\theta\\le {ht})${border}を、$x$ 軸の周りに 1 回転してできる立体の体積を求めよ。");
    let k = tex(&(num(a3) * pi()));
    let steps = vec![
        show(
            format!("断面の円の面積 $\\pi y^2$ を $x$ で積分し、$\\theta$ に置換する。$dx={}(1-\\cos\\theta)d\\theta$ なので", pre(a)),
            format!("V = \\pi\\int_0^{{{}}} y^2\\,dx = {k}\\int_0^{{{ht}}} (1-\\cos\\theta)^3\\,d\\theta", tex(&simp(num(a) * hi.clone()))),
        ),
        show("展開する", "(1-\\cos\\theta)^3 = 1-3\\cos\\theta+3\\cos^2\\theta-\\cos^3\\theta"),
        show("$\\cos^2\\theta=\\frac{1+\\cos 2\\theta}{2}$、$\\cos^3\\theta=(1-\\sin^2\\theta)\\cos\\theta$ と書き直して積分する", format!("\\int_0^{{{ht}}} (1-\\cos\\theta)^3\\,d\\theta = \\left[\\frac{{5\\theta}}{{2}}-4\\sin\\theta+\\frac{{3\\sin 2\\theta}}{{4}}+\\frac{{\\sin^3\\theta}}{{3}}\\right]_0^{{{ht}}} = {}", tex(&base))),
        show("よって", format!("V = {k}\\cdot {} = {}", tex(&base), tex(&value))),
    ];
    let expr = pi() * integral(num(a3) * powi(add(vec![one(), -cos(t())]), 3), 't', zero(), hi);
    Ok(app(statement, value, steps, expr))
}

fn astroid_volume(p: &Params) -> Result<Built, String> {
    let (a, half) = (p.i("a"), p.i("half") == 1);
    let a3 = a * a * a;
    let k = if half { 3 * a3 } else { 6 * a3 };
    let value = simp(nq(q(16 * k, 315)) * pi());
    let aa = pre(a);
    let statement = if half {
        format!("曲線 $x={aa}\\cos^3\\theta,\\ y={aa}\\sin^3\\theta\\ \\left(0\\le\\theta\\le \\frac{{\\pi}}{{2}}\\right)$ と $x$ 軸、$y$ 軸で囲まれた部分を、$x$ 軸の周りに 1 回転してできる立体の体積を求めよ。")
    } else {
        format!("曲線 $x={aa}\\cos^3\\theta,\\ y={aa}\\sin^3\\theta\\ (0\\le\\theta\\le \\pi)$ と $x$ 軸で囲まれた部分を、$x$ 軸の周りに 1 回転してできる立体の体積を求めよ。")
    };
    let two = if half { "" } else { "2" };
    let kp = tex(&(num(k) * pi()));
    let main = "\\int_0^{\\frac{\\pi}{2}} \\sin^7\\theta\\cos^2\\theta\\,d\\theta";
    let steps = vec![
        show(
            format!("{}断面の円の面積 $\\pi y^2$ を $x$ で積分し、$\\theta$ に置換する。$dx=-{}\\cos^2\\theta\\sin\\theta\\,d\\theta$ で、$x$ が $0$ から ${a}$ まで動くとき $\\theta$ は $\\frac{{\\pi}}{{2}}$ から $0$ まで動くので", if half { "" } else { "$y$ 軸について対称なので、$x\\ge 0$ の部分を2倍する。" }, 3 * a),
            format!("V = {two}\\pi\\int_0^{{{a}}} y^2\\,dx = {kp}{main}"),
        ),
        show("$\\sin^7\\theta=(1-\\cos^2\\theta)^3\\sin\\theta$ と書き、$u=\\cos\\theta$ とおく（$du=-\\sin\\theta\\,d\\theta$ で、区間の向きが入れかわる）", format!("{main} = \\int_0^1 (1-u^2)^3u^2\\,du")),
        show("展開して積分する", "\\int_0^1 \\left(u^2-3u^4+3u^6-u^8\\right)du = \\frac{1}{3}-\\frac{3}{5}+\\frac{3}{7}-\\frac{1}{9} = \\frac{16}{315}"),
        show("よって", format!("V = {kp}\\cdot\\frac{{16}}{{315}} = {}", tex(&value))),
    ];
    let expr = num(k) * pi() * integral(powi(sin(t()), 7) * powi(cos(t()), 2), 't', zero(), pik(6));
    Ok(app(statement, value, steps, expr))
}

fn circle_product(p: &Params) -> Result<Built, String> {
    let (a, c) = (p.i("a"), p.i("c"));
    let a4 = a.pow(4);
    let f = num(c) * x() * sqrt(add(vec![num(a * a), -powi(x(), 2)]));
    let value = simp(nq(q(c * a4, 8)) * powi(pi(), 2));
    let statement = format!("$0\\le x\\le {a}$、$0\\le y\\le {}$ で表される部分を、$y$ 軸の周りに 1 回転してできる立体の体積を求めよ。", tex(&f));
    let root = format!("\\sqrt{{{}-x^2}}", a * a);
    let main = format!("\\int_0^{{{a}}} x^2{root}\\,dx");
    let kp = tex(&(num(2 * c) * pi()));
    let trig = "\\int_0^{\\frac{\\pi}{2}} \\sin^2\\theta\\cos^2\\theta\\,d\\theta";
    let steps = vec![
        show("円筒に分けて考えると、体積は $2\\pi x\\cdot y$ の積分になる", format!("V = {kp}{main}")),
        show(
            format!("$x={}\\sin\\theta$ とおくと $dx={}\\cos\\theta\\,d\\theta$、${root}={}\\cos\\theta$（$\\cos\\theta\\ge 0$）、{}", pre(a), pre(a), pre(a), theta_range(0, 6)),
            format!("{main} = {}{trig}", cn(a4)),
        ),
        show("$\\sin^2\\theta\\cos^2\\theta=\\frac{\\sin^2 2\\theta}{4}=\\frac{1-\\cos 4\\theta}{8}$ と次数を下げて", format!("{trig} = \\left[\\frac{{\\theta}}{{8}}-\\frac{{\\sin 4\\theta}}{{32}}\\right]_0^{{\\frac{{\\pi}}{{2}}}} = \\frac{{\\pi}}{{16}}")),
        show("よって", format!("V = {kp}\\cdot {} = {}", tex(&simp(rat(a4, 16) * pi())), tex(&value))),
    ];
    Ok(app(statement, value, steps, num(2) * pi() * integral(x() * f, 'x', zero(), num(a))))
}

// ---------- lengths ----------

fn log_curve_length(p: &Params) -> Result<Built, String> {
    let (iv, ex) = (p.i("iv"), p.i("exp") == 1);
    // x² + 1 = t²
    let ends = |k: i128| match k {
        0 => (sqrt(num(3)), qi(2)),
        1 => (num(2) * sqrt(num(2)), qi(3)),
        2 => (sqrt(num(15)), qi(4)),
        3 => (rat(3, 4), q(5, 4)),
        _ => (rat(4, 3), q(5, 3)),
    };
    let (i, j) = [(0, 1), (0, 2), (1, 2), (3, 4)][iv as usize];
    let ((x0, t0), (x1, t1)) = (ends(i), ends(j));
    let r = |t: Q| (t - qi(1)) / (t + qi(1));
    let value = simp(add(vec![nq(t1 - t0), rat(1, 2) * ln(nq(r(t1) / r(t0)))]));
    let (lo, hi) = if ex {
        let lg = |k: i128| match k {
            0 => rat(1, 2) * ln(num(3)),
            1 => rat(3, 2) * ln(num(2)),
            2 => rat(1, 2) * ln(num(15)),
            3 => ln(rat(3, 4)),
            _ => ln(rat(4, 3)),
        };
        (simp(lg(i)), simp(lg(j)))
    } else {
        (x0, x1)
    };
    let (lot, hit) = (tex(&lo), tex(&hi));
    let (curve, integrand, f) = if ex {
        ("e^x", "\\sqrt{1+e^{2x}}".to_string(), exp(x()))
    } else {
        ("\\log x", "\\frac{\\sqrt{x^2+1}}{x}".to_string(), ln(x()))
    };
    let statement = format!("曲線 $y={curve}\\ \\left({lot}\\le x\\le {hit}\\right)$ の長さを求めよ。");
    let (t0t, t1t) = (tex(&nq(t0)), tex(&nq(t1)));
    let l = int(&lo, &hi, &integrand, "x");
    let inner = int(&nq(t0), &nq(t1), "\\frac{t^2}{t^2-1}", "t");
    let steps = vec![
        if ex {
            show("$y'=e^x$ を長さの式 $\\int\\sqrt{1+(y')^2}\\,dx$ に代入する", format!("L = {l}"))
        } else {
            show("$y'=\\frac{1}{x}$ を長さの式 $\\int\\sqrt{1+(y')^2}\\,dx$ に代入する。$x>0$ なので", format!("L = {} = {l}", int(&lo, &hi, "\\sqrt{1+\\frac{1}{x^2}}", "x")))
        },
        if ex {
            show(format!("$t=\\sqrt{{1+e^{{2x}}}}$ とおくと $e^{{2x}}=t^2-1$、$e^{{2x}}\\,dx=t\\,dt$ なので $dx=\\frac{{t}}{{t^2-1}}dt$、$t$ は ${t0t}$ から ${t1t}$ まで"), format!("{l} = {inner}"))
        } else {
            show(format!("$t=\\sqrt{{x^2+1}}$ とおくと $x^2=t^2-1$、$x\\,dx=t\\,dt$ なので $\\frac{{dx}}{{x}}=\\frac{{t}}{{t^2-1}}dt$、$t$ は ${t0t}$ から ${t1t}$ まで"), format!("{l} = {inner}"))
        },
        show("分子の次数を下げて、部分分数に分ける", "\\frac{t^2}{t^2-1} = 1+\\frac{1}{t^2-1} = 1+\\frac{1}{2}\\left(\\frac{1}{t-1}-\\frac{1}{t+1}\\right)"),
        show("積分して端点を代入する", format!("{inner} = \\left[t+\\frac{{1}}{{2}}\\log\\frac{{t-1}}{{t+1}}\\right]_{{{t0t}}}^{{{t1t}}} = {} + \\frac{{1}}{{2}}\\left(\\log {} - \\log {}\\right)", tex(&nq(t1 - t0)), tex(&nq(r(t1))), tex(&nq(r(t0))))),
        show("log をまとめると", format!("L = {}", tex(&value))),
    ];
    let expr = integral(sqrt(add(vec![one(), powi(f.deriv('x'), 2)])), 'x', lo, hi);
    Ok(app(statement, value, steps, expr))
}

fn log_cosine(p: &Params) -> Result<Built, String> {
    let (phi, use_sin) = (p.i("phi"), p.i("sin") == 1);
    let (s, ratio, note, value) = match phi {
        2 => (rat(1, 2), "3", "", rat(1, 2) * ln(num(3))),
        3 => (rat(1, 2) * sqrt(num(2)), "(3+2\\sqrt{2})", "$3+2\\sqrt{2}=(1+\\sqrt{2})^2$ なので、", ln(add(vec![one(), sqrt(num(2))]))),
        _ => (rat(1, 2) * sqrt(num(3)), "(7+4\\sqrt{3})", "$7+4\\sqrt{3}=(2+\\sqrt{3})^2$ なので、", ln(add(vec![num(2), sqrt(num(3))]))),
    };
    let (lo, hi, main, other, deriv, f) = if use_sin {
        (pik(6 - phi), pik(6), "\\sin", "\\cos", "\\frac{\\cos x}{\\sin x}", ln(sin(x())))
    } else {
        (zero(), pik(phi), "\\cos", "\\sin", "-\\frac{\\sin x}{\\cos x}", ln(cos(x())))
    };
    let statement = format!("曲線 $y=\\log({main} x)\\ \\left({}\\le x\\le {}\\right)$ の長さを求めよ。", tex(&lo), tex(&hi));
    let l = int(&lo, &hi, &format!("\\frac{{1}}{{{main} x}}"), "x");
    let inner = int(&zero(), &s, "\\frac{1}{1-t^2}", "t");
    let mut steps = vec![
        show(format!("$y'={deriv}$ なので、$\\sin^2x+\\cos^2x=1$ から"), format!("1+\\left({deriv}\\right)^2 = \\frac{{1}}{{{main}^2 x}}")),
        show(format!("区間で ${main} x>0$ なので根号が外れて"), format!("L = {l}")),
        show(
            format!("分母・分子に ${main} x$ を掛け、$t={other} x$ とおく（$dt={}{main} x\\,dx${}）", if use_sin { "-" } else { "" }, if use_sin { " で、区間の向きが入れかわる" } else { "" }),
            format!("{l} = {} = {inner}", int(&lo, &hi, &format!("\\frac{{{main} x}}{{1-{other}^2 x}}"), "x")),
        ),
        show("部分分数に分ける", "\\frac{1}{1-t^2} = \\frac{1}{2}\\left(\\frac{1}{1+t}+\\frac{1}{1-t}\\right)"),
        show("積分して端点を代入する", format!("{inner} = \\frac{{1}}{{2}}\\left[\\log\\frac{{1+t}}{{1-t}}\\right]_0^{{{}}} = \\frac{{1}}{{2}}\\log{}{ratio}", tex(&s), if phi == 2 { " " } else { "" })),
    ];
    if phi != 2 {
        steps.push(show(format!("{note}整理すると"), format!("L = {}", tex(&value))));
    }
    let expr = integral(sqrt(add(vec![one(), powi(f.deriv('x'), 2)])), 'x', lo, hi);
    Ok(app(statement, value, steps, expr))
}
