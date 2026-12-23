//! 積分で定義された関数：integral_function, differential_equation, parameter_integral.
use super::{def, Def};
use crate::expr::*;
use crate::model::*;

pub fn defs() -> Vec<Def> {
    vec![
        def("integral_function", "derivative_bound", || grid(&[("h", vec![0, 1, 2]), ("up", vec![0, 1, 2]), ("low", vec![0, 1])]), || params(&[("h", 0), ("up", 0), ("low", 0)]), derivative_bound),
        def("integral_function", "constant_unknown", || grid(&[("g", vec![0, 1, 2]), ("c", vec![2, 3, -1])]), || params(&[("g", 0), ("c", 2)]), constant_unknown),
        def("integral_function", "extremum", || grid(&[("al", vec![-1, 1, 2]), ("d", vec![2, 3]), ("max", vec![1, 0])]), || params(&[("al", 1), ("d", 2), ("max", 1)]), extremum),
        def("integral_function", "two_constants", || grid(&[("g", vec![0, 1, 2]), ("lam", vec![1, -1])]), || params(&[("g", 1), ("lam", 1)]), two_constants),
        def("integral_function", "limit_of_integral", || grid(&[("h", vec![0, 1]), ("a", vec![0, 1]), ("c", vec![1, 2])]), || params(&[("h", 0), ("a", 0), ("c", 1)]), limit_of_integral),
        def("differential_equation", "exponential", || grid(&[("k", vec![2, -1, 3, -2]), ("c", vec![1, 3, -2])]), || params(&[("k", 2), ("c", 3)]), de_exponential),
        def("differential_equation", "separable", || grid(&[("g", vec![0, 1, 2, 3]), ("c", vec![1, 2])]), || params(&[("g", 0), ("c", 1)]), de_separable),
        def("differential_equation", "integral_to_de", || grid(&[("c", vec![1, 2, 3]), ("k", vec![2, -1, 3])]), || params(&[("c", 1), ("k", 2)]), integral_to_de),
        def("differential_equation", "linear_first_order", || grid(&[("a", vec![1, 2]), ("rhs", vec![0, 1]), ("y0", vec![0, 1])]), || params(&[("a", 1), ("rhs", 0), ("y0", 0)]), linear_first_order),
        def("differential_equation", "convolution", || grid(&[("g", vec![1, 0]), ("lam", vec![1, 4])]), || params(&[("g", 1), ("lam", 1)]), convolution),
        def("parameter_integral", "abs_parameter", || grid(&[("kind", vec![0, 1]), ("b", vec![1, 2, 3, 4])]), || params(&[("kind", 0), ("b", 2)]), abs_parameter),
        def("parameter_integral", "abs_minimum", || grid(&[("kind", vec![0, 1]), ("b", vec![1, 2, 3, 4])]), || params(&[("kind", 0), ("b", 2)]), abs_minimum),
        def("parameter_integral", "least_squares", || grid(&[("g", vec![0, 1, 2])]), || params(&[("g", 0)]), least_squares),
    ]
}

fn simp(e: Expr) -> Expr {
    tidy(&expand(&e))
}
fn sample(lo: f64, hi: f64) -> Vec<f64> {
    (1..=5).map(|i| lo + (hi - lo) * (i as f64) / 6.0).collect()
}

fn identity(statement: String, display: Option<String>, answer: String, numbers: &[&Expr], claims: Vec<Claim>, steps: Vec<Step>) -> Built {
    let mut out = Built { kind: Some(Kind::Identity), statement, display, answer, steps, claims, ..Default::default() };
    for e in numbers {
        out = out.count(e);
    }
    out
}

// ---------- integral functions ----------

