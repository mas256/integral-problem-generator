//! 部分積分と置換の両方に、部分分数・同型出現・割り算などをもう一つ重ねる積分（Lv5）。
//! 系統は既存のものに属する。
use super::antiderivative::{cn, domain, scaled, with_c};
use super::combined::{int, simp};
use super::reverse::gcd_int;
use super::{def, points, Def, ALL, POSITIVE};
use crate::expr::*;
use crate::model::*;

pub fn defs() -> Vec<Def> {
    vec![
        def("parts_with_substitution", "cube_log_over_root", || grid(&[("a", vec![1, 2, 3]), ("c", vec![1, 2, 3])]), || params(&[("a", 1), ("c", 1)]), cube_log_over_root),
        def("parts_with_substitution", "log_over_root", || grid(&[("a", vec![1, 2, 3]), ("c", vec![1, 2, 3])]), || params(&[("a", 1), ("c", 1)]), log_over_root),
        def("parts_with_substitution", "log_over_square_root", || grid(&[("m", vec![1, 2, 3, 4]), ("s", vec![1, 2])]), || params(&[("m", 1), ("s", 1)]), log_over_square_root),
        def("parts_with_substitution", "x_exp_times_root", || grid(&[("k", vec![1, 2, 3]), ("c", vec![1, 3])]), || params(&[("k", 1), ("c", 3)]), x_exp_times_root),
        def("parts_with_substitution", "x_exp_over_cube", || grid(&[("a", vec![1, 2, 3]), ("c", vec![1, 2, 4])]), || params(&[("a", 1), ("c", 2)]), x_exp_over_cube),
        def("parts_with_substitution", "log_exp_over_square", || grid(&[("a", vec![1, 2, 3]), ("c", vec![1, 2, 4])]), || params(&[("a", 1), ("c", 2)]), log_exp_over_square),
        def("parts_with_substitution", "x_sine_over_cos_fourth", || grid(&[("cos", vec![1, 0]), ("c", vec![1, 2, 3, 6])]), || params(&[("cos", 1), ("c", 3)]), x_sine_over_cos_fourth),
        def("parts_with_substitution", "log_two_roots", || grid(&[("a", vec![1, 2, 3, 4]), ("c", vec![1, 2, 4])]), || params(&[("a", 1), ("c", 2)]), log_two_roots),
        def("parts_with_substitution", "log_quadratic_over_fourth", || grid(&[("a", vec![1, 2]), ("iv", vec![0, 1, 2]), ("c", vec![1, 3])]), || params(&[("a", 1), ("iv", 1), ("c", 3)]), log_quadratic_over_fourth),
        def("trig_odd_power", "square_over_cube", || grid(&[("cos", vec![1, 0]), ("c", vec![1, 2, 4])]), || params(&[("cos", 1), ("c", 1)]), square_over_cube),
        def("exponential_hyperbolic", "log_root_over_fourth", || grid(&[("a", vec![1, 2]), ("c", vec![1, 2, 3, 6])]), || params(&[("a", 1), ("c", 6)]), log_root_over_fourth),
        def("exponential_hyperbolic", "cube_log_root", || grid(&[("m", vec![1, 2, 3, 4]), ("c", vec![1, 2, 4])]), || params(&[("m", 1), ("c", 1)]), cube_log_root),
        def("exponential_hyperbolic", "x_log_root_squared", || grid(&[("m", vec![1, 2, 3, 4]), ("c", vec![1, 2, 4])]), || params(&[("m", 1), ("c", 1)]), x_log_root_squared),
        def("root_substitution", "composed_root", || grid(&[("kind", vec![0, 1, 2, 3]), ("m", vec![1, 2, 3, 4]), ("c", vec![1, 2])]), || params(&[("kind", 0), ("m", 1), ("c", 1)]), composed_root),
        def("exp_trig_cyclic", "square_after_substitution", || grid(&[("kind", vec![0, 1]), ("s", vec![1, -1]), ("cos", vec![0, 1]), ("c", vec![1, 2])]), || params(&[("kind", 0), ("s", 1), ("cos", 0), ("c", 1)]), square_after_substitution),
    ]
}

// ---------- helpers ----------

fn root(m: i128) -> Expr {
    sqrt(add(vec![powi(x(), 2), num(m)]))
}
/// log((v-a)/(v+a))
fn pair(v: &Expr, a: i128) -> Expr {
    ln((v.clone() - num(a)) / (v.clone() + num(a)))
}
/// ∫ g dx = F + C
fn done(g: &Expr, big: &Expr) -> String {
    format!("{} = {}", indef_tex(g, "x"), with_c(big))
}
/// ∫ f dx = first ± k∫ rest dx
fn split(f: &Expr, first: &Expr, k: &Expr, minus: bool, rest: &Expr) -> String {
    format!("{} = {} {} {}{}", indef_tex(f, "x"), tex(first), if minus { "-" } else { "+" }, coef(k), indef_tex(rest, "x"))
}
/// 1/(t²-a²) in partial fractions
fn difference_step(a: i128) -> Step {
    show(
        "部分分数に分ける",
        format!("\\frac{{1}}{{t^2-{}}} = {}", a * a, scaled(&rat(1, 2 * a), &format!("\\frac{{1}}{{t-{a}}}-\\frac{{1}}{{t+{a}}}"))),
    )
}
/// t = √(x²+a²), dx/x = t dt/(t²-a²)
fn root_intro(a: i128) -> String {
    let a2 = a * a;
    format!("$t={}$ とおくと $x^2=t^2-{a2}$、$x\\,dx=t\\,dt$ なので $\\frac{{dx}}{{x}}=\\frac{{t}}{{t^2-{a2}}}dt$", tex(&root(a2)))
}
fn log_root(m: i128) -> Expr {
    ln(add(vec![x(), root(m)]))
}
/// (log(x+√(x²+m)))' = 1/√(x²+m)
fn log_root_rule(m: i128) -> String {
    format!("$\\left({}\\right)'=\\frac{{1}}{{{}}}$", tex(&log_root(m)), tex(&root(m)))
}

