//! 部分積分：parts_single, parts_repeated, parts_with_substitution.
use super::basic::bracket_steps;
use super::{def, points, Def, ALL, POSITIVE};
use crate::expr::*;
use crate::model::*;

pub fn defs() -> Vec<Def> {
    vec![
        def("parts_single", "poly_exp", || grid(&[("a", vec![1, 2]), ("b", vec![0, 1, -1, 2]), ("c", vec![1, -1, 2])]), || params(&[("a", 1), ("b", 0), ("c", 1)]), poly_exp),
        def("parts_single", "poly_trig", || grid(&[("cos", vec![0, 1]), ("a", vec![1, 2]), ("b", vec![0, 1, -1]), ("c", vec![1, 2, 3])]), || params(&[("cos", 1), ("a", 1), ("b", 0), ("c", 1)]), poly_trig),
        def("parts_single", "log_one", || grid(&[("k", vec![1, 2, 3]), ("c", vec![1, 2])]), || params(&[("k", 1), ("c", 1)]), log_one),
        def("parts_single", "poly_log", || grid(&[("m", vec![1, 2, 3]), ("c", vec![1, 2, 3])]), || params(&[("m", 1), ("c", 1)]), poly_log),
        def("parts_single", "log_over_square", || grid(&[("m", vec![2, 3]), ("c", vec![1, 2])]), || params(&[("m", 2), ("c", 1)]), log_over_square),
        def("parts_single", "x_over_cos_squared", || grid(&[("c", vec![1, 2, 3])]), || params(&[("c", 1)]), x_over_cos_squared),
        def("parts_single", "definite", || grid(&[("kind", range(0, 6))]), || params(&[("kind", 0)]), parts_definite),
        def("parts_repeated", "quadratic_exp", || grid(&[("c", vec![1, -1, 2]), ("b", vec![0, 1, -2]), ("d", vec![0, 1])]), || params(&[("c", 1), ("b", 0), ("d", 0)]), quadratic_exp),
        def("parts_repeated", "quadratic_trig", || grid(&[("cos", vec![0, 1]), ("c", vec![1, 2]), ("b", vec![0, 1])]), || params(&[("cos", 0), ("c", 1), ("b", 0)]), quadratic_trig),
        def("parts_repeated", "log_square", || grid(&[("n", vec![2, 3]), ("c", vec![1, 2])]), || params(&[("n", 2), ("c", 1)]), log_square),
        def("parts_repeated", "cubic_exp", || grid(&[("c", vec![1, -1]), ("b", vec![0, 1, -3])]), || params(&[("c", -1), ("b", 0)]), cubic_exp),
        def("parts_with_substitution", "log_linear_definite", || grid(&[("k", vec![1, 2]), ("u", vec![1, 2])]), || params(&[("k", 1), ("u", 1)]), log_linear_definite),
        def("parts_with_substitution", "log_over_linear_square", || grid(&[("a", vec![1, 2, 3]), ("k", vec![1, 2])]), || params(&[("a", 1), ("k", 1)]), log_over_linear_square),
        def("parts_with_substitution", "odd_power_exp", || grid(&[("a", vec![1, -1, 2])]), || params(&[("a", 1)]), odd_power_exp),
        def("parts_with_substitution", "exp_root", || grid(&[("g", vec![0, 1, 2]), ("a", vec![1, 2])]), || params(&[("g", 0), ("a", 1)]), exp_root),
        def("parts_with_substitution", "log_quadratic_definite", || grid(&[("a", vec![1, 2, 3]), ("k", vec![1, 2])]), || params(&[("a", 1), ("k", 1)]), log_quadratic_definite),
    ]
}

/// Successive antiderivatives of e^{cx}, sin cx or cos cx (kind 0, 1, 2).
fn chain(kind: i128, c: i128, n: usize) -> Vec<Expr> {
    let cx = num(c) * x();
    (1..=n as i128)
        .map(|k| {
            let s = nq(q(1, 1) / num_traits::pow(qi(c), k as usize));
            match kind {
                0 => s * exp(cx.clone()),
                1 => {
                    // sin → -cos, -sin, cos, sin
                    let (sign, use_cos) = [(-1, true), (-1, false), (1, true), (1, false)][((k - 1) % 4) as usize];
                    num(sign) * s * if use_cos { cos(cx.clone()) } else { sin(cx.clone()) }
                }
                _ => {
                    // cos → sin, -cos, -sin, cos
                    let (sign, use_cos) = [(1, false), (-1, true), (-1, false), (1, true)][((k - 1) % 4) as usize];
                    num(sign) * s * if use_cos { cos(cx.clone()) } else { sin(cx.clone()) }
                }
            }
        })
        .collect()
}