fn derivative_bound(p: &Params) -> Result<Built, String> {
    let (h, up, low) = (p.i("h"), p.i("up"), p.i("low"));
    let (hf, big_h) = match h {
        0 => (cos(t()), sin(t())),
        1 => (sin(t()), -cos(t())),
        _ => (exp(t()), exp(t())),
    };
    let upper = match up {
        0 => powi(x(), 2),
        1 => powi(x(), 3),
        _ => num(2) * x(),
    };
    let lower = if low == 0 { zero() } else { x() };
    let answer = simp(add(vec![hf.subs('t', &upper) * upper.deriv('x'), -(hf.subs('t', &lower) * lower.deriv('x'))]));
    let statement = format!("$\\frac{{d}}{{dx}}\\int_{{{}}}^{{{}}} {}\\,dt$ を求めよ。", tex(&lower), tex(&upper), tex(&hf));
    let primitive = add(vec![big_h.subs('t', &upper), -big_h.subs('t', &lower)]);
    let steps = vec![
        show(format!("${}$ の原始関数を $H(t)$ とすると", tex(&hf)), format!("\\int_{{{}}}^{{{}}} {}\\,dt = H({}) - H({})", tex(&lower), tex(&upper), tex(&hf), tex(&upper), tex(&lower))),
        show("合成関数の微分で、$H'(t)$ が被積分関数になることを使う", tex(&answer)),
    ];
    let pts = sample(0.2, 1.4);
    let claims = vec![
        Claim::Same { lhs: integral(hf.clone(), 't', lower.clone(), upper.clone()), rhs: primitive.clone(), v: 'x', points: pts.clone() },
        Claim::Anti { f: answer.clone(), big_f: primitive, v: 'x', points: pts },
    ];
    Ok(identity(statement, None, tex(&answer), &[&answer], claims, steps))
}

fn g_choice(g: i128) -> (Expr, Expr, &'static str) {
    // (g(x), ∫_0^1 g, tex)
    match g {
        0 => (x(), rat(1, 2), "x"),
        1 => (powi(x(), 2), rat(1, 3), "x^2"),
        _ => (exp(x()), add(vec![e(), num(-1)]), "e^x"),
    }
}

fn constant_unknown(p: &Params) -> Result<Built, String> {
    let (g, c) = (p.i("g"), p.i("c"));
    let (gx, gint, gtex) = g_choice(g);
    let k = simp(num(c) * gint.clone() / num(1 - c));
    let f = simp(add(vec![gx.clone(), k.clone()]));
    let ctex = if c == -1 { "-".to_string() } else { c.to_string() };
    let statement = format!("$f(x)={gtex}{}{ctex}\\int_0^1 f(t)\\,dt$ を満たす関数 $f(x)$ を求めよ。", if c > 0 { "+" } else { "" });
    let steps = vec![
        show("$\\int_0^1 f(t)\\,dt$ は定数なので $K$ とおくと", format!("f(x) = {gtex} + {}K", if c == -1 { "-".into() } else { c.to_string() }).replace("+ -", "- ")),
        show("両辺を 0 から 1 まで積分すると", format!("K = {} + {}K", tex(&gint), c).replace("+ -1K", "- K")),
        show("これを解くと", format!("K = {}", tex(&k))),
    ];
    let claims = vec![Claim::Same { lhs: f.clone(), rhs: add(vec![gx, num(c) * integral(f.subs('x', &t()), 't', zero(), one())]), v: 'x', points: sample(-1.0, 2.0) }];
    Ok(identity(statement, None, format!("f(x) = {}", tex(&f)), &[&f], claims, steps))
}

