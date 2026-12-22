//! 基本公式：power_basic, elementary_basic, linear_inner, definite_basic,
//! 変形：expand_divide, absolute_value.
use super::{def, points, Def, ALL, POSITIVE};
use crate::expr::*;
use crate::model::*;

pub fn defs() -> Vec<Def> {
    vec![
        def("power_basic", "integer_power", || grid(&[("a", vec![-2, -1, 1, 2]), ("b", range(-3, 3)), ("c", range(-5, 5))]), || params(&[("a", 1), ("b", -2), ("c", 1)]), integer_power),
        def("power_basic", "negative_fractional", || grid(&[("a", vec![1, 2, 3, -1]), ("p", vec![-3, -2]), ("b", vec![1, 2, 3, -1]), ("r", vec![1, 3, -1])]), || params(&[("a", 1), ("p", -3), ("b", 1), ("r", 1)]), negative_fractional),
        def("power_basic", "reciprocal_exception", || grid(&[("m", vec![2, 3]), ("c", nonzero(-3, 3)), ("k", vec![1, 2])]), || params(&[("m", 2), ("c", 1), ("k", 1)]), reciprocal_exception),
        def("elementary_basic", "sin_cos", || grid(&[("a", nonzero(-3, 3)), ("b", nonzero(-3, 3))]), || params(&[("a", 2), ("b", -1)]), sin_cos),
        def("elementary_basic", "exp_base", || grid(&[("a", vec![1, 2, 3, -1]), ("base", vec![2, 3, 10])]), || params(&[("a", 1), ("base", 2)]), exp_base),
        def("elementary_basic", "reciprocal_cos_squared", || grid(&[("a", vec![1, 2, 3, 4, 5, -1, -2]), ("b", vec![0, 1, -1, 2])]), || params(&[("a", 3), ("b", 0)]), reciprocal_cos_squared),
        def("linear_inner", "power_linear", || grid(&[("a", vec![2, 3, 4, -1, -2]), ("b", vec![1, 2, 3, -1, -3]), ("n", range(3, 6))]), || params(&[("a", 2), ("b", 1), ("n", 5)]), power_linear),
        def("linear_inner", "exp_linear", || grid(&[("a", vec![2, 3, 4, -1, -2]), ("b", range(-3, 3))]), || params(&[("a", 3), ("b", -1)]), exp_linear),
        def("linear_inner", "trig_linear", || grid(&[("cos", vec![0, 1]), ("a", range(1, 4)), ("k", vec![2, 3, 4, -2, -4])]), || params(&[("cos", 0), ("a", 2), ("k", 4)]), trig_linear),
        def("linear_inner", "log_linear", || grid(&[("a", vec![2, 3, 4, -1, -2]), ("b", vec![1, 3, 5, -1, -3])]), || params(&[("a", 2), ("b", 3)]), log_linear),
        def("definite_basic", "polynomial", || grid(&[("a", vec![1, -1, 2, 3]), ("b", range(-3, 3)), ("c", range(-2, 2)), ("l", vec![-1, 0, 1]), ("u", vec![1, 2, 3])]).into_iter().filter(|p| p.i("u") > p.i("l")).collect(), || params(&[("a", 1), ("b", -1), ("c", 0), ("l", 0), ("u", 2)]), definite_polynomial),
        def("definite_basic", "trig", || grid(&[("cos", vec![0, 1]), ("a", vec![1, 2, 3]), ("l", vec![0, 2, 3]), ("u", vec![4, 6, 8, 12])]), || params(&[("cos", 1), ("a", 1), ("l", 0), ("u", 6)]), definite_trig),
        def("definite_basic", "reversed_bounds", || grid(&[("c", vec![1, 2, 3]), ("m", vec![1, 2, 3]), ("l", vec![1, 2, 3]), ("u", vec![0, -1])]), || params(&[("c", 1), ("m", 2), ("l", 2), ("u", 0)]), reversed_bounds),
        def("definite_basic", "one_sixth", || grid(&[("k", vec![1, -1, 2, 3]), ("al", range(-3, 2)), ("w", range(1, 4))]), || params(&[("k", 1), ("al", -1), ("w", 3)]), one_sixth),
        def("definite_basic", "one_twelfth", || grid(&[("al", range(-3, 2)), ("w", range(1, 3))]), || params(&[("al", -1), ("w", 3)]), one_twelfth),
        def("definite_basic", "exp_log", || grid(&[("a", vec![1, 2, 3]), ("b", vec![0, 1, 2]), ("m", vec![1, 2])]), || params(&[("a", 1), ("b", 1), ("m", 1)]), exp_log),
        def("expand_divide", "root_expand", || grid(&[("c", vec![1, 2, 3, -1])]), || params(&[("c", 1)]), root_expand),
        def("expand_divide", "exp_split", || grid(&[("m", vec![2, 3]), ("c", vec![1, 2, -1, 3])]), || params(&[("m", 2), ("c", 1)]), exp_split),
        def("expand_divide", "tan_square", || grid(&[("a", vec![1, 2, 3]), ("b", vec![0, 1, 2])]), || params(&[("a", 1), ("b", 0)]), tan_square),
        def("expand_divide", "polynomial_division", || grid(&[("c", vec![1, 2, 3, -1, -2]), ("r", vec![1, 2, -1, -2])]), || params(&[("c", 1), ("r", 1)]), polynomial_division),
        def("absolute_value", "trig_split", || grid(&[("cos", vec![0, 1]), ("m", vec![1, 2, 3])]), || params(&[("cos", 1), ("m", 1)]), abs_trig),
        def("absolute_value", "exp_split", || grid(&[("m", vec![1, 2]), ("u", vec![2, 3])]).into_iter().filter(|p| p.i("u") > p.i("m")).collect(), || params(&[("m", 1), ("u", 2)]), abs_exp),
        def("absolute_value", "root_double_angle", || vec![params(&[("s", -1), ("u", 6)]), params(&[("s", -1), ("u", 9)]), params(&[("s", -1), ("u", 12)]), params(&[("s", -1), ("u", 18)]), params(&[("s", 1), ("u", 12)]), params(&[("s", 1), ("u", 18)]), params(&[("s", 1), ("u", 24)])], || params(&[("s", -1), ("u", 12)]), abs_root_double),
        def("absolute_value", "polynomial_split", || grid(&[("al", vec![0, 1, -1]), ("w", vec![1, 2, 3])]), || params(&[("al", 1), ("w", 1)]), abs_poly),
    ]
}