/// ∫ p(x) v(x) dx by repeated integration by parts (p a polynomial).
fn tabular(p: &Expr, kind: i128, c: i128) -> Expr {
    let mut derivs = vec![p.clone()];
    while !derivs.last().unwrap().is_zero() {
        let d = expand(&derivs.last().unwrap().deriv('x'));
        derivs.push(d);
    }
    derivs.pop();
    let ints = chain(kind, c, derivs.len());
    add(derivs.iter().zip(ints).enumerate().map(|(k, (d, i))| num(if k % 2 == 0 { 1 } else { -1 }) * d.clone() * i).collect())
}

/// e^{cx}·Σ(-1)^k p^{(k)}/c^{k+1}, with e^{cx} factored out.
fn exp_form(p: &Expr, c: i128) -> Expr {
    let mut derivs = vec![p.clone()];
    while !derivs.last().unwrap().is_zero() {
        let d = expand(&derivs.last().unwrap().deriv('x'));
        derivs.push(d);
    }
    derivs.pop();
    let inner = expand(&add(derivs.iter().enumerate().map(|(k, d)| nq(qi(if k % 2 == 0 { 1 } else { -1 }) / num_traits::pow(qi(c), k + 1)) * d.clone()).collect()));
    // highest power first
    let mut terms = match inner {
        Expr::Add(xs) => xs,
        other => vec![other],
    };
    terms.sort_by_key(|term| match split_coeff(term).1 {
        Expr::Pow(_, k) => -k,
        Expr::Var(_) => qi(-1),
        _ => qi(0),
    });
    add(terms) * exp(num(c) * x())
}

fn v_name(kind: i128, c: i128) -> String {
    let cx = if c == 1 { "x".to_string() } else if c == -1 { "-x".into() } else { format!("{c}x") };
    match kind {
        0 => format!("e^{{{cx}}}"),
        1 => format!("\\sin {cx}"),
        _ => format!("\\cos {cx}"),
    }
}

fn parts_steps(p: &Expr, kind: i128, c: i128, f: &Expr, big: &Expr) -> Vec<Step> {
    // ∫ p v = p V₁ − ∫ p' V₁, ∫ p' V₁ = p' V₂ − ∫ p'' V₂, …
    let mut derivs = vec![p.clone()];
    while !derivs.last().unwrap().is_zero() {
        let d = expand(&derivs.last().unwrap().deriv('x'));
        derivs.push(d);
    }
    derivs.pop();
    let vs = chain(kind, c, derivs.len());
    // p^{(k)} V_k = co · body, with the numbers taken out of both factors
    let rest = |k: usize| {
        let (cp, pb) = split_coeff(&derivs[k]);
        let (cv, vb) = split_coeff(&vs[k - 1]);
        (cp * cv, pb * vb)
    };
    let (co, body) = rest(1);
    let mut steps = vec![show(
        format!("${}$ を微分する側、${}$ を積分する側にして部分積分する", tex(p), v_name(kind, c)),
        format!("{} = {}", indef_tex(f, "x"), minus_integral(&(p.clone() * vs[0].clone()), co, &body)),
    )];
    for k in 1..derivs.len() {
        let (co, body) = rest(k);
        let done = derivs[k].clone() * vs[k].clone() / nq(co);
        let left = indef_tex(&body, "x");
        if k + 1 == derivs.len() {
            steps.push(show("残りの積分は", format!("{left} = {} + C", tex(&done))));
        } else {
            let (next, next_body) = rest(k + 1);
            steps.push(show("残りの積分にも同じように部分積分する", format!("{left} = {}", minus_integral(&done, next / co, &next_body))));
        }
    }
    steps.push(show(if derivs.len() > 2 { "順に代入して整理すると" } else { "よって" }, format!("{} + C", tex(big))));
    steps
}

/// "first − c∫ body dx", with the sign of c in front.
fn minus_integral(first: &Expr, c: Q, body: &Expr) -> String {
    let (sign, c) = if c < qi(0) { ("+", -c) } else { ("-", c) };
    format!("{} {sign} {}{}", tex(first), coef(&nq(c)), indef_tex(body, "x"))
}