// ---------- log x with a root ----------

fn cube_log_over_root(p: &Params) -> Result<Built, String> {
    // c x³ log x/(x²+a²)^{3/2}; ∫x³/r³ dx = r + a²/r = (x²+2a²)/r
    let (a, c) = (p.i("a"), p.i("c"));
    let a2 = a * a;
    let r = root(a2);
    let rt = tex(&r);
    let cube = pow(add(vec![powi(x(), 2), num(a2)]), q(3, 2));
    let g = powi(x(), 3) / cube.clone();
    let f = num(c) * powi(x(), 3) * ln(x()) / cube;
    let big_g = add(vec![powi(x(), 2), num(2 * a2)]) / r.clone();
    let rest = add(vec![powi(x(), 2), num(2 * a2)]) / (x() * r.clone());
    let first = num(c) * big_g.clone() * ln(x());
    let raw = add(vec![first.clone(), num(-c) * r.clone(), num(-c * a) * pair(&r, a)]);
    let two = 2 * a2;
    let steps = vec![
        show(
            format!("まず $\\log x$ 以外の部分を積分する。$t={rt}$ とおくと $x^2=t^2-{a2}$、$x\\,dx=t\\,dt$ なので"),
            format!("{} = \\int \\frac{{t^2-{a2}}}{{t^2}}\\,dt = t+\\frac{{{a2}}}{{t}} + C = {}", indef_tex(&g, "x"), with_c(&big_g)),
        ),
        show("これを積分する側、$\\log x$ を微分する側にして部分積分する", split(&f, &first, &num(c), true, &rest)),
        show(format!("もう一度 $t={rt}$ とおくと $\\frac{{dx}}{{x}}=\\frac{{t}}{{t^2-{a2}}}dt$、$x^2+{two}=t^2+{a2}$ なので"), format!("{} = \\int \\frac{{t^2+{a2}}}{{t^2-{a2}}}\\,dt = \\int\\left(1+\\frac{{{two}}}{{t^2-{a2}}}\\right)dt", indef_tex(&rest, "x"))),
        difference_step(a),
        show(format!("$t>{a}$ なので絶対値は不要で、$t$ を戻すと"), done(&rest, &add(vec![r.clone(), num(a) * pair(&r, a)]))),
        show("合わせると", with_c(&raw)),
    ];
    Ok(indefinite(f, steps, raw.clone(), raw, &points(POSITIVE)))
}

fn log_over_root(p: &Params) -> Result<Built, String> {
    // c x log x/√(x²+a²)
    let (a, c) = (p.i("a"), p.i("c"));
    let a2 = a * a;
    let r = root(a2);
    let f = num(c) * x() * ln(x()) / r.clone();
    let first = num(c) * r.clone() * ln(x());
    let rest = r.clone() / x();
    let raw = add(vec![first.clone(), num(-c) * r.clone(), rat(-c * a, 2) * pair(&r, a)]);
    let steps = vec![
        show(
            format!("$\\left({0}\\right)'=\\frac{{x}}{{{0}}}$ を積分する側、$\\log x$ を微分する側にして部分積分する", tex(&r)),
            split(&f, &first, &num(c), true, &rest),
        ),
        show(root_intro(a), format!("{} = \\int \\frac{{t^2}}{{t^2-{a2}}}\\,dt = \\int\\left(1+\\frac{{{a2}}}{{t^2-{a2}}}\\right)dt", indef_tex(&rest, "x"))),
        difference_step(a),
        show(format!("$t>{a}$ なので絶対値は不要で、$t$ を戻すと"), done(&rest, &add(vec![r.clone(), rat(a, 2) * pair(&r, a)]))),
        show("合わせると", with_c(&raw)),
    ];
    Ok(indefinite(f, steps, raw.clone(), raw, &points(POSITIVE)))
}

fn log_over_square_root(p: &Params) -> Result<Built, String> {
    // s·m log x/(x²√(x²+m)); ∫dx/(x²r) = -r/(m x)
    let (m, s) = (p.i("m"), p.i("s"));
    let r = root(m);
    let rt = tex(&r);
    let g = one() / (powi(x(), 2) * r.clone());
    let c = m * s;
    let f = num(c) * ln(x()) / (powi(x(), 2) * r.clone());
    let rx = r.clone() / x();
    let first = num(-s) * r.clone() * ln(x()) / x();
    let rest = r.clone() / powi(x(), 2);
    let raw = add(vec![first.clone(), num(-s) * rx.clone(), num(s) * log_root(m)]);
    let fin = add(vec![num(s) * log_root(m), num(-s) * r.clone() * add(vec![ln(x()), one()]) / x()]);
    let mt = if m == 1 { "1+t^2".to_string() } else { format!("1+{m}t^2") };
    let steps = vec![
        show(
            format!("まず $\\log x$ 以外の部分を積分する。$x=\\frac{{1}}{{t}}$ とおくと $dx=-\\frac{{1}}{{t^2}}dt$、${rt}=\\frac{{\\sqrt{{{mt}}}}}{{t}}$ なので"),
            format!("{} = -\\int \\frac{{t}}{{\\sqrt{{{mt}}}}}\\,dt = {}\\sqrt{{{mt}}} + C = {}", indef_tex(&g, "x"), if m == 1 { "-".into() } else { format!("-\\frac{{1}}{{{m}}}") }, with_c(&(rat(-1, m) * rx.clone()))),
        ),
        show("これを積分する側、$\\log x$ を微分する側にして部分積分する", split(&f, &first, &num(s), false, &rest)),
        show(
            format!("$\\left(-\\frac{{1}}{{x}}\\right)'=\\frac{{1}}{{x^2}}$、$\\left({rt}\\right)'=\\frac{{x}}{{{rt}}}$ を使って、もう一度部分積分する"),
            split(&rest, &(num(-1) * rx), &one(), false, &(one() / r.clone())),
        ),
        show(format!("$u=x+{rt}$ とおくと $\\frac{{dx}}{{{rt}}}=\\frac{{du}}{{u}}$、$u>0$ なので"), done(&(one() / r), &log_root(m))),
        show("合わせると", with_c(&raw)),
    ];
    Ok(indefinite(f, steps, raw, fin, &points(POSITIVE)))
}

