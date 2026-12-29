//! 技巧のうち、不定積分のまま書き切れる細分類。置き換え・部分積分・部分分数を
//! 続けて使い、最後に x の式へ戻す。系統は既存のものに属する。
use super::reverse::gcd_int;
use super::{def, points, Def, ALL, POSITIVE};
use crate::expr::*;
use crate::model::*;

pub fn defs() -> Vec<Def> {
    vec![
        def("trig_odd_power", "reciprocal_cos", || grid(&[("c", vec![1, 2, 3])]), || params(&[("c", 1)]), reciprocal_cos),
        def("trig_odd_power", "conjugate", || grid(&[("s", vec![1, -1]), ("c", vec![1, 2, 3])]), || params(&[("s", 1), ("c", 1)]), conjugate),
        def("half_angle", "log_value", || grid(&[("p", vec![1, 2, 3]), ("q", vec![1, 2, 3]), ("c", vec![1, 2])]).into_iter().filter(|p| gcd_int(p.i("p"), p.i("q")) == 1).collect(), || params(&[("p", 1), ("q", 1), ("c", 1)]), half_log),
        def("half_angle", "perfect_square", || grid(&[("code", (0..PERFECT.len() as i128).collect()), ("c", vec![1, 2])]), || params(&[("code", 0), ("c", 1)]), perfect_square),
        def("substitution_rewrite", "linear_quotient", || grid(&[("k", vec![1, 2, 3, -1, -2]), ("n", vec![2, 3, 4])]), || params(&[("k", 1), ("n", 3)]), linear_quotient),
        def("root_substitution", "root_ratio", || grid(&[("kind", vec![0, 1]), ("k", vec![1, 2, 3])]).into_iter().filter(|p| p.i("kind") != 0 || p.i("k") < 3).collect(), || params(&[("kind", 0), ("k", 1)]), root_ratio),
        def("root_substitution", "euler", || grid(&[("m", vec![1, 2, 3, 4, 5, -1, -2, -4]), ("c", vec![1, 2])]), || params(&[("m", 1), ("c", 1)]), euler),
        def("root_substitution", "root_square", || grid(&[("a", vec![1, 2, 3]), ("c", vec![1, 2])]), || params(&[("a", 1), ("c", 1)]), root_square),
        def("root_substitution", "exp_root_log", || grid(&[("k", vec![1, 2, 3]), ("c", vec![1, 2])]), || params(&[("k", 1), ("c", 1)]), exp_root_log),
        def("exponential_hyperbolic", "log_root_parts", || grid(&[("m", vec![1, 2, 3, 4])]), || params(&[("m", 1)]), log_root_parts),
    ]
}

// ---------- helpers ----------

pub fn cn(c: i128) -> String {
    coef(&num(c))
}
/// c·(body): no bracket when the coefficient is 1.
pub fn scaled(c: &Expr, body: &str) -> String {
    let c = coef(c);
    if c.is_empty() { body.to_string() } else { format!("{c}\\left({body}\\right)") }
}
pub fn domain(cond: &str) -> String {
    format!("次の不定積分を求めよ。ただし ${cond}$ とする。")
}
fn half_x() -> Expr {
    rat(1, 2) * x()
}
/// "+k" or "-k"
pub fn plus(k: i128) -> String {
    if k < 0 { format!("{k}") } else { format!("+{k}") }
}
pub fn with_c(e: &Expr) -> String {
    format!("{} + C", tex(e))
}

// ---------- trigonometric ----------

fn reciprocal_cos(p: &Params) -> Result<Built, String> {
    let c = p.i("c");
    let f = num(c) / cos(x());
    let raw = add(vec![nq(q(c, 2)) * ln_abs(one() + sin(x())), nq(q(-c, 2)) * ln_abs(one() - sin(x()))]);
    let fin = nq(q(c, 2)) * ln((one() + sin(x())) / (one() - sin(x())));
    let steps = vec![
        show("分母・分子に $\\cos x$ を掛ける", format!("{} = {}", tex(&f), tex(&(num(c) * cos(x()) / (one() - powi(sin(x()), 2)))))),
        show("$t=\\sin x$ とおくと $dt=\\cos x\\,dx$ で、部分分数に分ける", format!("{} = \\int \\frac{{{c}}}{{1-t^2}}\\,dt = {}\\int\\left(\\frac{{1}}{{1+t}}+\\frac{{1}}{{1-t}}\\right)dt", indef_tex(&f, "x"), coef(&rat(c, 2)))),
        show("積分して $t=\\sin x$ に戻す", with_c(&raw)),
        say("$1+\\sin x>0$、$1-\\sin x>0$ なので、log をまとめて絶対値を外せる。"),
    ];
    Ok(indefinite(f, steps, raw, fin, &points(|v| v.cos().abs() > 0.1)))
}