fn poly_exp(p: &Params) -> Result<Built, String> {
    let (a, b, c) = (p.i("a"), p.i("b"), p.i("c"));
    let poly1 = lin(a, b);
    let f = poly1.clone() * exp(num(c) * x());
    let big = exp_form(&poly1, c);
    let steps = parts_steps(&poly1, 0, c, &f, &big);
    Ok(indefinite(f, steps, big.clone(), big, &points(ALL)))
}

fn poly_trig(p: &Params) -> Result<Built, String> {
    let (use_cos, a, b, c) = (p.i("cos") == 1, p.i("a"), p.i("b"), p.i("c"));
    let kind = if use_cos { 2 } else { 1 };
    let poly1 = lin(a, b);
    let v = if use_cos { cos(num(c) * x()) } else { sin(num(c) * x()) };
    let f = poly1.clone() * v;
    let big = tabular(&poly1, kind, c);
    let steps = parts_steps(&poly1, kind, c, &f, &big);
    Ok(indefinite(f, steps, big.clone(), big, &points(ALL)))
}

fn log_one(p: &Params) -> Result<Built, String> {
    let (k, c) = (p.i("k"), p.i("c"));
    let lg = ln(num(k) * x());
    let f = num(c) * lg.clone();
    let big = num(c) * add(vec![x() * lg.clone(), -x()]);
    let steps = vec![
        show("$1=(x)'$ とみて、$\\log$ を微分する側にして部分積分する", format!("{} = {} - \\int {}\\,dx", indef_tex(&f, "x"), tex(&(num(c) * x() * lg)), if c == 1 { "1".to_string() } else { c.to_string() })),
        show("よって", format!("{} + C", tex(&big))),
    ];
    Ok(indefinite(f, steps, big.clone(), big, &points(POSITIVE)).statement("次の不定積分を求めよ。ただし $x>0$ とする。"))
}

fn poly_log(p: &Params) -> Result<Built, String> {
    let (m, c) = (p.i("m"), p.i("c"));
    let f = num(c) * powi(x(), m) * ln(x());
    let first = nq(q(c, m + 1)) * powi(x(), m + 1) * ln(x());
    let big = add(vec![first.clone(), nq(q(-c, (m + 1) * (m + 1))) * powi(x(), m + 1)]);
    let steps = vec![
        show(format!("$\\log x$ を微分する側、${}$ を積分する側にして部分積分する", tex(&(num(c) * powi(x(), m)))), format!("{} = {} - \\int {}\\,dx", indef_tex(&f, "x"), tex(&first), tex(&(nq(q(c, m + 1)) * powi(x(), m))))),
        show("よって", format!("{} + C", tex(&big))),
    ];
    Ok(indefinite(f, steps, big.clone(), big, &points(POSITIVE)).statement("次の不定積分を求めよ。ただし $x>0$ とする。"))
}

fn log_over_square(p: &Params) -> Result<Built, String> {
    let (m, c) = (p.i("m"), p.i("c"));
    let f = num(c) * ln(x()) / powi(x(), m);
    let first = nq(q(c, 1 - m)) * powi(x(), 1 - m) * ln(x());
    let big = add(vec![first.clone(), nq(q(-c, (1 - m) * (1 - m))) * powi(x(), 1 - m)]);
    let steps = vec![
        show(format!("$\\frac{{1}}{{x^{{{m}}}}}$ を積分する側、$\\log x$ を微分する側にして部分積分する"), format!("{} = {} - \\int {}\\,dx", indef_tex(&f, "x"), tex(&first), tex(&(nq(q(c, 1 - m)) * powi(x(), -m))))),
        show("よって", format!("{} + C", tex(&big))),
    ];
    Ok(indefinite(f, steps, big.clone(), big, &points(POSITIVE)).statement("次の不定積分を求めよ。ただし $x>0$ とする。"))
}

fn x_over_cos_squared(p: &Params) -> Result<Built, String> {
    let c = p.i("c");
    let f = num(c) * x() / powi(cos(x()), 2);
    let raw = num(c) * add(vec![x() * tan(x()), ln_abs(cos(x()))]);
    let fin = num(c) * add(vec![x() * tan(x()), ln(cos(x()))]);
    let steps = vec![
        show("$\\frac{1}{\\cos^2 x}=(\\tan x)'$ を積分する側にして部分積分する", format!("{} = {} - {}\\int \\tan x\\,dx", indef_tex(&f, "x"), tex(&(num(c) * x() * tan(x()))), if c == 1 { String::new() } else { c.to_string() })),
        show("$\\int\\tan x\\,dx=-\\log|\\cos x|+C$ を使うと", format!("{} + C", tex(&raw))),
        say("$-\\frac{\\pi}{2}<x<\\frac{\\pi}{2}$ では $\\cos x>0$ なので絶対値を外せる。"),
    ];
    Ok(indefinite(f, steps, raw, fin, &points(|v| v.abs() < 1.4)).statement("次の不定積分を求めよ。ただし $-\\frac{\\pi}{2}<x<\\frac{\\pi}{2}$ とする。"))
}