// ---------- exponentials ----------

fn x_exp_times_root(p: &Params) -> Result<Built, String> {
    // c x eˣ√(eˣ+k²)
    let (k, c) = (p.i("k"), p.i("c"));
    let k2 = k * k;
    let u = add(vec![exp(x()), num(k2)]);
    let r = sqrt(u.clone());
    let rt = tex(&r);
    let cube = pow(u, q(3, 2));
    let f = num(c) * x() * exp(x()) * r.clone();
    let first = rat(2 * c, 3) * x() * cube.clone();
    let part = |v: &Expr, v3: &Expr| add(vec![rat(2, 3) * v3.clone(), num(2 * k2) * v.clone(), num(k2 * k) * pair(v, k)]);
    let raw = add(vec![first.clone(), rat(-4 * c, 9) * cube.clone(), rat(-4 * c * k2, 3) * r.clone(), rat(-2 * c * k2 * k, 3) * pair(&r, k)]);
    let steps = vec![
        show(
            format!("$\\left({}\\right)'=e^x{rt}$ を積分する側、$x$ を微分する側にして部分積分する", tex(&(rat(2, 3) * cube.clone()))),
            split(&f, &first, &rat(2 * c, 3), true, &cube),
        ),
        show(
            format!("$t={rt}$ とおくと $e^x=t^2-{k2}$、$dx=\\frac{{2t}}{{t^2-{k2}}}dt$"),
            format!("{} = \\int \\frac{{2t^4}}{{t^2-{k2}}}\\,dt", indef_tex(&cube, "x")),
        ),
        show("分子の次数を下げる", format!("\\frac{{2t^4}}{{t^2-{k2}}} = 2t^2+{}+\\frac{{{}}}{{t^2-{k2}}}", 2 * k2, 2 * k2 * k2)),
        difference_step(k),
        show(format!("$t>{k}$ なので絶対値は不要で、$t$ を戻すと"), done(&cube, &part(&r, &cube))),
        show("合わせると", with_c(&raw)),
    ];
    Ok(indefinite(f, steps, raw.clone(), raw, &points(ALL)))
}

fn x_exp_over_cube(p: &Params) -> Result<Built, String> {
    // c x eˣ/(eˣ+a)³
    let (a, c) = (p.i("a"), p.i("c"));
    let u = add(vec![exp(x()), num(a)]);
    let f = num(c) * x() * exp(x()) / powi(u.clone(), 3);
    let g = one() / powi(u.clone(), 2);
    let first = rat(-c, 2) * x() / powi(u.clone(), 2);
    let a2 = a * a;
    let part = add(vec![rat(1, a2) * x(), rat(-1, a2) * ln(u.clone()), rat(1, a) / u.clone()]);
    let raw = add(vec![first.clone(), rat(c, 2 * a2) * x(), rat(-c, 2 * a2) * ln(u.clone()), rat(c, 2 * a) / u.clone()]);
    let whole = format!("\\frac{{1}}{{t(t+{a})^2}}");
    let lead = |k: i128| if k == 1 { String::new() } else { format!("\\frac{{1}}{{{k}}}") };
    let steps = vec![
        show(
            format!("$\\left(-\\frac{{1}}{{2(e^x+{a})^2}}\\right)'=\\frac{{e^x}}{{(e^x+{a})^3}}$ を積分する側、$x$ を微分する側にして部分積分する"),
            split(&f, &first, &rat(c, 2), false, &g),
        ),
        show("$t=e^x$ とおくと $dx=\\frac{dt}{t}$", format!("{} = \\int {whole}\\,dt", indef_tex(&g, "x"))),
        show(
            "重複因数を含む部分分数に分ける",
            if a == 1 { format!("{whole} = \\frac{{1}}{{t}}-\\frac{{1}}{{t+1}}-\\frac{{1}}{{(t+1)^2}}") } else { format!("{whole} = {}\\left(\\frac{{1}}{{t}}-\\frac{{1}}{{t+{a}}}\\right)-\\frac{{1}}{{{a}(t+{a})^2}}", lead(a2)) },
        ),
        show("$t>0$ なので絶対値は不要で、$t$ を戻すと（$\\log e^x=x$）", done(&g, &part)),
        show("合わせると", with_c(&raw)),
    ];
    Ok(indefinite(f, steps, raw.clone(), raw, &points(ALL)))
}

