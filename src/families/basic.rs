//! 基本公式：power_basic, elementary_basic, linear_inner, definite_basic,
//! 変形：expand_divide, absolute_value.
use super::{def, points, Def, ALL, POSITIVE};
use crate::expr::*;
use crate::model::*;

pub fn defs() -> Vec<Def> {
    vec![
        def("expand_divide", "root_expand", || grid(&[("c", vec![1, 2, 3, -1])]), || params(&[("c", 1)]), root_expand),
        def("expand_divide", "exp_split", || grid(&[("m", vec![2, 3]), ("c", vec![1, 2, -1, 3])]), || params(&[("m", 2), ("c", 1)]), exp_split),
        def("expand_divide", "tan_square", || grid(&[("a", vec![1, 2, 3]), ("b", vec![0, 1, 2])]), || params(&[("a", 1), ("b", 0)]), tan_square),
        def("expand_divide", "polynomial_division", || grid(&[("c", vec![1, 2, 3, -1, -2]), ("r", vec![1, 2, -1, -2])]), || params(&[("c", 1), ("r", 1)]), polynomial_division),
        def("absolute_value", "root_double_angle", || vec![params(&[("s", -1), ("u", 6)]), params(&[("s", -1), ("u", 9)]), params(&[("s", -1), ("u", 12)]), params(&[("s", -1), ("u", 18)]), params(&[("s", 1), ("u", 12)]), params(&[("s", 1), ("u", 18)]), params(&[("s", 1), ("u", 24)])], || params(&[("s", -1), ("u", 12)]), abs_root_double),
    ]
}

fn root_expand(p: &Params) -> Result<Built, String> {
    let c = p.i("c");
    let f = powi(add(vec![sqrt(x()), num(c)]), 2) / x();
    let expanded = add(vec![one(), nq(qi(2 * c)) * pow(x(), q(-1, 2)), nq(qi(c * c)) / x()]);
    let raw = add(vec![x(), nq(qi(4 * c)) * sqrt(x()), nq(qi(c * c)) * ln_abs(x())]);
    let fin = add(vec![x(), nq(qi(4 * c)) * sqrt(x()), nq(qi(c * c)) * ln(x())]);
    let steps = vec![
        show("分子を展開して $x$ で割る", format!("{} = {}", tex(&f), tex(&expanded))),
        show("項ごとに積分すると", format!("{} + C", tex(&raw))),
        say("$x>0$ なので絶対値は外せる。"),
    ];
    Ok(indefinite(f, steps, raw, fin, &points(POSITIVE)))
}

fn exp_split(p: &Params) -> Result<Built, String> {
    let (m, c) = (p.i("m"), p.i("c"));
    let f = add(vec![exp(num(m) * x()), num(c)]) / exp(x());
    let split = add(vec![exp(num(m - 1) * x()), num(c) * exp(-x())]);
    let big = add(vec![nq(q(1, m - 1)) * exp(num(m - 1) * x()), num(-c) * exp(-x())]);
    let steps = vec![
        show("分子の各項を $e^x$ で割る", format!("\\frac{{e^{{{}x}} {} {}}}{{e^x}} = {}", m, if c < 0 { "-" } else { "+" }, c.abs(), tex(&split))),
        show("項ごとに積分すると", format!("{} + C", tex(&big))),
    ];
    let shown = format!("\\frac{{e^{{{}x}} {} {}}}{{e^x}}", m, if c < 0 { "-" } else { "+" }, c.abs());
    Ok(indefinite(f, steps, big.clone(), big, &points(ALL)).shown(&shown))
}

fn tan_square(p: &Params) -> Result<Built, String> {
    let (a, b) = (p.i("a"), p.i("b"));
    let f = add(vec![num(a) * powi(tan(x()), 2), num(b)]);
    let rewritten = add(vec![num(a) / powi(cos(x()), 2), num(b - a)]);
    let big = add(vec![num(a) * tan(x()), num(b - a) * x()]);
    let steps = vec![
        show("$\\tan^2 x=\\frac{1}{\\cos^2 x}-1$ で書き換える", format!("{} = {}", tex(&f), tex(&rewritten))),
        show("項ごとに積分すると", format!("{} + C", tex(&big))),
    ];
    Ok(indefinite(f, steps, big.clone(), big, &points(|v| v.abs() < 1.4)))
}

