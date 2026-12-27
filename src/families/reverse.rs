//! 微分公式の逆向き：log_derivative, product_rule_reverse, exp_trig_cyclic.
use super::{def, points, Def, ALL, POSITIVE};
use crate::expr::*;
use crate::model::*;

pub fn defs() -> Vec<Def> {
    vec![
        def("log_derivative", "polynomial", || grid(&[("p", range(-3, 3)), ("r", range(-4, 5)), ("c", vec![1, 2, 3])]).into_iter().filter(|p| p.i("p") * p.i("p") != 4 * p.i("r")).collect(), || params(&[("p", 1), ("r", 1), ("c", 1)]), log_poly),
        def("log_derivative", "tangent", || grid(&[("a", vec![1, 2, 3]), ("c", vec![1, 2, 3])]), || params(&[("a", 1), ("c", 1)]), log_tan),
        def("log_derivative", "exp_denominator", || grid(&[("m", vec![1, 2]), ("k", vec![1, 2, 3, 4])]), || params(&[("m", 1), ("k", 1)]), log_exp),
        def("log_derivative", "coefficient_adjust", || grid(&[("a", vec![2, 3]), ("s", vec![1, 2, 3, 5]), ("c", vec![1, 3])]), || params(&[("a", 2), ("s", 3), ("c", 1)]), log_adjust),
        def("product_rule_reverse", "x_derivative", || grid(&[("cos", vec![0, 1]), ("a", vec![1, 2, 3])]), || params(&[("cos", 0), ("a", 1)]), x_derivative),
        def("product_rule_reverse", "exp_trig_sum", || grid(&[("cos", vec![0, 1]), ("a", vec![1, 2, 3])]), || params(&[("cos", 0), ("a", 1)]), exp_trig_sum),
        def("product_rule_reverse", "exp_log", || grid(&[("g", vec![0, 1, 2]), ("c", vec![1, 2, 3])]), || params(&[("g", 0), ("c", 1)]), exp_log),
        def("product_rule_reverse", "exp_negative", || grid(&[("m", vec![2, 3]), ("c", vec![0, 1, 2, -1])]), || params(&[("m", 2), ("c", 0)]), exp_negative),
        def("product_rule_reverse", "quotient", || grid(&[("g", vec![0, 1, 2]), ("a", vec![1, 2])]), || params(&[("g", 0), ("a", 1)]), quotient),
        def("product_rule_reverse", "exp_rational_split", || grid(&[("k", vec![1, 2, 3])]), || params(&[("k", 1)]), exp_rational_split),
        def("exp_trig_cyclic", "exp_sin", || grid(&[("a", vec![1, -1]), ("cos", vec![0, 1]), ("c", vec![1, 2, 4])]), || params(&[("a", 1), ("cos", 0), ("c", 1)]), exp_sin),
        def("exp_trig_cyclic", "exp_cos_scaled", || grid(&[("a", vec![2, 3, -2]), ("b", vec![2, 3]), ("cos", vec![0, 1])]).into_iter().filter(|p| p.i("a").pow(2) + p.i("b").pow(2) != 13 || (p.i("a"), p.i("b"), p.i("cos")) == (2, 3, 1)).collect(), || params(&[("a", 2), ("b", 3), ("cos", 1)]), exp_scaled),
        def("exp_trig_cyclic", "log_argument", || grid(&[("cos", vec![0, 1]), ("c", vec![1, 2])]), || params(&[("cos", 0), ("c", 1)]), log_argument),
    ]
}