fn log_exp_over_square(p: &Params) -> Result<Built, String> {
    // c e^{-2x} log(eˣ+a)
    let (a, c) = (p.i("a"), p.i("c"));
    let a2 = a * a;
    let u = add(vec![exp(x()), num(a)]);
    let e = |k: i128| exp(num(k) * x());
    let f = num(c) * e(-2) * ln(u.clone());
    let first = rat(-c, 2) * e(-2) * ln(u.clone());
    let g = e(-1) / u.clone();
    let part = add(vec![rat(-1, a) * e(-1), rat(-1, a2) * x(), rat(1, a2) * ln(u.clone())]);
    let raw = add(vec![first.clone(), rat(-c, 2 * a) * e(-1), rat(-c, 2 * a2) * x(), rat(c, 2 * a2) * ln(u.clone())]);
    let whole = format!("\\frac{{1}}{{t^2(t+{a})}}");
    let steps = vec![
        show(
            format!("$e^{{-2x}}$ を積分する側、$\\log(e^x+{a})$ を微分する側にして部分積分する"),
            split(&f, &first, &rat(c, 2), false, &g),
        ),
        show("$t=e^x$ とおくと $dx=\\frac{dt}{t}$", format!("{} = \\int {whole}\\,dt", indef_tex(&g, "x"))),
        show(
            "重複因数を含む部分分数に分ける",
            if a == 1 { format!("{whole} = \\frac{{1}}{{t^2}}-\\frac{{1}}{{t}}+\\frac{{1}}{{t+1}}") } else { format!("{whole} = \\frac{{1}}{{{a}t^2}}-\\frac{{1}}{{{a2}}}\\left(\\frac{{1}}{{t}}-\\frac{{1}}{{t+{a}}}\\right)") },
        ),
        show("$t>0$ なので絶対値は不要で、$t$ を戻すと（$\\log e^x=x$）", done(&g, &part)),
        show("合わせると", with_c(&raw)),
    ];
    Ok(indefinite(f, steps, raw.clone(), raw, &points(ALL)))
}

// ---------- trigonometric ----------

/// (outer, inner, sign): ∫ inner/outerⁿ dx = sign/((n-1) outer^{n-1})
fn sides(use_cos: bool) -> (Expr, Expr, i128) {
    if use_cos { (cos(x()), sin(x()), 1) } else { (sin(x()), cos(x()), -1) }
}
/// log((1+i)/(1-i))
fn ratio(i: &Expr) -> Expr {
    ln((one() + i.clone()) / (one() - i.clone()))
}

fn x_sine_over_cos_fourth(p: &Params) -> Result<Built, String> {
    // c x sin x/cos⁴x, c x cos x/sin⁴x
    let (use_cos, c) = (p.i("cos") == 1, p.i("c"));
    let (o, i, sg) = sides(use_cos);
    let (ot, it) = (tex(&o), tex(&i));
    let f = num(c) * x() * i.clone() / powi(o.clone(), 4);
    let first = rat(sg * c, 3) * x() / powi(o.clone(), 3);
    let g = one() / powi(o.clone(), 3);
    // ∫dx/outer³ = sg( (1/4)log((1+i)/(1-i)) + i/(2 outer²) )
    let part = add(vec![rat(sg, 4) * ratio(&i), rat(sg, 2) * i.clone() / powi(o.clone(), 2)]);
    let raw = add(vec![first.clone(), rat(-c, 12) * ratio(&i), rat(-c, 6) * i.clone() / powi(o.clone(), 2)]);
    let minus = if sg < 0 { "-" } else { "" };
    let steps = vec![
        show(
            format!("$\\left({}\\right)'=\\frac{{{it}}}{{{}}}$ を積分する側、$x$ を微分する側にして部分積分する", tex(&(rat(sg, 3) / powi(o.clone(), 3))), tex(&powi(o.clone(), 4))),
            split(&f, &first, &rat(c, 3), sg > 0, &g),
        ),
        show(
            format!("残りの積分は、分母・分子に ${ot}$ を掛けて $t={it}$ とおく（$dt={minus}{ot}\\,dx$）"),
            format!("{} = {minus}\\int \\frac{{1}}{{(1-t^2)^2}}\\,dt", indef_tex(&g, "x")),
        ),
        show(
            "$(1-t^2)^2=(1-t)^2(1+t)^2$ なので、重複因数を含む部分分数に分ける",
            "\\frac{1}{(1-t^2)^2} = \\frac{1}{4}\\left\\{\\frac{1}{1+t}+\\frac{1}{1-t}+\\frac{1}{(1+t)^2}+\\frac{1}{(1-t)^2}\\right\\}",
        ),
        show("$-1<t<1$ に注意して積分する", "\\int \\frac{1}{(1-t^2)^2}\\,dt = \\frac{1}{4}\\log\\frac{1+t}{1-t}+\\frac{t}{2(1-t^2)} + C"),
        show(format!("$t={it}$ を戻すと"), done(&g, &part)),
        show("合わせると", with_c(&raw)),
    ];
    Ok(indefinite(f, steps, raw.clone(), raw, &points(move |v| o.at('x', v).abs() > 0.2)))
}

fn square_over_cube(p: &Params) -> Result<Built, String> {
    // c sin²x/cos³x, c cos²x/sin³x
    let (use_cos, c) = (p.i("cos") == 1, p.i("c"));
    let (o, i, sg) = sides(use_cos);
    let (ot, it) = (tex(&o), tex(&i));
    let f = num(c) * powi(i.clone(), 2) / powi(o.clone(), 3);
    let first = rat(sg * c, 2) * i.clone() / powi(o.clone(), 2);
    let g = one() / o.clone();
    let raw = add(vec![first.clone(), rat(-sg * c, 4) * ratio(&i)]);
    let minus = if sg < 0 { "-" } else { "" };
    let steps = vec![
        show(
            format!("${}={it}\\cdot\\frac{{{it}}}{{{}}}$ と見て、$\\left({}\\right)'=\\frac{{{it}}}{{{}}}$ を積分する側にして部分積分する", tex(&(powi(i.clone(), 2) / powi(o.clone(), 3))), tex(&powi(o.clone(), 3)), tex(&(rat(sg, 2) / powi(o.clone(), 2))), tex(&powi(o.clone(), 3))),
            split(&f, &first, &rat(c, 2), true, &g),
        ),
        show(
            format!("残りの積分は、分母・分子に ${ot}$ を掛けて $t={it}$ とおき（$dt={minus}{ot}\\,dx$）、部分分数に分ける"),
            format!("{} = {minus}\\int \\frac{{1}}{{1-t^2}}\\,dt = {minus}\\frac{{1}}{{2}}\\int\\left(\\frac{{1}}{{1+t}}+\\frac{{1}}{{1-t}}\\right)dt", indef_tex(&g, "x")),
        ),
        show(format!("$-1<t<1$ なので絶対値は不要で、$t={it}$ を戻すと"), done(&g, &(rat(sg, 2) * ratio(&i)))),
        show("合わせると", with_c(&raw)),
    ];
    Ok(indefinite(f, steps, raw.clone(), raw, &points(move |v| o.at('x', v).abs() > 0.15)))
}