fn conjugate(p: &Params) -> Result<Built, String> {
    let (s, c) = (p.i("s"), p.i("c"));
    let f = num(c) / (one() + num(s) * sin(x()));
    // c(1 - s sin x)/cos²x → c tan x - cs/cos x
    let big = add(vec![num(c) * tan(x()), num(-s * c) / cos(x())]);
    let cos2 = powi(cos(x()), 2);
    let steps = vec![
        show(
            format!("分母・分子に $1{}\\sin x$ を掛けると、分母は $1-\\sin^2x=\\cos^2x$", if s > 0 { "-" } else { "+" }),
            format!("{} = {}", tex(&f), tex(&add(vec![num(c) / cos2.clone(), num(-s * c) * sin(x()) / cos2]))),
        ),
        show("$(\\tan x)'=\\frac{1}{\\cos^2 x}$、$\\left(\\frac{1}{\\cos x}\\right)'=\\frac{\\sin x}{\\cos^2 x}$ を使って積分する", format!("{} = {}", indef_tex(&f, "x"), with_c(&big))),
    ];
    Ok(indefinite(f, steps, big.clone(), big, &points(|v| v.cos().abs() > 0.1)))
}

pub const HALF: &str = "$t=\\tan\\frac{x}{2}$ とおくと $\\sin x=\\frac{2t}{1+t^2}$、$\\cos x=\\frac{1-t^2}{1+t^2}$、$dx=\\frac{2}{1+t^2}dt$";

fn half_log(p: &Params) -> Result<Built, String> {
    // c/(p + q sin x + p cos x) → c dt/(p + q t)
    let (pp, qq, c) = (p.i("p"), p.i("q"), p.i("c"));
    let f = num(c) / add(vec![num(pp), num(qq) * sin(x()), num(pp) * cos(x())]);
    let g = |v: Expr| add(vec![num(qq) * v, num(pp)]);
    let big = nq(q(c, qq)) * ln_abs(g(tan(half_x())));
    let steps = vec![
        show(HALF, format!("{} = \\int \\frac{{{}}}{{{}(1+t^2)+{}t+{}(1-t^2)}}\\,dt = \\int \\frac{{{c}}}{{{}}}\\,dt", indef_tex(&f, "x"), 2 * c, cn(pp), 2 * qq, cn(pp), tex(&g(t())))),
        show("$t$ の一次式の逆数なので", format!("\\int \\frac{{{c}}}{{{}}}\\,dt = {}", tex(&g(t())), with_c(&(nq(q(c, qq)) * ln_abs(g(t())))))),
        show("$t$ を戻すと", with_c(&big)),
    ];
    Ok(indefinite(f, steps, big.clone(), big, &points(move |v| (pp as f64 + qq as f64 * (v / 2.0).tan()).abs() > 0.1 && v.abs() < 3.0)))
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
    let g = |v: Expr| poly_in(v, &[(qi(m), 1), (qi(n), 0)]);
    let quad = poly_in(t(), &[(qi(a - pc), 2), (qi(2 * qs), 1), (qi(a + pc), 0)]);
    let red = nq(kk) / powi(g(t()), 2);
    let of = |v: Expr| nq(-kk / qi(m)) / g(v);
    let big = of(tan(half_x()));
    let steps = vec![
        show(HALF, format!("{} = \\int \\frac{{{}}}{{{}}}\\,dt", indef_tex(&f, "x"), 2 * c, tex(&quad))),
        show("分母は完全平方になる", format!("\\frac{{{}}}{{{}}} = {}", 2 * c, tex(&quad), tex(&red))),
        show("$t$ で積分する", format!("{} = {}", indef_tex(&red, "t"), with_c(&of(t())))),
        show("$t$ を戻すと", with_c(&big)),
    ];
    Ok(indefinite(f, steps, big.clone(), big, &points(move |v| (m as f64 * (v / 2.0).tan() + n as f64).abs() > 0.1 && v.abs() < 3.0)))
}

// ---------- substitution ----------