fn log_poly(p: &Params) -> Result<Built, String> {
    let (pp, r, c) = (p.i("p"), p.i("r"), p.i("c"));
    let g = poly(&[(qi(1), 2), (qi(pp), 1), (qi(r), 0)]);
    let f = poly(&[(qi(2 * c), 1), (qi(c * pp), 0)]) / g.clone();
    let raw = num(c) * ln_abs(g.clone());
    let positive = pp * pp - 4 * r < 0;
    let fin = if positive { num(c) * ln(g.clone()) } else { raw.clone() };
    let scaled = tex(&(num(c) * g.deriv('x') / g.clone()));
    let mut steps = vec![if c == 1 {
        say(format!("分子は分母 ${}$ の導関数そのもの。", tex(&g)))
    } else if scaled == tex(&f) {
        say(format!("分子は分母 ${}$ の導関数 ${}$ の{c}倍。", tex(&g), tex(&g.deriv('x'))))
    } else {
        show(format!("分子は分母 ${}$ の導関数の{c}倍", tex(&g)), format!("{} = {}", tex(&f), scaled))
    }];
    steps.push(show("$\\int\\frac{g'(x)}{g(x)}\\,dx=\\log|g(x)|+C$ より", format!("{} + C", tex(&raw))));
    if positive {
        steps.push(say(format!("${}>0$ がつねに成り立つので絶対値を外せる。", tex(&g))));
    }
    let roots: Vec<f64> = {
        let d = (pp * pp - 4 * r) as f64;
        if d >= 0.0 {
            vec![(-(pp as f64) + d.sqrt()) / 2.0, (-(pp as f64) - d.sqrt()) / 2.0]
        } else {
            vec![]
        }
    };
    Ok(indefinite(f, steps, raw, fin, &points(|v| roots.iter().all(|r| (v - r).abs() > 0.1))))
}

fn log_tan(p: &Params) -> Result<Built, String> {
    let (a, c) = (p.i("a"), p.i("c"));
    let ax = num(a) * x();
    let f = num(c) * tan(ax.clone());
    let raw = nq(q(-c, a)) * ln_abs(cos(ax.clone()));
    let steps = vec![
        show("$\\tan$ を $\\frac{\\sin}{\\cos}$ と書くと、分子は分母の導関数の定数倍", format!("{} = {}", tex(&f), tex(&(nq(q(-c, a)) * (num(-a) * sin(ax.clone())) / cos(ax.clone()))))),
        show("$\\int\\frac{g'}{g}\\,dx=\\log|g|+C$ より", format!("{} + C", tex(&raw))),
    ];
    let lim = 1.5 / a as f64;
    Ok(indefinite(f, steps, raw.clone(), raw, &points(|v| v.abs() < lim)))
}

fn log_exp(p: &Params) -> Result<Built, String> {
    let (m, k) = (p.i("m"), p.i("k"));
    let g = add(vec![exp(num(m) * x()), num(k)]);
    let f = exp(num(m) * x()) / g.clone();
    let raw = nq(q(1, m)) * ln_abs(g.clone());
    let fin = nq(q(1, m)) * ln(g.clone());
    let steps = vec![
        show(format!("分母 ${}$ を微分すると ${}$ になる", tex(&g), tex(&g.deriv('x'))), String::new()),
        show("$\\int\\frac{g'}{g}\\,dx=\\log|g|+C$ より", format!("{} + C", tex(&raw))),
        say(format!("${}>0$ なので絶対値を外せる。", tex(&g))),
    ];
    let mut steps = steps;
    steps[0].math = None;
    Ok(indefinite(f, steps, raw, fin, &points(ALL)))
}

fn log_adjust(p: &Params) -> Result<Built, String> {
    let (a, s, c) = (p.i("a"), p.i("s"), p.i("c"));
    let g = poly(&[(qi(a), 2), (qi(a * s), 0)]);
    let f = num(c) * x() / g.clone();
    let raw = nq(q(c, 2 * a)) * ln(g.clone());
    let fin = nq(q(c, 2 * a)) * ln(poly(&[(qi(1), 2), (qi(s), 0)]));
    let steps = vec![
        show(
            format!("分母の導関数は ${}$ なので、分子を合わせる", tex(&g.deriv('x'))),
            format!("{} = {} \\cdot {}", tex(&f), tex(&nq(q(c, 2 * a))), tex(&(g.deriv('x') / g.clone()))),
        ),
        show(format!("$\\int\\frac{{g'}}{{g}}\\,dx=\\log|g|+C$ より（${}>0$）", tex(&g)), format!("{} + C", tex(&raw))),
        say(format!("$\\log({}) = \\log {a} + \\log({})$ の定数 $\\log {a}$ の項は積分定数に含める。", tex(&g), tex(&poly(&[(qi(1), 2), (qi(s), 0)])))),
    ];
    Ok(indefinite(f, steps, raw, fin, &points(ALL)))
}