// ---------- logarithms of a root ----------

fn log_two_roots(p: &Params) -> Result<Built, String> {
    // c log(√x+√(x+a)); its derivative is 1/(2√x√(x+a))
    let (a, c) = (p.i("a"), p.i("c"));
    let (s, r) = (sqrt(x()), sqrt(lin(1, a)));
    let l = ln(add(vec![s.clone(), r.clone()]));
    let f = num(c) * l.clone();
    let first = num(c) * x() * l.clone();
    let g = s.clone() / r.clone();
    let part = add(vec![s.clone() * r.clone(), num(-a) * l.clone()]);
    let raw = add(vec![first.clone(), rat(-c, 2) * s.clone() * r.clone(), rat(a * c, 2) * l.clone()]);
    let k = if a % 2 == 0 { num(c) * lin(1, a / 2) } else { rat(c, 2) * lin(2, a) };
    let fin = add(vec![k * l, rat(-c, 2) * s * r]);
    let whole = "\\frac{t^2}{(1-t^2)^2}";
    let steps = vec![
        show(
            format!("$\\left(\\log\\left(\\sqrt{{x}}+\\sqrt{{x+{a}}}\\right)\\right)'=\\frac{{1}}{{2\\sqrt{{x}}\\sqrt{{x+{a}}}}}$ に注意し、$1$ を積分する側にして部分積分する"),
            split(&f, &first, &rat(c, 2), true, &g),
        ),
        show(
            format!("$t=\\sqrt{{\\frac{{x}}{{x+{a}}}}}$ とおくと $x=\\frac{{{}t^2}}{{1-t^2}}$、$dx=\\frac{{{}t}}{{(1-t^2)^2}}dt$", cn(a), 2 * a),
            format!("{} = {}\\int {whole}\\,dt", indef_tex(&g, "x"), 2 * a),
        ),
        show("重複因数を含む部分分数に分ける", format!("{whole} = \\frac{{1}}{{4}}\\left\\{{\\frac{{1}}{{(1-t)^2}}+\\frac{{1}}{{(1+t)^2}}-\\frac{{1}}{{1-t}}-\\frac{{1}}{{1+t}}\\right\\}}")),
        show("$0<t<1$ に注意して積分する", format!("{}\\int {whole}\\,dt = {} + C", 2 * a, scaled(&rat(a, 2), "\\frac{2t}{1-t^2}+\\log\\frac{1-t}{1+t}"))),
        show(format!("$1-t^2=\\frac{{{a}}}{{x+{a}}}$ を使って $t$ を戻す。log の中は分母・分子に $\\sqrt{{x+{a}}}+\\sqrt{{x}}$ を掛けてまとめ、定数は $C$ に含める"), done(&g, &part)),
        show("合わせると", with_c(&raw)),
    ];
    Ok(indefinite(f, steps, raw, fin, &points(POSITIVE)).statement(domain("x>0")))
}

fn log_root_over_fourth(p: &Params) -> Result<Built, String> {
    // c log(x+√(x²+a²))/x⁴
    let (a, c) = (p.i("a"), p.i("c"));
    let a2 = a * a;
    let r = root(a2);
    let rt = tex(&r);
    let l = log_root(a2);
    let f = num(c) * l.clone() / powi(x(), 4);
    let first = rat(-c, 3) * l / powi(x(), 3);
    let g = one() / (powi(x(), 3) * r.clone());
    let part = add(vec![rat(-1, 2 * a2) * r.clone() / powi(x(), 2), rat(-1, 4 * a2 * a) * pair(&r, a)]);
    let raw = add(vec![first.clone(), rat(-c, 6 * a2) * r.clone() / powi(x(), 2), rat(-c, 12 * a2 * a) * pair(&r, a)]);
    let whole = format!("\\frac{{1}}{{(t^2-{a2})^2}}");
    let sq = if a == 1 {
        "\\frac{1}{4}\\left\\{\\frac{1}{(t-1)^2}+\\frac{1}{(t+1)^2}-\\frac{1}{t-1}+\\frac{1}{t+1}\\right\\}".to_string()
    } else {
        format!("\\frac{{1}}{{{}}}\\left\\{{\\frac{{1}}{{(t-{a})^2}}+\\frac{{1}}{{(t+{a})^2}}\\right\\}}-\\frac{{1}}{{{}}}\\left(\\frac{{1}}{{t-{a}}}-\\frac{{1}}{{t+{a}}}\\right)", 4 * a2, 4 * a2 * a)
    };
    let steps = vec![
        show(format!("{} に注意し、$\\frac{{1}}{{x^4}}$ を積分する側にして部分積分する", log_root_rule(a2)), split(&f, &first, &rat(c, 3), false, &g)),
        show(
            format!("$t={rt}$ とおくと $x^2=t^2-{a2}$、$x\\,dx=t\\,dt$ で、$\\frac{{dx}}{{x^3{rt}}}=\\frac{{x\\,dx}}{{x^4{rt}}}$ なので"),
            format!("{} = \\int {whole}\\,dt", indef_tex(&g, "x")),
        ),
        show("重複因数を含む部分分数に分ける", format!("{whole} = {sq}")),
        show(format!("$t>{a}$ なので絶対値は不要で、$t$ を戻すと"), done(&g, &part)),
        show("合わせると", with_c(&raw)),
    ];
    Ok(indefinite(f, steps, raw.clone(), raw, &points(|v| v.abs() > 0.3)))
}