fn parts_definite(p: &Params) -> Result<Built, String> {
    let (kind, c, hi) = match p.i("kind") {
        0 => (1, 1, pi()),
        1 => (1, 1, pik(6)),
        2 => (2, 1, pik(6)),
        3 => (2, 1, pi()),
        4 => (0, 1, one()),
        5 => (0, 1, num(2)),
        _ => (0, -1, one()),
    };
    let v = match kind {
        0 => exp(num(c) * x()),
        1 => sin(x()),
        _ => cos(x()),
    };
    let f = x() * v;
    let big = if kind == 0 { exp_form(&x(), c) } else { tabular(&x(), kind, c) };
    let mut steps = parts_steps(&x(), kind, c, &f, &big);
    steps.truncate(1);
    let (bs, value) = bracket_steps(&f, &big, &zero(), &hi);
    steps.extend(bs);
    Ok(definite(f, zero(), hi, value, steps))
}

fn quadratic_exp(p: &Params) -> Result<Built, String> {
    let (c, b, d) = (p.i("c"), p.i("b"), p.i("d"));
    let pol = poly(&[(qi(1), 2), (qi(b), 1), (qi(d), 0)]);
    let f = pol.clone() * exp(num(c) * x());
    let big = exp_form(&pol, c);
    let steps = parts_steps(&pol, 0, c, &f, &big);
    Ok(indefinite(f, steps, big.clone(), big, &points(ALL)))
}

fn quadratic_trig(p: &Params) -> Result<Built, String> {
    let (use_cos, c, b) = (p.i("cos") == 1, p.i("c"), p.i("b"));
    let kind = if use_cos { 2 } else { 1 };
    let pol = poly(&[(qi(1), 2), (qi(b), 1)]);
    let v = if use_cos { cos(num(c) * x()) } else { sin(num(c) * x()) };
    let f = pol.clone() * v;
    let big = tabular(&pol, kind, c);
    let steps = parts_steps(&pol, kind, c, &f, &big);
    Ok(indefinite(f, steps, big.clone(), big, &points(ALL)))
}

fn log_square(p: &Params) -> Result<Built, String> {
    let (n, c) = (p.i("n"), p.i("c"));
    let lg = ln(x());
    let f = num(c) * powi(lg.clone(), n);
    // ∫(log x)^n = x Σ_{k=0}^{n} (-1)^k n!/(n-k)! (log x)^{n-k}
    let mut terms = Vec::new();
    let mut fall = 1i128;
    for k in 0..=n {
        terms.push(num(if k % 2 == 0 { c * fall } else { -c * fall }) * x() * powi(lg.clone(), n - k));
        fall *= n - k;
    }
    let big = add(terms);
    let mut steps = vec![show("$1=(x)'$ とみて部分積分すると、$\\log x$ の次数が1つ下がる", format!("\\int (\\log x)^{{{n}}}\\,dx = x(\\log x)^{{{n}}} - {n}\\int {}\\,dx", if n == 2 { "\\log x" } else { "(\\log x)^2" }))];
    if n == 3 {
        steps.push(show("もう一度同じように部分積分する", "\\int (\\log x)^2\\,dx = x(\\log x)^2 - 2\\int \\log x\\,dx"));
    }
    steps.push(show("最後に残る積分は", "\\int \\log x\\,dx = x\\log x - x + C"));
    steps.push(show(if c == 1 { "順に代入して整理すると".to_string() } else { format!("順に代入し、全体を ${c}$ 倍して整理すると") }, format!("{} + C", tex(&big))));
    Ok(indefinite(f, steps, big.clone(), big, &points(POSITIVE)).statement("次の不定積分を求めよ。ただし $x>0$ とする。"))
}

fn cubic_exp(p: &Params) -> Result<Built, String> {
    let (c, b) = (p.i("c"), p.i("b"));
    let pol = poly(&[(qi(1), 3), (qi(b), 2)]);
    let f = pol.clone() * exp(num(c) * x());
    let big = exp_form(&pol, c);
    let steps = parts_steps(&pol, 0, c, &f, &big);
    Ok(indefinite(f, steps, big.clone(), big, &points(ALL)))
}