fn x_derivative(p: &Params) -> Result<Built, String> {
    let (use_cos, a) = (p.i("cos") == 1, p.i("a"));
    let ax = num(a) * x();
    let g = if use_cos { cos(ax.clone()) } else { sin(ax.clone()) };
    let gp = g.deriv('x');
    let f = add(vec![g.clone(), x() * gp.clone()]);
    let big = x() * g.clone();
    let steps = vec![
        show("積の微分 $(xg(x))'=g(x)+xg'(x)$ の形になっている", format!("{} = \\left({}\\right)'", tex(&f), tex(&big))),
        show("よって", format!("{} + C", tex(&big))),
    ];
    let alt = vec![
        show("$xg'(x)$ の項を部分積分する", format!("{} = {} - {}", indef_tex(&(x() * gp.clone()), "x"), tex(&big), indef_tex(&g, "x"))),
        show("残りの項と打ち消し合うので", format!("{} = {} + C", indef_tex(&f, "x"), tex(&big))),
    ];
    Ok(indefinite(f, steps, big.clone(), big, &points(ALL)).alt(alt))
}

fn exp_trig_sum(p: &Params) -> Result<Built, String> {
    let (use_cos, a) = (p.i("cos") == 1, p.i("a"));
    let ax = num(a) * x();
    let g = if use_cos { cos(ax.clone()) } else { sin(ax.clone()) };
    let f = exp(x()) * add(vec![g.clone(), g.deriv('x')]);
    let big = exp(x()) * g.clone();
    let steps = vec![
        show(
            "$\\{e^x f(x)\\}'=e^x\\{f(x)+f'(x)\\}$ の形で、$f(x)=" .to_string() + &tex(&g) + "$",
            format!("{} = \\left({}\\right)'", tex(&f), tex(&big)),
        ),
        show("よって", format!("{} + C", tex(&big))),
    ];
    let alt = vec![
        show("$e^x f'(x)$ の項を部分積分する", format!("{} = {} - {}", indef_tex(&(exp(x()) * g.deriv('x')), "x"), tex(&big), indef_tex(&(exp(x()) * g.clone()), "x"))),
        show("残りの項と打ち消し合うので", format!("{} + C", tex(&big))),
    ];
    Ok(indefinite(f, steps, big.clone(), big, &points(ALL)).alt(alt))
}

fn exp_log(p: &Params) -> Result<Built, String> {
    let (which, c) = (p.i("g"), p.i("c"));
    let g = match which {
        0 => ln(x()),
        1 => recip(x()),
        _ => sqrt(x()),
    };
    let f = num(c) * exp(x()) * add(vec![g.clone(), g.deriv('x')]);
    let big = num(c) * exp(x()) * g.clone();
    let steps = vec![
        show(format!("$\\{{e^x f(x)\\}}'=e^x\\{{f(x)+f'(x)\\}}$ の形で、$f(x)={}$", tex(&g)), format!("{} = \\left({}\\right)'", tex(&f), tex(&big))),
        show("よって", format!("{} + C", tex(&big))),
    ];
    let alt = vec![
        show("$e^x f(x)$ の項を部分積分する（$e^x$ を積分する側）", format!("{} = {} - {}", indef_tex(&(num(c) * exp(x()) * g.clone()), "x"), tex(&big), indef_tex(&(num(c) * exp(x()) * g.deriv('x')), "x"))),
        show("残りの項と打ち消し合うので", format!("{} + C", tex(&big))),
    ];
    Ok(indefinite(f, steps, big.clone(), big, &points(POSITIVE)).statement("次の不定積分を求めよ。ただし $x>0$ とする。").alt(alt))
}

fn exp_negative(p: &Params) -> Result<Built, String> {
    let (m, c) = (p.i("m"), p.i("c"));
    let g = poly(&[(qi(1), m), (qi(c), 1)]);
    let gp = g.deriv('x');
    let f = exp(-x()) * add(vec![gp.clone(), -g.clone()]);
    let big = g.clone() * exp(-x());
    let steps = vec![
        show(
            format!("$\\{{f(x)e^{{-x}}\\}}'=e^{{-x}}\\{{f'(x)-f(x)\\}}$ の形で、$f(x)={}$", tex(&g)),
            format!("{} = \\left({}\\right)'", tex(&f), tex(&big)),
        ),
        show("よって", format!("{} + C", tex(&big))),
    ];
    let alt = vec![
        show("$-e^{-x}f(x)$ の項を部分積分する", format!("-{} = {} - {}", indef_tex(&(exp(-x()) * g.clone()), "x"), tex(&big), indef_tex(&(exp(-x()) * gp.clone()), "x"))),
        show("残りの項と打ち消し合うので", format!("{} + C", tex(&big))),
    ];
    Ok(indefinite(f, steps, big.clone(), big, &points(ALL)).alt(alt))
}