fn linear_quotient(p: &Params) -> Result<Built, String> {
    let (k, n) = (p.i("k"), p.i("n"));
    let u = lin(1, k);
    let f = x() / powi(u.clone(), n);
    let of = |v: Expr| {
        if n == 2 {
            add(vec![ln_abs(v.clone()), num(k) / v])
        } else {
            add(vec![nq(q(-1, n - 2)) / powi(v.clone(), n - 2), nq(q(k, n - 1)) / powi(v, n - 1)])
        }
    };
    let raw = of(u.clone());
    let fin = if n == 2 { raw.clone() } else { num(-1) * lin(n - 1, k) / (num((n - 1) * (n - 2)) * powi(u.clone(), n - 1)) };
    let integrand_t = add(vec![one() / powi(t(), n - 1), num(-k) / powi(t(), n)]);
    let steps = vec![
        show(format!("$t={}$ とおくと $x=t{}$、$dx=dt$", tex(&u), plus(-k)), format!("{} = \\int \\frac{{t{}}}{{t^{{{n}}}}}\\,dt = \\int \\left({}\\right) dt", indef_tex(&f, "x"), plus(-k), tex(&integrand_t))),
        show("項ごとに積分する", format!("\\int \\left({}\\right) dt = {}", tex(&integrand_t), with_c(&of(t())))),
        show("$t$ を戻すと", with_c(&raw)),
    ];
    Ok(indefinite(f, steps, raw, fin, &points(move |v| (v + k as f64).abs() > 0.1)))
}

// ---------- integration by parts with another technique ----------

// ---------- rational and irrational functions ----------

fn root_ratio(p: &Params) -> Result<Built, String> {
    let (kind, k) = (p.i("kind"), p.i("k"));
    let g = |v: Expr| add(vec![v, num(k)]);
    let s = sqrt(x());
    let (top, split, of): (Expr, String, Box<dyn Fn(Expr, Expr) -> Expr>) = if kind == 0 {
        (
            num(2) * powi(t(), 2),
            format!("2t-{}+\\frac{{{}}}{{t+{k}}}", 2 * k, 2 * k * k),
            Box::new(move |v: Expr, v2: Expr| add(vec![v2, num(-2 * k) * v.clone(), num(2 * k * k) * ln(add(vec![v, num(k)]))])),
        )
    } else {
        (
            num(2) * t(),
            format!("2-\\frac{{{}}}{{t+{k}}}", 2 * k),
            Box::new(move |v: Expr, _| add(vec![num(2) * v.clone(), num(-2 * k) * ln(add(vec![v, num(k)]))])),
        )
    };
    let f = if kind == 0 { s.clone() / g(s.clone()) } else { one() / g(s.clone()) };
    let big = of(s, x());
    let quotient = tex(&(top / g(t())));
    let steps = vec![
        show("$t=\\sqrt{x}$ とおくと $x=t^2$、$dx=2t\\,dt$", format!("{} = \\int {quotient}\\,dt", indef_tex(&f, "x"))),
        show("割り算をして分子の次数を下げる", format!("{quotient} = {split}")),
        show("$t+k>0$ なので".replace('k', &k.to_string()), format!("\\int \\left({split}\\right) dt = {}", with_c(&of(t(), powi(t(), 2))))),
        show("$t$ を戻すと", with_c(&big)),
    ];
    Ok(indefinite(f, steps, big.clone(), big, &points(POSITIVE)))
}

fn euler(p: &Params) -> Result<Built, String> {
    let (m, c) = (p.i("m"), p.i("c"));
    let root = sqrt(add(vec![powi(x(), 2), num(m)]));
    let f = num(c) / root.clone();
    let inner = add(vec![x(), root.clone()]);
    let big = num(c) * if m > 0 { ln(inner) } else { ln_abs(inner) };
    let rt = tex(&root);
    let steps = vec![
        show(
            format!("$t=x+{rt}$ とおくと $\\frac{{dt}}{{dx}}=1+\\frac{{x}}{{{rt}}}=\\frac{{t}}{{{rt}}}$ なので $\\frac{{dx}}{{{rt}}}=\\frac{{dt}}{{t}}$"),
            format!("{} = \\int \\frac{{{c}}}{{t}}\\,dt = {}\\log|t| + C", indef_tex(&f, "x"), cn(c)),
        ),
        if m > 0 {
            show(format!("${rt}>|x|$ より $t>0$ なので、絶対値を外して $t$ を戻すと"), with_c(&big))
        } else {
            show("$x<0$ のとき $t<0$ なので、絶対値を付けたまま $t$ を戻すと", with_c(&big))
        },
    ];
    let lo = (-m) as f64;
    Ok(indefinite(f, steps, big.clone(), big, &points(move |v| v * v > lo + 0.05)))
}