fn polynomial_division(p: &Params) -> Result<Built, String> {
    // (x² + c)/(x + r) = x - r + (r² + c)/(x + r)
    let (c, r) = (p.i("c"), p.i("r"));
    let rem = r * r + c;
    if rem == 0 {
        return Err("割り切れる".into());
    }
    let f = add(vec![powi(x(), 2), num(c)]) / lin(1, r);
    let quotient = add(vec![x(), num(-r), num(rem) / lin(1, r)]);
    let big = add(vec![nq(q(1, 2)) * powi(x(), 2), num(-r) * x(), num(rem) * ln_abs(lin(1, r))]);
    let steps = vec![
        show("分子を分母で割る", format!("{} = {}", tex(&f), tex(&quotient))),
        show("項ごとに積分すると", format!("{} + C", tex(&big))),
    ];
    Ok(indefinite(f, steps, big.clone(), big, &points(|v| (v + r as f64).abs() > 0.1)))
}

fn abs_root_double(p: &Params) -> Result<Built, String> {
    // ∫_0^U √(1 + s sin 2x) dx = ∫_0^U |sin x + s cos x| dx
    let (s, u) = (p.i("s"), p.i("u"));
    let hi = pik(u);
    let f = sqrt(add(vec![one(), num(s) * sin(num(2) * x())]));
    let big = add(vec![-cos(x()), num(s) * sin(x())]);
    // zeros of g in twelfths of π: tan x = -s
    let first = if s < 0 { 3 } else { 9 };
    let mut cuts = vec![0];
    let mut z = first;
    while z < u {
        cuts.push(z);
        z += 12;
    }
    cuts.push(u);
    let gv = |v: f64| v.sin() + (s as f64) * v.cos();
    let sc = if s < 0 { "-" } else { "+" };
    let mut pieces = Vec::new();
    let mut brackets = Vec::new();
    let mut parts = Vec::new();
    for w in cuts.windows(2) {
        let (l, r) = (w[0], w[1]);
        let mid = (l + r) as f64 / 24.0 * std::f64::consts::PI;
        let sign = if gv(mid) > 0.0 { 1 } else { -1 };
        let gi = if sign * s > 0 {
            add(vec![num(sign) * sin(x()), num(sign * s) * cos(x())])
        } else {
            add(vec![num(sign * s) * cos(x()), num(sign) * sin(x())])
        };
        let bi = expand(&(num(sign) * big.clone()));
        let (bt, val) = eval_bracket(&bi, 'x', &pik(l), &pik(r));
        pieces.push(integral_tex(&gi, &pik(l), &pik(r), "x"));
        brackets.push(bt);
        parts.push(val);
    }
    let value = tidy(&expand(&add(parts.clone())));
    let steps = vec![
        show(
            format!("$\\sin^2x+\\cos^2x=1$、$\\sin 2x=2\\sin x\\cos x$ より $1{sc}\\sin 2x=(\\sin x{sc}\\cos x)^2$"),
            format!("{} = \\left|\\sin x{sc}\\cos x\\right|", tex(&f)),
        ),
        show(
            format!("$\\sin x{sc}\\cos x=\\sqrt{{2}}\\sin\\left(x{}\\frac{{\\pi}}{{4}}\\right)$ の符号で区間を分ける", if s < 0 { "-" } else { "+" }),
            format!("{} = {}", integral_tex(&f, &zero(), &hi, "x"), pieces.join(" + ")),
        ),
        show("それぞれ計算すると", format!("{} = {}", brackets.join(" + "), parts.iter().map(|v| if matches!(v, Expr::Add(_)) { format!("\\left({}\\right)", tex(v)) } else { tex(v) }).collect::<Vec<_>>().join(" + "))),
        show("よって", tex(&value)),
    ];
    Ok(definite(f, zero(), hi, value, steps))
}