fn cube_log_root(p: &Params) -> Result<Built, String> {
    // c x³ log(x+√(x²+m))
    let (m, c) = (p.i("m"), p.i("c"));
    let r = root(m);
    let rt = tex(&r);
    let l = log_root(m);
    let f = num(c) * powi(x(), 3) * l.clone();
    let first = rat(c, 4) * powi(x(), 4) * l.clone();
    let g4 = powi(x(), 4) / r.clone();
    let g2 = powi(x(), 2) / r.clone();
    let i2 = add(vec![rat(1, 2) * x() * r.clone(), rat(-m, 2) * l.clone()]);
    let i4 = add(vec![rat(1, 4) * powi(x(), 3) * r.clone(), rat(-3 * m, 8) * x() * r.clone(), rat(3 * m * m, 8) * l.clone()]);
    let raw = add(vec![first.clone(), rat(-c, 16) * powi(x(), 3) * r.clone(), rat(3 * m * c, 32) * x() * r.clone(), rat(-3 * m * m * c, 32) * l.clone()]);
    // the common factors of 8x⁴-3m² and 2x²-3m
    let (h, g) = (gcd_int(8, 3 * m * m), gcd_int(2, 3 * m));
    let fin = add(vec![
        rat(c * h, 32) * add(vec![num(8 / h) * powi(x(), 4), num(-3 * m * m / h)]) * l,
        rat(-c * g, 32) * x() * add(vec![num(2 / g) * powi(x(), 2), num(-3 * m / g)]) * r.clone(),
    ]);
    let over = one() / r.clone();
    let steps = vec![
        show(format!("{} に注意し、$x^3$ を積分する側にして部分積分する", log_root_rule(m)), split(&f, &first, &rat(c, 4), true, &g4)),
        show(
            format!("$J={}$、$I={}$ とおく。$\\left({rt}\\right)'=\\frac{{x}}{{{rt}}}$ を積分する側、$x^3$ を微分する側にして部分積分し、${rt}=\\frac{{x^2+{m}}}{{{rt}}}$ を使うと、右辺に $J$ が現れる", indef_tex(&g4, "x"), indef_tex(&g2, "x")),
            format!("J = x^3{rt} - 3\\int x^2{rt}\\,dx = x^3{rt} - 3J - {}I", 3 * m),
        ),
        show(
            "$I$ も同じように部分積分する",
            format!("I = x{rt} - {} = x{rt} - I - {}{}", indef_tex(&r, "x"), cn(m), indef_tex(&over, "x")),
        ),
        show(format!("$t=x+{rt}$ とおくと $\\frac{{dx}}{{{rt}}}=\\frac{{dt}}{{t}}$、$t>0$ なので"), done(&over, &log_root(m))),
        show("$I$、$J$ の順に解くと", format!("I = {},\\quad J = {}", with_c(&i2), with_c(&i4))),
        show("代入すると", with_c(&raw)),
    ];
    Ok(indefinite(f, steps, raw, fin, &points(ALL)))
}

fn x_log_root_squared(p: &Params) -> Result<Built, String> {
    // c x (log(x+√(x²+m)))²; u = log(x+√(x²+m))
    let (m, c) = (p.i("m"), p.i("c"));
    let r = root(m);
    let rt = tex(&r);
    let l = log_root(m);
    let f = num(c) * x() * powi(l.clone(), 2);
    let quad = add(vec![num(2) * powi(x(), 2), num(m)]);
    let raw = add(vec![rat(c, 4) * quad.clone() * powi(l.clone(), 2), rat(-c, 2) * x() * r.clone() * l.clone(), rat(c, 8) * quad.clone()]);
    // the common factor 2 of 2x²+m when m is even
    let lead = if m % 2 == 0 { rat(c, 2) * add(vec![powi(x(), 2), num(m / 2)]) } else { rat(c, 4) * quad };
    let fin = add(vec![lead * powi(l.clone(), 2), rat(-c, 2) * x() * r * l, rat(c, 4) * powi(x(), 2)]);
    let (m1, m2) = (cn(m), cn(m * m));
    let steps = vec![
        show(
            format!("$u=\\log\\left(x+{rt}\\right)$ とおくと $x+{rt}=e^u$。逆数をとって分母を有理化すると ${rt}-x={m1}e^{{-u}}$ なので"),
            format!("x = \\frac{{e^u-{m1}e^{{-u}}}}{{2}},\\quad {rt} = \\frac{{e^u+{m1}e^{{-u}}}}{{2}},\\quad dx = {rt}\\,du"),
        ),
        show(
            format!("$P=e^{{2u}}+{m2}e^{{-2u}}$、$Q=e^{{2u}}-{m2}e^{{-2u}}$ とおいて、被積分関数を $u$ で書き直す"),
            format!("{} = {}\\int u^2Q\\,du", indef_tex(&f, "x"), coef(&rat(c, 4))),
        ),
        show(
            "$P'=2Q$、$Q'=2P$ なので、部分積分を2回する",
            "\\int u^2Q\\,du = \\frac{u^2}{2}P-\\int uP\\,du = \\frac{u^2}{2}P-\\frac{u}{2}Q+\\frac{1}{4}P + C",
        ),
        show(
            "$P$、$Q$ を $x$ に戻す",
            format!("P = \\left(e^u-{m1}e^{{-u}}\\right)^2+{0} = 4x^2+{0},\\quad Q = \\left(e^u-{m1}e^{{-u}}\\right)\\left(e^u+{m1}e^{{-u}}\\right) = 4x{rt}", 2 * m),
        ),
        show("代入すると", with_c(&raw)),
        say("定数の部分は $C$ に含める。"),
    ];
    Ok(indefinite(f, steps, raw, fin, &points(ALL)))
}