fn quotient(p: &Params) -> Result<Built, String> {
    let (which, a) = (p.i("g"), p.i("a"));
    let ax = num(a) * x();
    let g = match which {
        0 => sin(ax.clone()),
        1 => cos(ax.clone()),
        _ => exp(ax.clone()),
    };
    let numerator = add(vec![x() * g.deriv('x'), -g.clone()]);
    let f = numerator.clone() / powi(x(), 2);
    let big = g.clone() / x();
    let steps = vec![
        show(
            format!("商の微分 $\\left(\\frac{{g(x)}}{{x}}\\right)'=\\frac{{xg'(x)-g(x)}}{{x^2}}$ の形で、$g(x)={}$", tex(&g)),
            format!("{} = \\left({}\\right)'", tex(&f), tex(&big)),
        ),
        show("よって", format!("{} + C", tex(&big))),
    ];
    Ok(indefinite(f, steps, big.clone(), big, &points(POSITIVE)).statement("次の不定積分を求めよ。ただし $x>0$ とする。"))
}

fn exp_rational_split(p: &Params) -> Result<Built, String> {
    let k = p.i("k");
    let f = lin(1, k - 1) * exp(x()) / powi(lin(1, k), 2);
    let split = exp(x()) * add(vec![recip(lin(1, k)), -powi(lin(1, k), -2)]);
    let big = exp(x()) / lin(1, k);
    let steps = vec![
        show(format!("分子を $(x+{k})-1$ と見て分ける"), format!("{} = {}", tex(&f), tex(&split))),
        show(format!("$f(x)=\\frac{{1}}{{x+{k}}}$ とすると $e^x\\{{f(x)+f'(x)\\}}$ の形"), format!("{} = \\left({}\\right)'", tex(&split), tex(&big))),
        show("よって", format!("{} + C", tex(&big))),
    ];
    let alt = vec![
        show(
            format!("$\\frac{{1}}{{(x+{k})^2}}$ を積分する側、${}$ を微分する側にして部分積分する", tex(&(lin(1, k - 1) * exp(x())))),
            format!("{} = -\\frac{{{}e^x}}{{x+{k}}} + \\int e^x\\,dx", indef_tex(&f, "x"), tex_factor_lin(k - 1)),
        ),
        show("整理すると", format!("{} + C", tex(&big))),
    ];
    Ok(indefinite(f, steps, big.clone(), big, &points(POSITIVE)).statement(format!("次の不定積分を求めよ。ただし $x>-{k}$ とする。")).alt(alt))
}

fn tex_factor_lin(c: i128) -> String {
    if c == 0 {
        "x ".into()
    } else {
        format!("({}) ", tex(&lin(1, c)))
    }
}

/// ∫ e^{ax} sin bx, ∫ e^{ax} cos bx
pub fn cyclic(a: i128, b: i128, use_cos: bool) -> (Expr, Expr) {
    let (ax, bx) = (num(a) * x(), num(b) * x());
    let d = a * a + b * b;
    // e^{ax}(k1·T1 + k2·T2)/d with the common factor (and the sign of k1) taken outside
    let (f, k1, t1, k2, t2) = if use_cos {
        (exp(ax.clone()) * cos(bx.clone()), a, cos(bx.clone()), b, sin(bx))
    } else {
        (exp(ax.clone()) * sin(bx.clone()), a, sin(bx.clone()), -b, cos(bx))
    };
    let mut g = gcd_int(k1, k2);
    if k1 < 0 {
        g = -g;
    }
    (f, nq(q(g, d)) * exp(ax) * add(vec![num(k1 / g) * t1, num(k2 / g) * t2]))
}

/// " + c" or " - |c|" with c written as a coefficient.
fn signed(c: Q) -> String {
    if c < qi(0) {
        format!(" - {}", coef(&nq(-c)))
    } else {
        format!(" + {}", coef(&nq(c)))
    }
}