fn root_square(p: &Params) -> Result<Built, String> {
    let (a, c) = (p.i("a"), p.i("c"));
    let a2 = a * a;
    let root = sqrt(add(vec![powi(x(), 2), num(a2)]));
    let f = num(c) * root.clone();
    let half = nq(q(c, 2));
    let inner = add(vec![x(), root.clone()]);
    let xr = x() * root.clone();
    let fin = half.clone() * add(vec![xr.clone(), num(a2) * ln(inner.clone())]);
    let raw = half.clone() * add(vec![xr.clone(), num(a2) * ln(inner.clone() / num(a))]);
    let rt = tex(&root);
    let (ca, ca2) = (cn(a), cn(a2));
    let lead = cn(c * a2);
    let u_tex = if a == 1 { format!("\\log\\left(x+{rt}\\right)") } else { format!("\\log\\frac{{x+{rt}}}{{{a}}}") };
    let scale = |v: &str| if a == 1 { v.to_string() } else { format!("{ca}\\cdot {v}") };
    let steps = vec![
        show(
            format!("$x={}$ とおくと $dx={}\\,du$、${rt}={}$ なので", scale("\\frac{e^u-e^{-u}}{2}"), scale("\\frac{e^u+e^{-u}}{2}"), scale("\\frac{e^u+e^{-u}}{2}")),
            format!("{} = {lead}\\int \\left(\\frac{{e^u+e^{{-u}}}}{{2}}\\right)^2 du", indef_tex(&f, "x")),
        ),
        show("展開して積分する", "\\int \\frac{e^{2u}+2+e^{-2u}}{4}\\,du = \\frac{e^{2u}-e^{-2u}}{8}+\\frac{u}{2} + C"),
        show(
            format!("$x+{rt}={ca}e^u$ より $u={u_tex}$。また"),
            format!("\\frac{{e^{{2u}}-e^{{-2u}}}}{{8}} = \\frac{{1}}{{2}}\\cdot\\frac{{e^u-e^{{-u}}}}{{2}}\\cdot\\frac{{e^u+e^{{-u}}}}{{2}} = {}", tex(&(xr.clone() / num(2 * a2)))),
        ),
        show("$x$ に戻すと", with_c(&raw)),
    ];
    let r = one() / root.clone();
    let parts = powi(x(), 2) / root.clone();
    let base = indef_tex(&root, "x");
    let alt = vec![
        show(format!("$I={base}$ とおき、$1=(x)'$ とみて部分積分する"), format!("I = {} - {}", tex(&xr), indef_tex(&parts, "x"))),
        show(format!("${}={rt}-\\frac{{{a2}}}{{{rt}}}$ を使うと、右辺に $I$ が現れる", tex(&parts)), format!("I = {} - I + {ca2}{} \\quad\\text{{より}}\\quad 2I = {} + {ca2}{}", tex(&xr), indef_tex(&r, "x"), tex(&xr), indef_tex(&r, "x"))),
        show(format!("$t=x+{rt}$ とおくと $\\frac{{dx}}{{{rt}}}=\\frac{{dt}}{{t}}$、$t>0$ なので"), format!("{} = \\log\\left(x+{rt}\\right) + C", indef_tex(&r, "x"))),
        show(if c == 1 { "よって".to_string() } else { format!("$I$ を求めて ${c}$ 倍すると") }, with_c(&fin)),
    ];
    let th = scale("\\tan\\theta");
    let tangent = vec![
        show(format!("$x={th}$（$-\\frac{{\\pi}}{{2}}<\\theta<\\frac{{\\pi}}{{2}}$）とおくと ${rt}=\\frac{{{a}}}{{\\cos\\theta}}$、$dx=\\frac{{{a}}}{{\\cos^{{2}}\\theta}}\\,d\\theta$ なので"), format!("{} = {lead}\\int \\frac{{1}}{{\\cos^{{3}}\\theta}} \\, d\\theta", indef_tex(&f, "x"))),
        show("$\\frac{1}{\\cos^{3}\\theta}=\\frac{\\cos\\theta}{(1-\\sin^{2}\\theta)^{2}}$ なので、$t=\\sin\\theta$ とおくと", "\\int \\frac{1}{\\cos^{3}\\theta} \\, d\\theta = \\int \\frac{1}{(1-t^{2})^{2}} \\, dt"),
        show("$\\frac{1}{1-t^{2}}=\\frac{1}{2}\\left(\\frac{1}{1-t}+\\frac{1}{1+t}\\right)$ を2乗して", "\\frac{1}{(1-t^{2})^{2}} = \\frac{1}{4}\\left\\{\\frac{1}{(1-t)^{2}}+\\frac{1}{(1+t)^{2}}+\\frac{1}{1-t}+\\frac{1}{1+t}\\right\\}"),
        show("積分すると", "\\int \\frac{1}{(1-t^{2})^{2}} \\, dt = \\frac{t}{2(1-t^{2})}+\\frac{1}{4}\\log\\frac{1+t}{1-t} + C"),
        show(
            format!("$t=\\sin\\theta=\\frac{{x}}{{{rt}}}$ を戻すと"),
            format!("\\frac{{t}}{{1-t^{{2}}}} = {}, \\quad \\frac{{1+t}}{{1-t}} = {}", tex(&(xr.clone() / num(a2))), if a == 1 { format!("\\left(x+{rt}\\right)^{{2}}") } else { format!("\\frac{{\\left(x+{rt}\\right)^{{2}}}}{{{a2}}}") }),
        ),
        show("よって、定数の差を $C$ に含めると", with_c(&fin)),
    ];
    Ok(indefinite(f, steps, raw, fin, &points(ALL)).alt(alt).alt_with_key(format!("$x^{{2}}+{a2}$ があるので、$x={th}$ とおく"), tangent))
}