fn composed_root(p: &Params) -> Result<Built, String> {
    // c g'√(g²+m) for g = eˣ, sin x, log x, x²
    let (kind, m, c) = (p.i("kind"), p.i("m"), p.i("c"));
    let (g, dg, dt, c) = match kind {
        0 => (exp(x()), exp(x()), "e^x\\,dx", c),
        1 => (sin(x()), cos(x()), "\\cos x\\,dx", c),
        2 => (ln(x()), one() / x(), "\\frac{1}{x}\\,dx", c),
        _ => (powi(x(), 2), num(2) * x(), "2x\\,dx", c),
    };
    let square = if kind == 0 { exp(num(2) * x()) } else { powi(g.clone(), 2) };
    let r = sqrt(add(vec![square, num(m)]));
    let f = if kind == 2 { num(c) * r.clone() / x() } else { num(c) * dg * r.clone() };
    let raw = add(vec![rat(c, 2) * g.clone() * r.clone(), rat(m * c, 2) * ln(add(vec![g.clone(), r.clone()]))]);
    let (gt, ts, m1) = (tex(&g), format!("\\sqrt{{t^2+{m}}}"), cn(m));
    let steps = vec![
        show(format!("$t={gt}$ とおくと $dt={dt}$"), format!("{} = {}\\int {ts}\\,dt", indef_tex(&f, "x"), cn(c))),
        show(
            format!("$I=\\int {ts}\\,dt$ とおき、$1$ を積分する側にして部分積分する"),
            format!("I = t{ts} - \\int \\frac{{t^2}}{{{ts}}}\\,dt"),
        ),
        show(
            format!("$t^2=(t^2+{m})-{m}$ と書くと、右辺に $I$ が現れる"),
            format!("I = t{ts} - I + {m1}\\int \\frac{{1}}{{{ts}}}\\,dt"),
        ),
        show(format!("$u=t+{ts}$ とおくと $\\frac{{dt}}{{{ts}}}=\\frac{{du}}{{u}}$、$u>0$ なので"), format!("\\int \\frac{{1}}{{{ts}}}\\,dt = \\log\\left(t+{ts}\\right) + C")),
        show("$I$ について解くと", format!("I = \\frac{{1}}{{2}}\\left\\{{t{ts}+{m1}\\log\\left(t+{ts}\\right)\\right\\}} + C")),
        show(format!("$t={gt}$ を戻すと"), with_c(&raw)),
    ];
    Ok(indefinite(f, steps, raw.clone(), raw, &points(if kind == 2 { POSITIVE } else { ALL })))
}

// ---------- e^{±t} t² sin t after a substitution ----------

fn square_after_substitution(p: &Params) -> Result<Built, String> {
    // kind 0: √x e^{±√x} sin√x (t=√x, factor 2);  kind 1: (log x)² sin(log x) (t=log x), over x² when s=-1
    let (kind, s, use_cos, c) = (p.i("kind"), p.i("s"), p.i("cos") == 1, p.i("c"));
    let v = if kind == 0 { sqrt(x()) } else { ln(x()) };
    let (sn, cs) = (sin(v.clone()), cos(v.clone()));
    let trig = if use_cos { cs.clone() } else { sn.clone() };
    // ∫e^{st}g = e^{st}A, ∫∫ = e^{st}B, ∫∫∫ = e^{st}C as (sin, cos) coefficients
    let (a, b, d) = match (s, use_cos) {
        (1, false) => ((q(1, 2), q(-1, 2)), (qi(0), q(-1, 2)), (q(-1, 4), q(-1, 4))),
        (1, true) => ((q(1, 2), q(1, 2)), (q(1, 2), qi(0)), (q(1, 4), q(-1, 4))),
        (_, false) => ((q(-1, 2), q(-1, 2)), (qi(0), q(1, 2)), (q(1, 4), q(-1, 4))),
        (_, true) => ((q(1, 2), q(-1, 2)), (q(-1, 2), qi(0)), (q(1, 4), q(1, 4))),
    };
    let (f, e, lead) = if kind == 0 {
        (num(c) * v.clone() * exp(num(s) * v.clone()) * trig, exp(num(s) * v.clone()), 2 * c)
    } else if s == 1 {
        (num(c) * powi(v.clone(), 2) * trig, x(), c)
    } else {
        (num(c) * powi(v.clone(), 2) * trig / powi(x(), 2), one() / x(), c)
    };
    // t²A - 2tB + 2C = (1/2){ ±(t²-1)·(one of sin, cos) ± (t-s)²·(the other) }
    let square = powi(add(vec![v.clone(), num(-s)]), 2);
    let minus_one = add(vec![if kind == 0 { x() } else { powi(v.clone(), 2) }, num(-1)]);
    let (g1, g2, k1, k2) = if use_cos { (&cs, &sn, s, 1) } else { (&sn, &cs, s, -1) };
    let term = |k: i128, w: Expr, g: &Expr| rat(k * lead, 2) * e.clone() * w * g.clone();
    let big = add(vec![term(k1, minus_one, g1), term(k2, square, g2)]);
    let (g1t, g2t) = if use_cos { ("\\cos t", "\\sin t") } else { ("\\sin t", "\\cos t") };
    let inner_t = format!("{}(t^2-1){g1t}{}(t{}1)^2{g2t}", if k1 < 0 { "-" } else { "" }, if k2 < 0 { "-" } else { "+" }, if s > 0 { "-" } else { "+" });
    let et = if s == 1 { "e^t" } else { "e^{-t}" };
    let gt = if use_cos { "\\cos t" } else { "\\sin t" };
    let of = |w: (Q, Q)| {
        let k = if w.0 != qi(0) { w.0 } else { w.1 };
        let k = if k < qi(0) { -k } else { k };
        let sign = if w.0 < qi(0) || (w.0 == qi(0) && w.1 < qi(0)) { -1 } else { 1 };
        let body = add(vec![nq(w.0 / k * qi(sign)) * sin(t()), nq(w.1 / k * qi(sign)) * cos(t())]);
        let body = if w.0 != qi(0) && w.1 != qi(0) { format!("({})", tex(&body)) } else { tex(&body) };
        format!("{}{}{et}{body}", if sign < 0 { "-" } else { "" }, tex(&nq(k)))
    };
    let (at, bt, dt) = (of(a), of(b), of(d));
    let intro = match (kind, s) {
        (0, _) => "$t=\\sqrt{x}$ とおくと $x=t^2$、$dx=2t\\,dt$",
        (_, 1) => "$t=\\log x$ とおくと $x=e^t$、$dx=e^t\\,dt$",
        _ => "$t=\\log x$ とおくと $x=e^t$、$\\frac{dx}{x^2}=e^{-t}\\,dt$",
    };
    let back = if kind == 0 { "$t=\\sqrt{x}$" } else { "$t=\\log x$" };
    let steps = vec![
        show(intro, format!("{} = {}I,\\quad I = \\int t^2{et}{gt}\\,dt", indef_tex(&f, "x"), cn(lead))),
        show("同型出現（部分積分を2回して、もとの積分について解く）により", format!("\\int {et}{gt}\\,dt = {at} + C")),
        show(
            "右辺を $H_1$ とし、$H_1$ の原始関数を $H_2$、$H_2$ の原始関数を $H_3$ とする。同じ公式で",
            format!("H_1 = {at},\\quad H_2 = {bt},\\quad H_3 = {dt}"),
        ),
        show(format!("${et}{gt}$ を積分する側にして部分積分を2回すると"), "I = t^2H_1-2\\int tH_1\\,dt = t^2H_1-2tH_2+2H_3 + C"),
        show("代入して整理すると", format!("I = \\frac{{1}}{{2}}{et}\\left\\{{{}\\right\\}} + C", inner_t)),
        show(format!("{back} を戻してまとめると"), with_c(&big)),
    ];
    Ok(indefinite(f, steps, big.clone(), big, &points(POSITIVE)))
}