const FORMULA: &str = "$\\int x^n\\,dx=\\frac{x^{n+1}}{n+1}+C$ を項ごとに使うと";

fn integer_power(p: &Params) -> Result<Built, String> {
    let (a, b, c) = (p.q("a"), p.q("b"), p.q("c"));
    let f = poly(&[(a * qi(3), 2), (b * qi(2), 1), (c, 0)]);
    let big = poly(&[(a, 3), (b, 2), (c, 1)]);
    let steps = vec![show(FORMULA, format!("{} = {} + C", indef_tex(&f, "x"), tex(&big)))];
    Ok(indefinite(f, steps, big.clone(), big, &points(ALL)))
}

fn negative_fractional(p: &Params) -> Result<Built, String> {
    let (a, pw, b, r) = (p.q("a"), p.q("p"), p.q("b"), q(p.i("r"), 2));
    let f = add(vec![nq(a) * pow(x(), pw), nq(b) * pow(x(), r)]);
    let big = add(vec![nq(a / (pw + qi(1))) * pow(x(), pw + qi(1)), nq(b / (r + qi(1))) * pow(x(), r + qi(1))]);
    let steps = vec![
        show("指数の形に書き直す", format!("{} = {}", tex(&f), format!("{}x^{{{}}} {} {}x^{{{}}}", coef_tex(a), pw.to_integer(), if b < qi(0) { "-" } else { "+" }, coef_tex(abs_q(b)), tex(&nq(r))))),
        show(FORMULA, format!("{} + C", tex(&big))),
    ];
    Ok(indefinite(f, steps, big.clone(), big, &points(POSITIVE)).statement("次の不定積分を求めよ。ただし $x>0$ とする。"))
}

pub fn coef_tex(c: Q) -> String {
    if c == qi(1) {
        String::new()
    } else if c == qi(-1) {
        "-".into()
    } else {
        tex(&nq(c))
    }
}
pub fn abs_q(c: Q) -> Q {
    if c < qi(0) {
        -c
    } else {
        c
    }
}