fn extremum(p: &Params) -> Result<Built, String> {
    let (al, d, max) = (p.i("al"), p.i("d"), p.i("max") == 1);
    let be = al + d;
    let integrand = poly_in(t(), &[(qi(1), 2), (qi(-(al + be)), 1), (qi(al * be), 0)]);
    let at = if max { al } else { be };
    let big = integrate_poly(&integrand, 't');
    let value = simp(big.subs('t', &num(at)));
    let word = if max { "極大値" } else { "極小値" };
    let statement = format!("$f(x)=\\int_0^x \\left({}\\right)dt$ の{word}を求めよ。", tex(&integrand));
    let steps = vec![
        show("微分すると", format!("f'(x) = {} = (x{})(x{})", tex(&integrand.subs('t', &x())), sgn(-al), sgn(-be))),
        say(format!("$f'(x)$ の符号は $x={al}$ の前後で正から負、$x={be}$ の前後で負から正に変わる。よって $x={at}$ で{word}をとる。")),
        show(format!("{word}は"), format!("f({at}) = \\left[{}\\right]_0^{{{at}}} = {}", tex(&big), tex(&value))),
    ];
    Ok(valued(statement, value.clone(), steps).claim(Claim::Val { expr: integral(integrand, 't', zero(), num(at)), value }))
}
fn sgn(v: i128) -> String {
    if v < 0 {
        format!("-{}", -v)
    } else {
        format!("+{v}")
    }
}

fn two_constants(p: &Params) -> Result<Built, String> {
    let (g, lam) = (p.i("g"), p.i("lam"));
    // g(x) and its moments ∫g, ∫t g on [0,1]
    let (gx, g0, g1, gtex) = match g {
        0 => (one(), qi(1), q(1, 2), "1"),
        1 => (x(), q(1, 2), q(1, 3), "x"),
        _ => (powi(x(), 2), q(1, 3), q(1, 4), "x^2"),
    };
    let l = qi(lam);
    // A(1 - λ/2) - λB = λG0 ; λA/3 + B(1 + λ/2) = -λG1
    let (a11, a12, b1) = (qi(1) - l / qi(2), -l, l * g0);
    let (a21, a22, b2) = (l / qi(3), qi(1) + l / qi(2), -l * g1);
    let det = a11 * a22 - a12 * a21;
    let a = (b1 * a22 - a12 * b2) / det;
    let b = (a11 * b2 - a21 * b1) / det;
    let f = simp(add(vec![gx.clone(), nq(a) * x(), nq(b)]));
    let lt = if lam == 1 { "+".to_string() } else { "-".to_string() };
    let statement = format!("$f(x)={gtex}{lt}\\int_0^1 (x-t)f(t)\\,dt$ を満たす関数 $f(x)$ を求めよ。");
    let steps = vec![
        show("$x$ を積分の外に出し、$A=\\int_0^1 f(t)\\,dt$、$B=\\int_0^1 tf(t)\\,dt$ とおくと", format!("f(x) = {gtex} {lt} (Ax - B)")),
        show("$f(x)$ を $A,B$ の定義式に代入すると連立方程式が得られる", format!("\\left\\{{\\begin{{aligned}} A &= {} \\\\ B &= {} \\end{{aligned}}\\right.", tex(&simp(nq(g0) + nq(l) * (rat(1, 2) * var('A') - var('B')))), tex(&simp(nq(g1) + nq(l) * (rat(1, 3) * var('A') - rat(1, 2) * var('B')))))),
        show("これを解くと", format!("A = {},\\ B = {}", tex(&nq(a * l.recip() * l)), tex(&nq(-b * l.recip())))),
    ];
    let mut steps = steps;
    steps[2].math = Some(format!("A = {},\\quad B = {}", tex(&nq(if lam == 1 { a } else { -a })), tex(&nq(if lam == 1 { -b } else { b }))));
    let claims = vec![Claim::Same { lhs: f.clone(), rhs: add(vec![gx, nq(l) * integral((x() - t()) * f.subs('x', &t()), 't', zero(), one())]), v: 'x', points: sample(-1.0, 2.0) }];
    Ok(identity(statement, None, format!("f(x) = {}", tex(&f)), &[&f], claims, steps))
}