// ---------- definite ----------

fn log_quadratic_over_fourth(p: &Params) -> Result<Built, String> {
    // ∫ c log(x²+a²)/x⁴ dx, x from a·tan(lo) to a·tan(hi)
    let (a, c) = (p.i("a"), p.i("c"));
    let (ka, kb) = [(2, 3), (3, 4), (2, 4)][p.i("iv") as usize];
    let a2 = a * a;
    let end = |k: i128| simp(num(a) * tan(pik(k)));
    let (lo, hi) = (end(ka), end(kb));
    let quad = add(vec![powi(x(), 2), num(a2)]);
    let f = num(c) * ln(quad.clone()) / powi(x(), 4);
    let first = rat(-c, 3) * ln(quad.clone()) / powi(x(), 3);
    let g = one() / (powi(x(), 2) * quad.clone());
    let over = num(-1) / x();
    let (b1, v1) = eval_bracket(&first, 'x', &lo, &hi);
    let (b2, v2) = eval_bracket(&over, 'x', &lo, &hi);
    let angle = rat(kb - ka, 12 * a) * pi();
    let rest = rat(2 * c, 3 * a2) * add(vec![v2.clone(), num(-1) * angle.clone()]);
    let value = simp(add(vec![v1.clone(), rest.clone()]));
    let k = if a == 1 { String::new() } else { format!("\\frac{{1}}{{{a2}}}") };
    let gsplit = if a == 1 { "\\frac{1}{x^2}-\\frac{1}{x^2+1}".to_string() } else { format!("{k}\\left(\\frac{{1}}{{x^2}}-\\frac{{1}}{{x^2+{a2}}}\\right)") };
    let atan = if a == 1 { "\\tan\\theta".to_string() } else { format!("{a}\\tan\\theta") };
    let ig = |e: &Expr| integral_tex(e, &lo, &hi, "x");
    let steps = vec![
        show("$\\frac{1}{x^4}$ を積分する側、対数を微分する側にして部分積分する", format!("{} = {b1} + {}{}", ig(&f), coef(&rat(2 * c, 3)), ig(&g))),
        show("端点を代入すると", format!("{b1} = {}", tex(&v1))),
        show("残りの被積分関数を $x^2$ の分数式と見て分ける", format!("{} = {gsplit}", tex(&g))),
        show("第1項は", format!("{} = {b2} = {}", ig(&(one() / powi(x(), 2))), tex(&v2))),
        show(
            format!("第2項は $x={atan}$ とおくと $dx=\\frac{{{a}}}{{\\cos^2\\theta}}d\\theta$、$x^2+{a2}=\\frac{{{a2}}}{{\\cos^2\\theta}}$、{}", super::combined::theta_range(ka, kb)),
            format!("{} = {} = {}", ig(&(one() / quad)), int(&pik(ka), &pik(kb), &if a == 1 { String::new() } else { format!("\\frac{{1}}{{{a}}}") }, "\\theta"), tex(&angle)),
        ),
        show("合わせると", format!("{} {}\\left({}\\right)", tex(&v1), format!("+ {}", coef(&rat(2 * c, 3 * a2))), tex(&add(vec![v2, num(-1) * angle])))),
        show("整理すると", tex(&value)),
    ];
    Ok(definite(f, lo, hi, value, steps))
}