fn exp_root(p: &Params, split: bool) -> Result<Built, String> {
    let (k, c) = (p.i("k"), p.i("c"));
    let k2 = k * k;
    let root = sqrt(add(vec![exp(x()), num(k2)]));
    let f = if split { num(c) * root.clone() } else { num(c) / root.clone() };
    let of = |v: Expr| {
        let log = ln((v.clone() - num(k)) / (v.clone() + num(k)));
        if split { add(vec![num(2 * c) * v, num(c * k) * log]) } else { nq(q(c, k)) * log }
    };
    let big = of(root.clone());
    let rt = tex(&root);
    let body = if split { format!("\\frac{{{}t^2}}{{t^2-{k2}}}", 2 * c) } else { format!("\\frac{{{}}}{{t^2-{k2}}}", 2 * c) };
    let mut steps = vec![show(
        format!("$t={rt}$ とおくと $e^x=t^2-{k2}$、$e^x\\,dx=2t\\,dt$ なので $dx=\\frac{{2t}}{{t^2-{k2}}}dt$"),
        format!("{} = \\int {body}\\,dt", indef_tex(&f, "x")),
    )];
    let top = if split { 2 * c * k2 } else { 2 * c };
    if split {
        steps.push(show("分子の次数を下げる", format!("{body} = {}+\\frac{{{top}}}{{t^2-{k2}}}", 2 * c)));
    }
    steps.push(show("部分分数に分ける", format!("\\frac{{{top}}}{{t^2-{k2}}} = {}", scaled(&nq(q(top, 2 * k)), &format!("\\frac{{1}}{{t-{k}}}-\\frac{{1}}{{t+{k}}}")))));
    steps.push(show(format!("$t>{k}$ なので絶対値は不要で"), format!("\\int {body}\\,dt = {}", with_c(&of(t())))));
    steps.push(show("$t$ を戻すと", with_c(&big)));
    Ok(indefinite(f, steps, big.clone(), big, &points(ALL)))
}
fn exp_root_log(p: &Params) -> Result<Built, String> {
    exp_root(p, false)
}

fn log_root_parts(p: &Params) -> Result<Built, String> {
    let m = p.i("m");
    let root = sqrt(add(vec![powi(x(), 2), num(m)]));
    let f = ln(add(vec![x(), root.clone()]));
    let big = add(vec![x() * f.clone(), num(-1) * root.clone()]);
    let rt = tex(&root);
    let rest = x() / root;
    let steps = vec![
        show(
            format!("$\\left(\\log\\left(x+{rt}\\right)\\right)'=\\frac{{1}}{{{rt}}}$ に注意し、$1=(x)'$ とみて部分積分する"),
            format!("{} = {} - {}", indef_tex(&f, "x"), tex(&(x() * f.clone())), indef_tex(&rest, "x")),
        ),
        show(format!("$\\left({rt}\\right)'={}$ なので", tex(&rest)), with_c(&big)),
    ];
    Ok(indefinite(f, steps, big.clone(), big, &points(ALL)))
}