fn reciprocal_exception(p: &Params) -> Result<Built, String> {
    let (m, c, k) = (p.i("m"), p.q("c"), p.q("k"));
    let f = add(vec![nq(k) * powi(x(), m), nq(c)]) / x();
    let split = add(vec![nq(k) * powi(x(), m - 1), nq(c) / x()]);
    let big = add(vec![nq(k / qi(m)) * powi(x(), m), nq(c) * ln_abs(x())]);
    let steps = vec![
        show("分子の各項を $x$ で割る", format!("{} = {}", tex(&f), tex(&split))),
        show("$x^{-1}$ の項だけは指数 $-1$ の例外で、$\\int\\frac{dx}{x}=\\log|x|+C$ を使う", format!("{} + C", tex(&big))),
    ];
    Ok(indefinite(f, steps, big.clone(), big, &points(|v| v.abs() > 0.1)))
}

fn sin_cos(p: &Params) -> Result<Built, String> {
    let (a, b) = (p.e("a"), p.e("b"));
    let f = add(vec![a.clone() * sin(x()), b.clone() * cos(x())]);
    let big = add(vec![-(a * cos(x())), b * sin(x())]);
    let steps = vec![show("$\\int\\sin x\\,dx=-\\cos x+C$、$\\int\\cos x\\,dx=\\sin x+C$ を使うと", format!("{} + C", tex(&big)))];
    Ok(indefinite(f, steps, big.clone(), big, &points(ALL)))
}

fn exp_base(p: &Params) -> Result<Built, String> {
    let (a, base) = (p.e("a"), p.i("base"));
    let f = add(vec![a.clone() * exp(x()), apow(base, x())]);
    // log of the base itself (log 10, not log 2 + log 5)
    let big = add(vec![a * exp(x()), apow(base, x()) / Expr::F(Fun::Log, Box::new(num(base)))]);
    let steps = vec![show(
        "$\\int e^x\\,dx=e^x+C$、$\\int a^x\\,dx=\\frac{a^x}{\\log a}+C$ を使うと",
        format!("{} + C", tex(&big)),
    )];
    Ok(indefinite(f, steps, big.clone(), big, &points(ALL)))
}

fn reciprocal_cos_squared(p: &Params) -> Result<Built, String> {
    let (a, b) = (p.e("a"), p.e("b"));
    let f = add(vec![a.clone() / powi(cos(x()), 2), b.clone() * sin(x())]);
    let big = add(vec![a * tan(x()), -(b * cos(x()))]);
    let steps = vec![show("$(\\tan x)'=\\frac{1}{\\cos^2 x}$ から $\\int\\frac{dx}{\\cos^2 x}=\\tan x+C$ を使うと", format!("{} + C", tex(&big)))];
    Ok(indefinite(f, steps, big.clone(), big, &points(|v| v.abs() < 1.4)))
}

fn power_linear(p: &Params) -> Result<Built, String> {
    let (a, b, n) = (p.i("a"), p.i("b"), p.i("n"));
    let u = lin(a, b);
    let f = powi(u.clone(), n);
    let big = nq(q(1, a * (n + 1))) * powi(u, n + 1);
    let steps = vec![show(
        "$\\int (ax+b)^n\\,dx=\\frac{(ax+b)^{n+1}}{a(n+1)}+C$ を使うと",
        format!("{} + C", tex(&big)),
    )];
    Ok(indefinite(f, steps, big.clone(), big, &points(ALL)))
}

fn exp_linear(p: &Params) -> Result<Built, String> {
    let (a, b) = (p.i("a"), p.i("b"));
    let f = exp(lin(a, b));
    let big = nq(q(1, a)) * f.clone();
    let steps = vec![show("$\\int e^{ax+b}\\,dx=\\frac{1}{a}e^{ax+b}+C$ を使うと", format!("{} + C", tex(&big)))];
    Ok(indefinite(f, steps, big.clone(), big, &points(ALL)))
}

fn trig_linear(p: &Params) -> Result<Built, String> {
    let (use_cos, a, k) = (p.i("cos") == 1, p.i("a"), p.i("k"));
    let u = add(vec![num(a) * x(), pik(k)]);
    let (f, big, rule) = if use_cos {
        (cos(u.clone()), nq(q(1, a)) * sin(u), "$\\int\\cos(ax+b)\\,dx=\\frac{1}{a}\\sin(ax+b)+C$")
    } else {
        (sin(u.clone()), nq(q(-1, a)) * cos(u), "$\\int\\sin(ax+b)\\,dx=-\\frac{1}{a}\\cos(ax+b)+C$")
    };
    let steps = vec![show(format!("{rule} を使うと"), format!("{} + C", tex(&big)))];
    Ok(indefinite(f, steps, big.clone(), big, &points(ALL)))
}