fn limit_of_integral(p: &Params) -> Result<Built, String> {
    let (h, a, c) = (p.i("h"), p.i("a"), p.i("c"));
    let hf = if h == 0 { exp(powi(t(), 2)) } else { sqrt(add(vec![powi(t(), 3), one()])) };
    let upper = add(vec![num(a), num(c) * x()]);
    let expr = integral(hf.clone(), 't', num(a), upper.clone()) / x();
    let value = simp(num(c) * hf.subs('t', &num(a)));
    let display = format!("\\lim_{{x\\to 0}}\\frac{{1}}{{x}}\\int_{{{a}}}^{{{}}} {}\\,dt", tex(&upper), tex(&hf));
    let steps = vec![
        show(format!("${}$ の原始関数を $H(t)$ とすると、極限は微分係数の定義の形", tex(&hf)), format!("\\lim_{{x\\to 0}}\\frac{{H({}) - H({a})}}{{x}} = {}H'({a})", tex(&upper), if c == 1 { String::new() } else { c.to_string() })),
        show("$H'(t)$ は被積分関数なので", tex(&value)),
    ];
    let mut out = Built { kind: Some(Kind::PointLimit), statement: "次の極限値を求めよ。".into(), display: Some(display), answer: tex(&value), steps, ..Default::default() };
    out.claims.push(Claim::PointLimit { expr, v: 'x', at: 0.0, value: value.clone() });
    Ok(out.count(&value))
}

// ---------- differential equations ----------

fn ode(statement: String, solution: Expr, equation: Expr, x0: Expr, y0: Expr, steps: Vec<Step>) -> Built {
    let mut out = Built { kind: Some(Kind::DifferentialEquation), statement, answer: format!("f(x) = {}", tex(&solution)), steps, ..Default::default() };
    out.claims.push(Claim::Ode { solution: solution.clone(), equation, points: sample(-1.0, 1.5), x0, y0 });
    out.count(&solution)
}
fn fvar() -> Expr {
    var('f')
}
fn pvar() -> Expr {
    var('p')
}
fn kx(k: i128) -> String {
    match k {
        1 => "x".into(),
        -1 => "-x".into(),
        _ => format!("{k}x"),
    }
}

fn de_exponential(p: &Params) -> Result<Built, String> {
    let (k, c) = (p.i("k"), p.i("c"));
    let sol = num(c) * exp(num(k) * x());
    let statement = format!("$f'(x)={}f(x)$、$f(0)={c}$ を満たす関数 $f(x)$ を求めよ。", if k == -1 { "-".to_string() } else { k.to_string() });
    let steps = vec![
        show(format!("$g(x)=e^{{{}}}f(x)$ とおいて微分すると", kx(-k)), format!("g'(x) = e^{{{}}}\\left(f'(x) {} f(x)\\right) = 0", kx(-k), if k > 0 { format!("- {k}") } else { format!("+ {}", -k) }).replace("+ 1 f", "+ f").replace("- 1 f", "- f")),
        show("$g(x)$ は定数で、$g(0)=f(0)$ から", format!("e^{{{}}}f(x) = {c}", kx(-k))),
        show("よって", format!("f(x) = {}", tex(&sol))),
    ];
    let eq = add(vec![pvar(), num(-k) * fvar()]);
    Ok(ode(statement, sol, eq, zero(), num(c), steps))
}

fn de_separable(p: &Params) -> Result<Built, String> {
    let (g, c) = (p.i("g"), p.i("c"));
    let (gx, big_g) = match g {
        0 => (x(), rat(1, 2) * powi(x(), 2)),
        1 => (num(2) * x(), powi(x(), 2)),
        2 => (powi(x(), 2), rat(1, 3) * powi(x(), 3)),
        _ => (cos(x()), sin(x())),
    };
    let sol = num(c) * exp(big_g.clone());
    let statement = format!("$f'(x)={}f(x)$、$f(0)={c}$、$f(x)>0$ を満たす関数 $f(x)$ を求めよ。", tex(&gx).replace("\\cos x", "f(x)\\cos x").replace("f(x)\\cos xf(x)", "\\cos x\\cdot f(x)"));
    let statement = statement.replace("$f'(x)=f(x)\\cos xf(x)$", "$f'(x)=f(x)\\cos x$");
    let steps = vec![
        show("$f(x)>0$ なので両辺を $f(x)$ で割ると", format!("\\frac{{f'(x)}}{{f(x)}} = {}", tex(&gx))),
        show("両辺を積分すると", format!("\\log f(x) = {} + C", tex(&big_g))),
        show(format!("$f(0)={c}$ から $C=\\log {c}$。よって"), format!("f(x) = {}", tex(&sol))),
    ];
    let mut steps = steps;
    if c == 1 {
        steps[2].text = "$f(0)=1$ から $C=0$。よって".into();
    }
    let eq = add(vec![pvar(), -(gx * fvar())]);
    Ok(ode(statement, sol, eq, zero(), num(c), steps))
}