fn cyclic_steps(a: i128, b: i128, use_cos: bool, f: &Expr, big: &Expr) -> (Vec<Step>, Vec<Step>) {
    let rule = if use_cos {
        "$\\int e^{ax}\\cos bx\\,dx=\\frac{e^{ax}(a\\cos bx+b\\sin bx)}{a^2+b^2}+C$"
    } else {
        "$\\int e^{ax}\\sin bx\\,dx=\\frac{e^{ax}(a\\sin bx-b\\cos bx)}{a^2+b^2}+C$"
    };
    let steps = vec![
        show(format!("同型出現の公式 {rule} で $a={a},\\ b={b}$"), format!("{} = {} + C", indef_tex(f, "x"), tex(big))),
    ];
    let (ax, bx) = (num(a) * x(), num(b) * x());
    let e = exp(ax.clone());
    let (t1, t2) = if use_cos { (cos(bx.clone()), sin(bx.clone())) } else { (sin(bx.clone()), cos(bx.clone())) };
    // I = (1/a)e T1 ∓ (b/a)∫e T2,  ∫e T2 = (1/a)e T2 ± (b/a) I
    let s = if use_cos { 1 } else { -1 };
    let first = nq(q(1, a)) * e.clone() * t1.clone();
    let rhs = add(vec![first.clone(), nq(q(s * b, a * a)) * e.clone() * t2.clone()]);
    let i_name = format!("I={}", indef_tex(&(e.clone() * t1.clone()), "x"));
    let alt = vec![
        show(
            format!("${i_name}$ とおき、$e^{{{}}}$ を積分する側にして部分積分する", tex(&ax)),
            format!("I = {}{}{}", tex(&first), signed(q(s * b, a)), indef_tex(&(e.clone() * t2.clone()), "x")),
        ),
        show(
            "もう一度部分積分すると同じ積分 $I$ が現れるので、$I$ についての方程式にする",
            format!("I = {}{}I", tex(&rhs), signed(q(-b * b, a * a))),
        ),
        show("移項して解くと", format!("{}I = {} \\quad\\text{{より}}\\quad I = {} + C", tex(&nq(q(a * a + b * b, a * a))), tex(&rhs), tex(big))),
    ];
    (steps, alt)
}

fn exp_sin(p: &Params) -> Result<Built, String> {
    let (a, use_cos, c) = (p.i("a"), p.i("cos") == 1, p.i("c"));
    let (f0, big0) = cyclic(a, 1, use_cos);
    let (f, big) = (num(c) * f0, num(c) * big0);
    let (steps, alt) = cyclic_steps(a, 1, use_cos, &f, &big);
    Ok(indefinite(f, steps, big.clone(), big, &points(ALL)).alt(alt))
}

fn exp_scaled(p: &Params) -> Result<Built, String> {
    let (a, b, use_cos) = (p.i("a"), p.i("b"), p.i("cos") == 1);
    let (f, big) = cyclic(a, b, use_cos);
    let (steps, alt) = cyclic_steps(a, b, use_cos, &f, &big);
    Ok(indefinite(f, steps, big.clone(), big, &points(ALL)).alt(alt))
}

fn log_argument(p: &Params) -> Result<Built, String> {
    let (use_cos, c) = (p.i("cos") == 1, p.i("c"));
    let lx = ln(x());
    let (f, big) = if use_cos {
        (num(c) * cos(lx.clone()), nq(q(c, 2)) * x() * add(vec![sin(lx.clone()), cos(lx.clone())]))
    } else {
        (num(c) * sin(lx.clone()), nq(q(c, 2)) * x() * add(vec![sin(lx.clone()), -cos(lx.clone())]))
    };
    let g = if use_cos { "\\cos" } else { "\\sin" };
    let steps = vec![
        show("$x=e^t$ とおくと $dx=e^t\\,dt$", format!("{} = {}\\int e^t {g} t\\,dt", indef_tex(&f, "x"), if c == 1 { String::new() } else { c.to_string() })),
        show("同型出現の公式を使い、$t=\\log x$、$e^t=x$ に戻す", format!("{} + C", tex(&big))),
    ];
    let alt = vec![
        show("1を微分の形とみて部分積分する", format!("\\int {g}(\\log x)\\,dx = x{g}(\\log x) {} \\int {}(\\log x)\\,dx", if use_cos { "+" } else { "-" }, if use_cos { "\\sin" } else { "\\cos" })),
        show("もう一度部分積分すると同じ積分が現れるので、方程式を解いて", format!("{} + C", tex(&big))),
    ];
    Ok(indefinite(f, steps, big.clone(), big, &points(POSITIVE)).statement("次の不定積分を求めよ。ただし $x>0$ とする。").alt(alt))
}

pub fn gcd_int(a: i128, b: i128) -> i128 {
    if b == 0 {
        a.abs()
    } else {
        gcd_int(b, a % b)
    }
}