fn log_linear(p: &Params) -> Result<Built, String> {
    let (a, b) = (p.i("a"), p.i("b"));
    let f = recip(lin(a, b));
    let big = nq(q(1, a)) * ln_abs(lin(a, b));
    let steps = vec![show("$\\int\\frac{dx}{ax+b}=\\frac{1}{a}\\log|ax+b|+C$ を使うと", format!("{} + C", tex(&big)))];
    let root = -(b as f64) / (a as f64);
    Ok(indefinite(f, steps, big.clone(), big, &points(|v| (v - root).abs() > 0.1)))
}

/// Antiderivative, bracket and value of a definite integral.
pub fn bracket_steps(f: &Expr, big: &Expr, a: &Expr, b: &Expr) -> (Vec<Step>, Expr) {
    let (bracket, value) = eval_bracket(big, 'x', a, b);
    (
        vec![show("原始関数を求めて代入する", format!("{} = {} = {}", integral_tex(f, a, b, "x"), bracket, tex(&value)))],
        value,
    )
}

fn definite_polynomial(p: &Params) -> Result<Built, String> {
    let (a, b, c) = (p.q("a"), p.q("b"), p.q("c"));
    let f = poly(&[(a, 2), (b, 1), (c, 0)]);
    let big = poly(&[(a / qi(3), 3), (b / qi(2), 2), (c, 1)]);
    let (lo, hi) = (p.e("l"), p.e("u"));
    let (steps, value) = bracket_steps(&f, &big, &lo, &hi);
    Ok(definite(f, lo, hi, value, steps))
}

fn definite_trig(p: &Params) -> Result<Built, String> {
    let (use_cos, a) = (p.i("cos") == 1, p.e("a"));
    let (lo, hi) = (pik(p.i("l")), pik(p.i("u")));
    let (f, big) = if use_cos { (a.clone() * cos(x()), a * sin(x())) } else { (a.clone() * sin(x()), -(a * cos(x()))) };
    let (steps, value) = bracket_steps(&f, &big, &lo, &hi);
    Ok(definite(f, lo, hi, value, steps))
}

fn reversed_bounds(p: &Params) -> Result<Built, String> {
    let (c, m) = (p.q("c"), p.i("m"));
    let f = nq(c) * powi(x(), m);
    let big = nq(c / qi(m + 1)) * powi(x(), m + 1);
    let (lo, hi) = (p.e("l"), p.e("u"));
    let (mut steps, value) = bracket_steps(&f, &big, &lo, &hi);
    steps.insert(0, say("上端が下端より小さくても、原始関数に上端・下端の順に代入する式はそのまま使える。"));
    Ok(definite(f, lo, hi, value, steps))
}

fn one_sixth(p: &Params) -> Result<Built, String> {
    let (k, al, w) = (p.i("k"), p.i("al"), p.i("w"));
    let be = al + w;
    let f = num(k) * lin(1, -al) * lin(1, -be);
    let value = nq(q(-k * w * w * w, 6));
    let steps = vec![
        show("$\\int_\\alpha^\\beta (x-\\alpha)(x-\\beta)\\,dx=-\\frac{(\\beta-\\alpha)^3}{6}$ を使う", format!("\\alpha={al},\\ \\beta={be}")),
        show("よって", format!("{} = {}", integral_tex(&f, &num(al), &num(be), "x"), tex(&value))),
    ];
    Ok(definite(f, num(al), num(be), value, steps))
}

fn one_twelfth(p: &Params) -> Result<Built, String> {
    let (al, w) = (p.i("al"), p.i("w"));
    let be = al + w;
    let f = powi(lin(1, -al), 2) * lin(1, -be);
    let value = nq(q(-w * w * w * w, 12));
    let steps = vec![
        show("$\\int_\\alpha^\\beta (x-\\alpha)^2(x-\\beta)\\,dx=-\\frac{(\\beta-\\alpha)^4}{12}$ を使う", format!("\\alpha={al},\\ \\beta={be}")),
        show("よって", format!("{} = {}", integral_tex(&f, &num(al), &num(be), "x"), tex(&value))),
    ];
    Ok(definite(f, num(al), num(be), value, steps))
}