fn integral_to_de(p: &Params) -> Result<Built, String> {
    let (c, k) = (p.i("c"), p.i("k"));
    let sol = num(c) * exp(num(k) * x());
    let kt = if k == -1 { "-".to_string() } else { format!("+{k}") };
    let statement = format!("$f(x)={c}{kt}\\int_0^x f(t)\\,dt$ を満たす関数 $f(x)$ を求めよ。");
    let steps = vec![
        show("両辺を $x$ で微分すると", format!("f'(x) = {}f(x)", if k == -1 { "-".to_string() } else { k.to_string() })),
        show("$x=0$ を代入すると", format!("f(0) = {c}")),
        show(format!("$e^{{{}}}f(x)$ の導関数が 0 になることから", kx(-k)), format!("f(x) = {}", tex(&sol))),
    ];
    let claims = vec![Claim::Same { lhs: sol.clone(), rhs: add(vec![num(c), num(k) * integral(sol.subs('x', &t()), 't', zero(), x())]), v: 'x', points: sample(-1.0, 1.5) }];
    Ok(identity(statement, None, format!("f(x) = {}", tex(&sol)), &[&sol], claims, steps))
}

fn linear_first_order(p: &Params) -> Result<Built, String> {
    let (a, rhs, y0) = (p.i("a"), p.i("rhs"), p.i("y0"));
    let (b, d) = if rhs == 0 { (1, 0) } else { (2, 1) };
    let r = poly(&[(qi(b), 1), (qi(d), 0)]);
    // particular: (b/a) x + (d/a - b/a²)
    let (m, n) = (q(b, a), q(d, a) - q(b, a * a));
    let cc = qi(y0) - n;
    let sol = simp(add(vec![nq(m) * x(), nq(n), nq(cc) * exp(num(-a) * x())]));
    let at = if a == 1 { "f(x)".to_string() } else { format!("{a}f(x)") };
    let statement = format!("$f'(x)+{at}={}$、$f(0)={y0}$ を満たす関数 $f(x)$ を求めよ。", tex(&r));
    let steps = vec![
        show(format!("両辺に $e^{{{}}}$ を掛けると、左辺は積の微分になる", kx(a)), format!("\\left(e^{{{}}}f(x)\\right)' = \\left({}\\right)e^{{{}}}", kx(a), tex(&r), kx(a))),
        show("右辺を部分積分で積分すると", format!("e^{{{}}}f(x) = {} + C", kx(a), tex(&simp((nq(m) * x() + nq(n)) * exp(num(a) * x()))))),
        show(format!("$f(0)={y0}$ から $C={}$。よって", tex(&nq(cc))), format!("f(x) = {}", tex(&sol))),
    ];
    let eq = add(vec![pvar(), num(a) * fvar(), -r.clone()]);
    Ok(ode(statement, sol, eq, zero(), num(y0), steps))
}