fn log_linear_definite(p: &Params) -> Result<Built, String> {
    let (k, u) = (p.i("k"), p.i("u"));
    let g = lin(1, k);
    let f = x() * ln(g.clone());
    let v = rat(1, 2) * add(vec![powi(x(), 2), num(-k * k)]);
    let big = add(vec![v.clone() * ln(g.clone()), rat(-1, 4) * powi(x(), 2), nq(q(k, 2)) * x()]);
    let mut steps = vec![show(
        format!("積分する側を $x$ の原始関数のうち ${}$ と選ぶと、$\\frac{{1}}{{{}}}$ と約分できる", tex(&v), tex(&g)),
        format!("{} = \\left[{}\\right]_0^{{{u}}} - \\int_0^{{{u}}} \\frac{{x-{k}}}{{2}}\\,dx", integral_tex(&f, &zero(), &num(u), "x"), tex(&(v * ln(g)))),
    )];
    let (bs, value) = bracket_steps(&f, &big, &zero(), &num(u));
    steps.extend(bs);
    Ok(definite(f, zero(), num(u), value, steps))
}

fn odd_power_exp(p: &Params) -> Result<Built, String> {
    let a = p.i("a");
    let f = powi(x(), 3) * exp(num(a) * powi(x(), 2));
    let big = add(vec![nq(q(1, 2 * a)) * powi(x(), 2), nq(q(-1, 2 * a * a))]) * exp(num(a) * powi(x(), 2));
    let steps = vec![
        show("$t=x^2$ とおくと $dt=2x\\,dx$", format!("{} = \\frac{{1}}{{2}}\\int t e^{{{}}}\\,dt", indef_tex(&f, "x"), tex(&(num(a) * t())))),
        show("$t$ を微分する側にして部分積分する", format!("\\int t e^{{{}}}\\,dt = {} + C", tex(&(num(a) * t())), tex(&add(vec![nq(q(1, a)) * t() * exp(num(a) * t()), nq(q(-1, a * a)) * exp(num(a) * t())])))),
        show("$\\frac{1}{2}$ を掛け、$t=x^2$ を戻して整理すると", format!("{} + C", tex(&big))),
    ];
    Ok(indefinite(f, steps, big.clone(), big, &points(ALL)))
}

fn exp_root(p: &Params) -> Result<Built, String> {
    let (g, a) = (p.i("g"), p.i("a"));
    let at = num(a) * t();
    let (f_t, big_t) = match g {
        0 => (exp(at.clone()), nq(q(2, a)) * add(vec![t(), nq(q(-1, a))]) * exp(at.clone())),
        1 => (sin(at.clone()), nq(q(2, a)) * add(vec![num(-1) * t() * cos(at.clone()), nq(q(1, a)) * sin(at.clone())])),
        _ => (cos(at.clone()), nq(q(2, a)) * add(vec![t() * sin(at.clone()), nq(q(1, a)) * cos(at.clone())])),
    };
    let f = f_t.subs('t', &sqrt(x()));
    let big = big_t.subs('t', &sqrt(x()));
    let steps = vec![
        show("$t=\\sqrt{x}$ とおくと $x=t^2$、$dx=2t\\,dt$", format!("{} = \\int 2t {}\\,dt", indef_tex(&f, "x"), tex(&f_t))),
        show("$t$ を微分する側にして部分積分する", format!("\\int 2t {}\\,dt = {} + C", tex(&f_t), tex(&expand(&big_t)))),
        show("$t=\\sqrt{x}$ を戻すと", format!("{} + C", tex(&big))),
    ];
    Ok(indefinite(f, steps, big.clone(), big, &points(POSITIVE)).statement("次の不定積分を求めよ。ただし $x>0$ とする。"))
}