fn exp_log(p: &Params) -> Result<Built, String> {
    let (a, b, m) = (p.e("a"), p.e("b"), p.i("m"));
    let f = add(vec![a.clone() / x(), b.clone()]);
    let big = add(vec![a * ln(x()), b * x()]);
    let (lo, hi) = (one(), exp(num(m)));
    let (steps, value) = bracket_steps(&f, &big, &lo, &hi);
    Ok(definite(f, lo, hi, value, steps))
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

fn abs_trig(p: &Params) -> Result<Built, String> {
    // ∫_0^{mπ} |cos x| or |sin x| = 2m
    let (use_cos, m) = (p.i("cos") == 1, p.i("m"));
    let (g, name, first) = if use_cos {
        (cos(x()), "\\cos", "2\\int_0^{\\frac{\\pi}{2}} \\cos x\\,dx = 2\\left[\\sin x\\right]_0^{\\frac{\\pi}{2}} = 2")
    } else {
        (sin(x()), "\\sin", "\\int_0^{\\pi} \\sin x\\,dx = \\left[-\\cos x\\right]_0^{\\pi} = 2")
    };
    let f = abs(g);
    let hi = num(m) * pi();
    let value = num(2 * m);
    let mut steps = vec![show(
        format!("${name} x$ は $\\pi$ ごとに符号が入れかわるので、$|{name} x|$ は周期 $\\pi$ の関数。1周期分を、符号が一定の区間に分けて計算する"),
        format!("\\int_0^{{\\pi}} \\left|{name} x\\right| dx = {first}"),
    )];
    steps.push(show(
        format!("区間 $0\\le x\\le {}$ にはこれが {m} 周期分あるので", tex(&hi)),
        format!("{} = 2 \\times {m} = {}", integral_tex(&f, &zero(), &hi, "x"), tex(&value)),
    ));
    Ok(definite(f, zero(), hi, value, steps))
}

fn abs_exp(p: &Params) -> Result<Built, String> {
    // ∫_0^u |e^x - e^m| dx, split at x = m
    let (m, u) = (p.i("m"), p.i("u"));
    let em = exp(num(m));
    let f = abs(exp(x()) - em.clone());
    let left = expand(&(em.clone() * num(m) - (em.clone() - one())));
    let right = expand(&((exp(num(u)) - em.clone()) - em.clone() * num(u - m)));
    let value = expand(&(left.clone() + right.clone()));
    let steps = vec![
        show(format!("$e^x-e^{{{m}}}$ の符号は $x={m}$ で変わる"), format!("{} = \\int_0^{{{m}}} (e^{{{m}}}-e^x)\\,dx + \\int_{{{m}}}^{{{u}}} (e^x-e^{{{m}}})\\,dx", integral_tex(&f, &zero(), &num(u), "x"))),
        show("それぞれ計算すると", format!("{} + \\left({}\\right) = {}", tex(&left), tex(&right), tex(&value))),
    ];
    Ok(definite(f, zero(), num(u), value, steps))
}

fn abs_poly(p: &Params) -> Result<Built, String> {
    // |(x-al)(x-be)| on [al-1, be+1]: three pieces
    let (al, w) = (p.i("al"), p.i("w"));
    let be = al + w;
    let (lo, hi) = (al - 1, be + 1);
    let inner = expand(&(lin(1, -al) * lin(1, -be)));
    let f = abs(inner.clone());
    let big = poly(&[(q(1, 3), 3), (q(-(al + be), 2), 2), (qi(al * be), 1)]);
    let piece = |a: i128, b: i128| expand(&(big.subs('x', &num(b)) - big.subs('x', &num(a))));
    let (p1, p2, p3) = (piece(lo, al), -piece(al, be), piece(be, hi));
    let value = expand(&add(vec![p1.clone(), p2.clone(), p3.clone()]));
    let steps = vec![
        show(
            format!("中身は $x={al},\\ {be}$ で符号が変わるので、3つの区間に分ける"),
            format!(
                "\\int_{{{lo}}}^{{{al}}} ({}) dx - \\int_{{{al}}}^{{{be}}} ({}) dx + \\int_{{{be}}}^{{{hi}}} ({}) dx",
                tex(&inner),
                tex(&inner),
                tex(&inner)
            ),
        ),
        show("原始関数", format!("F(x) = {}", tex(&big))),
        show("各区間の値を足すと", format!("{} + {} + {} = {}", tex(&p1), tex(&p2), tex(&p3), tex(&value))),
    ];
    Ok(definite(f, num(lo), num(hi), value, steps))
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