fn convolution(p: &Params) -> Result<Built, String> {
    let (g, lam) = (p.i("g"), p.i("lam"));
    let s = if lam == 1 { 1 } else { 2 };
    let (gx, gtex) = if g == 1 { (x(), "x") } else { (one(), "1") };
    let ep = exp(num(s) * x());
    let em = exp(num(-s) * x());
    let sol = if g == 1 { simp(nq(q(1, 2 * s)) * (ep.clone() - em.clone())) } else { simp(rat(1, 2) * (ep.clone() + em.clone())) };
    let lt = if lam == 1 { "+".to_string() } else { format!("+{lam}") };
    let statement = format!("$f(x)={gtex}{lt}\\int_0^x (x-t)f(t)\\,dt$ を満たす関数 $f(x)$ を求めよ。");
    let (f0, f1) = if g == 1 { (0, 1) } else { (1, 0) };
    let steps = vec![
        show("$x$ を積分の外に出してから 2 回微分すると", format!("f'(x) = {} + {}\\int_0^x f(t)\\,dt,\\quad f''(x) = {}f(x)", if g == 1 { "1" } else { "0" }, if lam == 1 { String::new() } else { lam.to_string() }, if lam == 1 { String::new() } else { lam.to_string() }).replace("0 + ", "")),
        show("$x=0$ を代入すると", format!("f(0) = {f0},\\quad f'(0) = {f1}")),
        show(format!("$u=f'+{s}f$、$v=f'-{s}f$ とおくと $u'={s}u$、$v'=-{s}v$ なので").replace("+1f", "+f").replace("-1f", "-f").replace("={1}u", "=u"), format!("f'(x)+{s}f(x) = {}e^{{{}}},\\quad f'(x)-{s}f(x) = {}e^{{{}}}", f1 + s * f0, kx(s), f1 - s * f0, kx(-s)).replace("+1f", "+f").replace("-1f", "-f")),
        show("2 式の差をとると", format!("f(x) = {}", tex(&sol))),
    ];
    let claims = vec![Claim::Same { lhs: sol.clone(), rhs: add(vec![gx, num(lam) * integral((x() - t()) * sol.subs('x', &t()), 't', zero(), x())]), v: 'x', points: sample(-1.0, 1.5) }];
    Ok(identity(statement, None, format!("f(x) = {}", tex(&sol)), &[&sol], claims, steps))
}

// ---------- parameters ----------

/// The two integrals on either side of x = a.
fn abs_parts(kind: i128, b: i128) -> Step {
    let a = var('a');
    let (l, r, lv, rv) = if kind == 0 {
        ("(a-x)", "(x-a)", nq(q(1, 2)) * powi(a.clone(), 2), poly_in(a, &[(q(1, 2), 2), (qi(-b), 1), (q(b * b, 2), 0)]))
    } else {
        ("(a^2-x^2)", "(x^2-a^2)", nq(q(2, 3)) * powi(a.clone(), 3), poly_in(a, &[(q(2, 3), 3), (qi(-b), 2), (q(b * b * b, 3), 0)]))
    };
    show("それぞれの区間で積分する", format!("\\int_0^{{a}} {l}\\,dx = {},\\quad \\int_{{a}}^{{{b}}} {r}\\,dx = {}", tex(&lv), tex(&rv)))
}

fn abs_formula(kind: i128, b: i128) -> (Expr, Expr, String) {
    let a = var('a');
    if kind == 0 {
        (abs(t() - a.clone()), poly_in(a, &[(qi(1), 2), (qi(-b), 1), (q(b * b, 2), 0)]), "|x-a|".into())
    } else {
        (abs(powi(t(), 2) - powi(a.clone(), 2)), poly_in(a, &[(q(4, 3), 3), (qi(-b), 2), (q(b * b * b, 3), 0)]), "|x^2-a^2|".into())
    }
}

fn abs_parameter(p: &Params) -> Result<Built, String> {
    let (kind, b) = (p.i("kind"), p.i("b"));
    let (integrand, formula, ftex) = abs_formula(kind, b);
    let statement = format!("$0\\le a\\le {b}$ のとき、$\\int_0^{{{b}}} {ftex}\\,dx$ を $a$ の式で表せ。");
    let steps = vec![
        say(format!("$x=a$ を境に絶対値の中の符号が変わるので、区間 $[0,a]$ と $[a,{b}]$ に分ける。")),
        abs_parts(kind, b),
        show("2 つを足すと", tex(&formula)),
    ];
    let claims = vec![Claim::Same { lhs: integral(integrand, 't', zero(), num(b)), rhs: formula.clone(), v: 'a', points: sample(0.0, b as f64) }];
    Ok(identity(statement, None, tex(&formula), &[&formula], claims, steps))
}