fn log_quadratic_definite(p: &Params) -> Result<Built, String> {
    let (a, k) = (p.i("a"), p.i("k"));
    let (hi, phi) = if k == 1 { (num(a), 3) } else { (num(a) * sqrt(num(3)), 4) };
    let g = add(vec![powi(x(), 2), num(a * a)]);
    let f = ln(g.clone());
    let log = tidy(&ln(expand(&(powi(hi.clone(), 2) + num(a * a))))); // one log
    let first = hi.clone() * log;
    let value = tidy(&add(vec![first.clone(), expand(&add(vec![num(-2) * hi.clone(), num(2 * a) * pik(phi)]))]));
    let (h, gt, a2) = (tex(&hi), tex(&g), a * a);
    let tan_int = tidy(&expand(&(nq(q(1, a)) * pik(phi))));
    let rest = tidy(&expand(&add(vec![num(2) * hi.clone(), num(-2 * a) * pik(phi)])));
    let steps = vec![
        show(
            "$1=(x)'$ とみて部分積分する",
            format!("{} = \\left[x{}\\right]_0^{{{h}}} - \\int_0^{{{h}}} \\frac{{2x^2}}{{{gt}}}\\,dx = {} - \\int_0^{{{h}}} \\frac{{2x^2}}{{{gt}}}\\,dx", integral_tex(&f, &zero(), &hi, "x"), tex(&f), tex(&first)),
        ),
        show(
            format!("$\\frac{{2x^2}}{{{gt}}}=2-\\frac{{{}}}{{{gt}}}$ と分ける", 2 * a2),
            format!("\\int_0^{{{h}}} \\frac{{2x^2}}{{{gt}}}\\,dx = {} - {}\\int_0^{{{h}}} \\frac{{dx}}{{{gt}}}", tex(&expand(&(num(2) * hi.clone()))), 2 * a2),
        ),
        show(
            format!("$x={}\\tan\\theta$ とおくと $dx=\\frac{{{}}}{{\\cos^2\\theta}}d\\theta$、${gt}=\\frac{{{}}}{{\\cos^2\\theta}}$、$\\theta$ は $0$ から ${}$ まで", coef(&num(a)), a, a2, tex(&pik(phi))),
            format!("\\int_0^{{{h}}} \\frac{{dx}}{{{gt}}} = {}\\int_0^{{{}}} d\\theta = {}", tex(&nq(q(1, a))), tex(&pik(phi)), tex(&tan_int)).replace("= 1\\int", "= \\int"),
        ),
        show(
            "まとめると",
            format!("{} = {} - \\left({}\\right) = {}", integral_tex(&f, &zero(), &hi, "x"), tex(&first), tex(&rest), tex(&value)),
        ),
    ];
    Ok(definite(f, zero(), hi.clone(), value, steps).claim(Claim::Def { f: one() / g, v: 'x', a: zero(), b: hi, value: tan_int }))
}

fn log_over_linear_square(p: &Params) -> Result<Built, String> {
    // ∫_1^{e^k} log x/(x+a)² dx: (-1/(x+a))' = 1/(x+a)², then 1/(x(x+a)) by partial fractions
    let (a, k) = (p.i("a"), p.i("k"));
    let big_e = exp(num(k));
    let g = add(vec![x(), num(a)]);
    let f = ln(x()) / powi(g.clone(), 2);
    let ea = add(vec![big_e.clone(), num(a)]);
    let first = num(-k) / ea.clone();
    let second = nq(q(1, a)) * add(vec![num(k), -ln(ea.clone()), ln(num(1 + a))]);
    let value = add(vec![
        nq(q(k, a)) * big_e.clone() / ea.clone(),
        nq(q(1, a)) * ln(num(1 + a) / ea.clone()),
    ]);
    let hi = big_e.clone();
    let ca = if a == 1 {
        String::new()
    } else {
        tex(&rat(1, a))
    };
    let steps = vec![
        show(
            format!("$\\left(-\\frac{{1}}{{{}}}\\right)'=\\frac{{1}}{{({})^2}}$ を積分する側、$\\log x$ を微分する側にして部分積分する", tex(&g), tex(&g)),
            format!("{} = \\left[-\\frac{{\\log x}}{{{}}}\\right]_1^{{{}}} + \\int_1^{{{}}} \\frac{{1}}{{x({})}}\\,dx", integral_tex(&f, &one(), &hi, "x"), tex(&g), tex(&hi), tex(&hi), tex(&g)),
        ),
        show("第1項は $\\log 1=0$ に注意して", tex(&first)),
        show(
            "第2項は部分分数に分ける",
            format!("\\frac{{1}}{{x({})}} = {}", tex(&g), {
                let body = format!("\\frac{{1}}{{x}}-\\frac{{1}}{{{}}}", tex(&g));
                if a == 1 { body } else { format!("{ca}\\left({body}\\right)") }
            }),
        ),
        show(
            "積分して端点を代入する",
            format!("{ca}\\left[\\log x-\\log({})\\right]_1^{{{}}} = {}", tex(&g), tex(&hi), tex(&second)),
        ),
        show("2つを合わせて整理すると", tex(&value)),
    ];
    Ok(definite(f, one(), hi, value, steps))
}