fn abs_minimum(p: &Params) -> Result<Built, String> {
    let (kind, b) = (p.i("kind"), p.i("b"));
    let (integrand, formula, ftex) = abs_formula(kind, b);
    let value = if kind == 0 { nq(q(b * b, 4)) } else { nq(q(b * b * b, 4)) };
    let statement = format!("$0\\le a\\le {b}$ のとき、$\\int_0^{{{b}}} {ftex}\\,dx$ の最小値を求めよ。");
    let steps = vec![
        say(format!("$x=a$ を境に区間 $[0,a]$ と $[a,{b}]$ に分けて積分する。")),
        abs_parts(kind, b),
        show("2 つの和を $F(a)$ とおくと", format!("F(a) = {}", tex(&formula))),
        if kind == 0 {
            show(
                format!("$F(a)=\\left(a-{}\\right)^2+{}$ は下に凸の 2 次関数で、軸 $a={}$ は $0\\le a\\le {b}$ の中にあるので、軸で最小", tex(&nq(q(b, 2))), tex(&value), tex(&nq(q(b, 2)))),
                format!("F\\left({}\\right) = {}", tex(&nq(q(b, 2))), tex(&value)),
            )
        } else {
            show(
                format!("$F'(a)=4a^2-{}a=2a(2a-{b})$ より、$0<a<{}$ で $F'(a)<0$、${}<a<{b}$ で $F'(a)>0$。$F(a)$ は $a={}$ で減少から増加に変わるので、そこで最小", 2 * b, tex(&nq(q(b, 2))), tex(&nq(q(b, 2))), tex(&nq(q(b, 2)))).replace("-2a", "-2a").replace("4a^2-2a", "4a^2-2a"),
                format!("F\\left({}\\right) = {}", tex(&nq(q(b, 2))), tex(&value)),
            )
        },
    ];
    let expr = integral(integrand.subs('a', &nq(q(b, 2))), 't', zero(), num(b));
    Ok(valued(statement, value.clone(), steps).claim(Claim::Val { expr, value }))
}

fn least_squares(p: &Params) -> Result<Built, String> {
    let g = p.i("g");
    let (gt, m1, m2, gtex) = match g {
        0 => (exp(t()), add(vec![e(), num(-1)]), rat(1, 2) * add(vec![powi(e(), 2), num(-1)]), "e^x"),
        1 => (powi(t(), 2), rat(1, 3), rat(1, 5), "x^2"),
        _ => (sqrt(t()), rat(2, 3), rat(1, 2), "\\sqrt{x}"),
    };
    let value = simp(m2.clone() - powi(m1.clone(), 2));
    let statement = format!("実数 $a$ を動かすとき、$\\int_0^1 \\left({gtex}-a\\right)^2 dx$ の最小値を求めよ。");
    let steps = vec![
        show("必要な積分を先に求める", format!("\\int_0^1 {gtex}\\,dx = {},\\quad \\int_0^1 \\left({gtex}\\right)^2 dx = {}", tex(&m1), tex(&m2))),
        show("展開して $a$ の 2 次式にする", format!("\\int_0^1 \\left({gtex}-a\\right)^2 dx = a^2 - {}a + {}", if g == 0 { "2(e-1)".to_string() } else { tex(&simp(num(2) * m1.clone())) }, tex(&m2))),
        show(format!("平方完成すると $a={}$ で最小", tex(&m1)), format!("{} - \\left({}\\right)^2 = {}", tex(&m2), tex(&m1), tex(&value))),
    ];
    let expr = integral(powi(gt - m1, 2), 't', zero(), one());
    Ok(valued(statement, value.clone(), steps).claim(Claim::Val { expr, value }))
}
