//! 数列・極限：integral_reduction, riemann_sum, numerical_integration.
use super::{def, Def};
use crate::expr::*;
use crate::model::*;

pub fn defs() -> Vec<Def> {
    vec![
        def("integral_reduction", "tan_power", || grid(&[("n", vec![3, 4, 5, 6])]), || params(&[("n", 6)]), tan_power),
        def("integral_reduction", "wallis_even", || grid(&[("cos", vec![0, 1]), ("n", vec![4, 6, 8])]), || params(&[("cos", 0), ("n", 6)]), wallis_even),
        def("integral_reduction", "wallis_odd", || grid(&[("cos", vec![0, 1]), ("n", vec![5, 7, 9])]), || params(&[("cos", 1), ("n", 7)]), wallis_odd),
        def("integral_reduction", "poly_exp_n", || grid(&[("n", vec![3, 4, 5])]), || params(&[("n", 4)]), poly_exp_n),
        def("integral_reduction", "beta_integer", || grid(&[("m", vec![1, 2, 3]), ("n", vec![2, 3]), ("p", vec![0, 1]), ("w", vec![1, 2])]).into_iter().filter(|p| p.i("m") + p.i("n") >= 4).collect(), || params(&[("m", 2), ("n", 3), ("p", 1), ("w", 2)]), beta_integer),
        def("integral_reduction", "wallis_general", || grid(&[("cos", vec![0, 1]), ("n", vec![8, 10, 11])]), || params(&[("cos", 0), ("n", 10)]), wallis_general),
        def("riemann_sum", "power", || grid(&[("m", vec![1, 2, 3, 4]), ("form", vec![0, 1])]), || params(&[("m", 2), ("form", 0)]), riemann_power),
        def("riemann_sum", "log_two", || grid(&[("a", vec![1, 2, 3])]), || params(&[("a", 1)]), riemann_log),
        def("riemann_sum", "quarter_pi", || grid(&[("kind", vec![0, 1, 2])]), || params(&[("kind", 0)]), riemann_quarter_pi),
        def("riemann_sum", "product", || grid(&[("b", vec![1, 2])]), || params(&[("b", 1)]), riemann_product),
        def("numerical_integration", "trapezoid", || grid(&[("f", vec![0, 1, 2]), ("n", vec![2, 4])]), || params(&[("f", 0), ("n", 2)]), trapezoid),
        def("numerical_integration", "simpson", || grid(&[("f", vec![0, 1, 2]), ("n", vec![2, 4])]), || params(&[("f", 0), ("n", 2)]), simpson),
        def("numerical_integration", "simpson_exact_cubic", || grid(&[("c2", vec![0, 1, -3]), ("lo", vec![0, 1]), ("w", vec![2, 4])]), || params(&[("c2", 0), ("lo", 0), ("w", 2)]), simpson_cubic),
        def("numerical_integration", "error_value", || grid(&[("f", vec![0, 3, 4])]), || params(&[("f", 0)]), error_value),
    ]
}

fn simp(e: Expr) -> Expr {
    tidy(&expand(&e))
}

// ---------- reduction formulas ----------

fn tan_power(p: &Params) -> Result<Built, String> {
    let n = p.i("n");
    let mut i = if n % 2 == 0 { pik(3) } else { rat(1, 2) * ln(num(2)) };
    let mut chain = vec![format!("I_{} = {}", n % 2, tex(&i))];
    let mut k = n % 2 + 2;
    while k <= n {
        i = simp(nq(q(1, k - 1)) - i);
        chain.push(format!("I_{k} = {} - I_{{{}}} = {}", tex(&nq(q(1, k - 1))), k - 2, tex(&i)));
        k += 2;
    }
    let f = powi(tan(x()), n);
    let steps = vec![
        show("$I_n=\\int_0^{\\frac{\\pi}{4}}\\tan^n x\\,dx$ とおく。$\\tan^2 x+1=\\frac{1}{\\cos^2 x}$ と $(\\tan x)'=\\frac{1}{\\cos^2 x}$ を使うと", "I_n + I_{n-2} = \\int_0^{\\frac{\\pi}{4}} \\tan^{n-2}x\\cdot\\frac{1}{\\cos^2 x}\\,dx = \\left[\\frac{\\tan^{n-1}x}{n-1}\\right]_0^{\\frac{\\pi}{4}} = \\frac{1}{n-1}".to_string()),
        show("漸化式を順に使う", chain.join(",\\quad ")),
    ];
    Ok(definite(f, zero(), pik(3), i, steps))
}

fn double_factorial_ratio(n: i128) -> Q {
    let mut r = qi(1);
    let mut k = n;
    while k >= 2 {
        r *= q(k - 1, k);
        k -= 2;
    }
    r
}
fn wallis_value(n: i128) -> Expr {
    let r = double_factorial_ratio(n);
    if n % 2 == 0 {
        simp(nq(r / qi(2)) * pi())
    } else {
        nq(r)
    }
}
fn wallis_chain(n: i128) -> String {
    let mut parts = Vec::new();
    let mut k = n;
    while k >= 2 {
        parts.push(format!("\\frac{{{}}}{{{}}}", k - 1, k));
        k -= 2;
    }
    if n % 2 == 0 {
        parts.push("\\frac{\\pi}{2}".into());
    }
    parts.join("\\cdot")
}
/// I_n = (n-1)(I_{n-2} - I_n), by parts.
fn wallis_parts(name: &str, define: bool) -> Step {
    let (other, first) = if name == "sin" { ("cos", "-\\sin^{n-1}x\\cos x") } else { ("sin", "\\cos^{n-1}x\\sin x") };
    show(
        format!("{}$\\{name}^n x=\\{name}^{{n-1}}x\\cdot\\{name} x$ として $n\\ge 2$ で部分積分し、$\\{other}^2x=1-\\{name}^2x$ を使う", if define { format!("$I_n=\\int_0^{{\\frac{{\\pi}}{{2}}}} \\{name}^n x\\,dx$ とおく。") } else { String::new() }),
        format!("I_n = \\left[{first}\\right]_0^{{\\frac{{\\pi}}{{2}}}} + (n-1)\\int_0^{{\\frac{{\\pi}}{{2}}}} \\{name}^{{n-2}}x\\{other}^2x\\,dx = (n-1)(I_{{n-2}} - I_n)"),
    )
}
fn wallis_steps(name: &str, n: i128) -> Vec<Step> {
    vec![
        wallis_parts(name, true),
        show("移項して $I_n$ について解くと", "nI_n = (n-1)I_{n-2} \\quad\\text{より}\\quad I_n = \\frac{n-1}{n} I_{n-2}".to_string()),
        show(format!("$I_0=\\frac{{\\pi}}{{2}}$、$I_1=1$ まで下げると"), format!("I_{{{n}}} = {} = {}", wallis_chain(n), tex(&wallis_value(n)))),
    ]
}

fn wallis_even(p: &Params) -> Result<Built, String> {
    let (c, n) = (p.i("cos") == 1, p.i("n"));
    let name = if c { "cos" } else { "sin" };
    let f = powi(if c { cos(x()) } else { sin(x()) }, n);
    Ok(definite(f, zero(), pik(6), wallis_value(n), wallis_steps(name, n)))
}

fn wallis_odd(p: &Params) -> Result<Built, String> {
    wallis_even(p)
}

fn poly_exp_n(p: &Params) -> Result<Built, String> {
    let n = p.i("n");
    let mut i = simp(e() - one());
    let mut chain = vec![format!("I_0 = {}", tex(&i))];
    for k in 1..=n {
        i = simp(e() - num(k) * i);
        chain.push(format!("I_{k} = {}", tex(&i)));
    }
    let f = powi(x(), n) * exp(x());
    let steps = vec![
        show("$I_n=\\int_0^1 x^n e^x\\,dx$ とおいて部分積分すると", "I_n = \\left[x^n e^x\\right]_0^1 - n I_{n-1} = e - n I_{n-1}".to_string()),
        show("$I_0$ から順に求める", chain.join(",\\quad ")),
    ];
    Ok(definite(f, zero(), one(), i, steps))
}

fn factorial(n: i128) -> i128 {
    (1..=n).product()
}

fn beta_integer(p: &Params) -> Result<Built, String> {
    let (m, n, lo, w) = (p.i("m"), p.i("n"), p.i("p"), p.i("w"));
    let hi = lo + w;
    let f = powi(lin(1, -lo), m) * powi(add(vec![num(hi), -x()]), n);
    let value = nq(qi(w.pow((m + n + 1) as u32)) * q(factorial(m) * factorial(n), factorial(m + n + 1)));
    let big = integrate_poly(&expand(&f), 'x');
    let (bracket, _) = eval_bracket(&big, 'x', &num(lo), &num(hi));
    let steps = vec![
        show("展開する", format!("{} = {}", tex(&f), tex(&expand(&f)))),
        show("項ごとに積分して端点を代入する", format!("{} = {}", bracket, tex(&value))),
    ];
    let alt = vec![
        show(format!("${}={}t$ とおくと $t$ は $0$ から $1$ まで", if lo == 0 { "x".to_string() } else { format!("x-{lo}") }, if w == 1 { String::new() } else { w.to_string() }), format!("{} = {}\\int_0^1 t^{{{m}}}(1-t)^{{{n}}}\\,dt", integral_tex(&f, &num(lo), &num(hi), "x"), w.pow((m + n + 1) as u32))),
        show("部分積分で $(1-t)$ の次数を $t$ に移すことを繰り返す", format!("\\int_0^1 t^{{{m}}}(1-t)^{{{n}}}\\,dt = \\frac{{{m}!\\,{n}!}}{{{}!}}", m + n + 1)),
        show("よって", tex(&value)),
    ];
    Ok(definite(f, num(lo), num(hi), value, steps).alt(alt))
}

fn wallis_general(p: &Params) -> Result<Built, String> {
    let (c, n) = (p.i("cos") == 1, p.i("n"));
    let name = if c { "cos" } else { "sin" };
    let statement = format!("$I_n=\\int_0^{{\\frac{{\\pi}}{{2}}}} \\{name}^n x\\,dx\\ (n=0,1,2,\\ldots)$ とする。$I_n$ を $n$ の式で表し、$I_{{{n}}}$ の値を求めよ。");
    let value = wallis_value(n);
    let steps = vec![
        wallis_parts(name, false),
        show("移項して $I_n$ について解くと", "I_n = \\frac{n-1}{n} I_{n-2}\\quad (n\\ge 2)".to_string()),
        show("$I_0=\\frac{\\pi}{2}$、$I_1=1$ から、帰納的に", "I_n = \\begin{cases} \\frac{n-1}{n}\\cdot\\frac{n-3}{n-2}\\cdots\\frac{1}{2}\\cdot\\frac{\\pi}{2} & (n\\text{ が偶数})\\\\ \\frac{n-1}{n}\\cdot\\frac{n-3}{n-2}\\cdots\\frac{2}{3} & (n\\text{ が奇数}) \\end{cases}".to_string()),
        show(format!("$n={n}$ のとき"), format!("I_{{{n}}} = {} = {}", wallis_chain(n), tex(&value))),
    ];
    let f = powi(if c { cos(x()) } else { sin(x()) }, n);
    let mut out = valued(statement, value.clone(), steps).claim(Claim::Val { expr: integral(f, 'x', zero(), pik(6)), value: value.clone() });
    out.answer = format!("I_n = \\frac{{n-1}}{{n}}\\cdot\\frac{{n-3}}{{n-2}}\\cdots \\times \\begin{{cases}} \\frac{{\\pi}}{{2}} & (n\\text{{ が偶数}}) \\\\ 1 & (n\\text{{ が奇数}}) \\end{{cases}},\\quad I_{{{n}}} = {}", tex(&value));
    Ok(out)
}

// ---------- Riemann sums ----------

fn riemann(limit_tex: String, summand: Expr, value: Expr, exp_: bool, steps: Vec<Step>) -> Built {
    let mut out = Built {
        kind: Some(Kind::RiemannLimit),
        statement: "次の極限値を求めよ。".into(),
        display: Some(limit_tex),
        answer: tex(&tidy(&value)),
        steps,
        ..Default::default()
    };
    out.claims.push(Claim::Riemann { summand, value: value.clone(), exp: exp_ });
    out.count(&value)
}
fn kk() -> Expr {
    var('k')
}
fn nn() -> Expr {
    var('n')
}

fn riemann_power(p: &Params) -> Result<Built, String> {
    let (m, form) = (p.i("m"), p.i("form"));
    let summand = powi(kk(), m) / powi(nn(), m + 1);
    let limit = if form == 0 {
        format!("\\lim_{{n\\to\\infty}}\\frac{{1}}{{n}}\\sum_{{k=1}}^{{n}}\\left(\\frac{{k}}{{n}}\\right)^{{{m}}}")
    } else {
        format!("\\lim_{{n\\to\\infty}}\\frac{{1^{{{m}}}+2^{{{m}}}+\\cdots+n^{{{m}}}}}{{n^{{{}}}}}", m + 1)
    }
    .replace("^{1}", "");
    let value = nq(q(1, m + 1));
    let steps = vec![
        show("$\\frac{1}{n}\\sum_{k=1}^{n} f\\left(\\frac{k}{n}\\right)$ の形に直すと、区分求積法から", format!("{} = \\int_0^1 x^{{{m}}}\\,dx", limit).replace("x^{1}", "x")),
        show("計算すると", tex(&value)),
    ];
    Ok(riemann(limit, summand, value, false, steps))
}

fn riemann_log(p: &Params) -> Result<Built, String> {
    let a = p.i("a");
    let summand = recip(add(vec![num(a) * nn(), kk()]));
    let an = if a == 1 { "n".to_string() } else { format!("{a}n") };
    let limit = format!("\\lim_{{n\\to\\infty}}\\sum_{{k=1}}^{{n}}\\frac{{1}}{{{an}+k}}");
    let value = simp(ln(nq(q(a + 1, a))));
    let steps = vec![
        show("分母と分子を $n$ で割ると", format!("\\sum_{{k=1}}^{{n}}\\frac{{1}}{{{an}+k}} = \\frac{{1}}{{n}}\\sum_{{k=1}}^{{n}}\\frac{{1}}{{{a}+\\frac{{k}}{{n}}}}").replace("{1+\\frac", "{1+\\frac")),
        show("区分求積法から", format!("\\int_0^1 \\frac{{dx}}{{{a}+x}} = {}", tex(&value))),
    ];
    Ok(riemann(limit, summand, value, false, steps))
}

fn riemann_quarter_pi(p: &Params) -> Result<Built, String> {
    let kind = p.i("kind");
    let (summand, limit, integrand, value) = match kind {
        0 => (nn() / add(vec![powi(nn(), 2), powi(kk(), 2)]), "\\lim_{n\\to\\infty}\\sum_{k=1}^{n}\\frac{n}{n^2+k^2}", "\\frac{1}{1+x^2}", pik(3)),
        1 => (kk() / add(vec![powi(nn(), 2), powi(kk(), 2)]), "\\lim_{n\\to\\infty}\\sum_{k=1}^{n}\\frac{k}{n^2+k^2}", "\\frac{x}{1+x^2}", rat(1, 2) * ln(num(2))),
        _ => (nn() / add(vec![num(3) * powi(nn(), 2), powi(kk(), 2)]), "\\lim_{n\\to\\infty}\\sum_{k=1}^{n}\\frac{n}{3n^2+k^2}", "\\frac{1}{3+x^2}", simp(pik(2) / sqrt(num(3)))),
    };
    let value = simp(value);
    let how = match kind {
        0 => "$x=\\tan\\theta$ と置換すると",
        1 => "$\\frac{(1+x^2)'}{1+x^2}$ の形なので",
        _ => "$x=\\sqrt{3}\\tan\\theta$ と置換すると",
    };
    let steps = vec![
        show("分母と分子を $n^2$ で割って $\\frac{1}{n}\\sum f\\left(\\frac{k}{n}\\right)$ の形にすると、区分求積法から", format!("{limit} = \\int_0^1 {integrand}\\,dx")),
        show(how, match kind {
            0 => format!("\\int_0^1 \\frac{{1}}{{1+x^2}}\\,dx = \\int_0^{{\\frac{{\\pi}}{{4}}}} d\\theta = {}", tex(&value)),
            1 => format!("\\int_0^1 \\frac{{x}}{{1+x^2}}\\,dx = \\frac{{1}}{{2}}\\left[\\log(1+x^2)\\right]_0^1 = {}", tex(&value)),
            _ => format!("\\int_0^1 \\frac{{1}}{{3+x^2}}\\,dx = \\frac{{1}}{{\\sqrt{{3}}}}\\int_0^{{\\frac{{\\pi}}{{6}}}} d\\theta = {}", tex(&value)),
        }),
    ];
    Ok(riemann(limit.into(), summand, value, false, steps))
}

fn riemann_product(p: &Params) -> Result<Built, String> {
    let b = p.i("b");
    let limit = if b == 1 {
        "\\lim_{n\\to\\infty}\\left(\\frac{(2n)!}{n!\\,n^n}\\right)^{\\frac{1}{n}}".to_string()
    } else {
        format!("\\lim_{{n\\to\\infty}}\\left(\\frac{{({}n)!}}{{({b}n)!\\,n^n}}\\right)^{{\\frac{{1}}{{n}}}}", b + 1)
    };
    let summand = ln(add(vec![num(b), kk() / nn()])) / nn();
    // ∫_0^1 log(b+x) dx = (b+1)log(b+1) - b log b - 1
    let log_value = simp(add(vec![num(b + 1) * ln(num(b + 1)), num(-b) * ln(num(b)), num(-1)]));
    let value = simp(nq(q((b + 1).pow((b + 1) as u32), b.pow(b as u32))) / e());
    let steps = vec![
        show(
            format!("分子の階乗を ${}$ までで割ると $n$ 個の積が残る", if b == 1 { "n!".to_string() } else { format!("({b}n)!") }),
            format!("\\frac{{({}n)!}}{{({b}n)!\\,n^n}} = \\frac{{({b}n+1)({b}n+2)\\cdots({b}n+n)}}{{n^n}} = \\prod_{{k=1}}^{{n}}\\left({b}+\\frac{{k}}{{n}}\\right)", b + 1).replace("(1n)", "n").replace("(2n)!}{n", "(2n)!}{n").replace("1n", "n"),
        ),
        show("対数をとると、積が和になる。区分求積法から", format!("\\log\\left(\\prod_{{k=1}}^{{n}}\\left({b}+\\frac{{k}}{{n}}\\right)\\right)^{{\\frac{{1}}{{n}}}} = \\frac{{1}}{{n}}\\sum_{{k=1}}^{{n}}\\log\\left({b}+\\frac{{k}}{{n}}\\right) \\to \\int_0^1 \\log({b}+x)\\,dx")),
        show(
            "$1=(x)'$ とみて部分積分すると",
            format!("\\int_0^1 \\log({b}+x)\\,dx = \\left[({b}+x)\\log({b}+x) - x\\right]_0^1 = {}", tex(&log_value)),
        ),
        show("指数に戻すと", format!("e^{{{}}} = {}", tex(&log_value), tex(&value))),
    ];
    Ok(riemann(limit, summand, value, true, steps))
}

// ---------- quadrature ----------

fn quad_fn(code: i128) -> (Expr, Q, Q, &'static str) {
    match code {
        0 => (recip(lin(1, 1)), qi(0), qi(1), "\\int_0^1 \\frac{dx}{1+x}"),
        1 => (recip(add(vec![powi(x(), 2), one()])), qi(0), qi(1), "\\int_0^1 \\frac{dx}{1+x^2}"),
        2 => (recip(x()), qi(1), qi(2), "\\int_1^2 \\frac{dx}{x}"),
        3 => (recip(lin(1, 1)), qi(0), qi(2), "\\int_0^2 \\frac{dx}{1+x}"),
        _ => (recip(x()), qi(1), qi(3), "\\int_1^3 \\frac{dx}{x}"),
    }
}

fn rule_value(f: &Expr, a: Q, b: Q, n: usize, simpson: bool) -> (Expr, String) {
    let h = (b - a) / qi(n as i128);
    let mut terms = Vec::new();
    let mut shown = Vec::new();
    for i in 0..=n {
        let w = if i == 0 || i == n { 1 } else if simpson { if i % 2 == 1 { 4 } else { 2 } } else { 2 };
        let y = simp(f.subs('x', &nq(a + h * qi(i as i128))));
        let yt = if tex(&y).starts_with('-') && i > 0 { format!("\\left({}\\right)", tex(&y)) } else { tex(&y) };
        shown.push(if w == 1 { yt } else if tex(&y).starts_with('-') { format!("{w}\\cdot\\left({}\\right)", tex(&y)) } else { format!("{w}\\cdot {}", tex(&y)) });
        terms.push(num(w) * y);
    }
    let factor = if simpson { h / qi(3) } else { h / qi(2) };
    let value = simp(nq(factor) * add(terms));
    (value, format!("{}\\left\\{{{}\\right\\}}", tex(&nq(factor)), shown.join("+")))
}

fn quadrature(statement: String, f: Expr, a: Q, b: Q, n: usize, simpson: bool, value: Expr, error: bool, steps: Vec<Step>) -> Built {
    let mut out = Built {
        kind: Some(Kind::Quadrature),
        statement,
        answer: tex(&tidy(&value)),
        steps,
        ..Default::default()
    };
    out.claims.push(Claim::Quadrature { f: f.clone(), a, b, n, simpson, value: value.clone(), error });
    out.count(&f).count(&value)
}

fn rule_problem(p: &Params, simpson: bool) -> Result<Built, String> {
    let (code, n) = (p.i("f"), p.i("n") as usize);
    let (f, a, b, int_tex) = quad_fn(code);
    let (value, sum) = rule_value(&f, a, b, n, simpson);
    let h = (b - a) / qi(n as i128);
    let statement = if simpson {
        format!("${int_tex}$ を、区間を ${n}$ 等分したシンプソン公式 $\\frac{{h}}{{3}}\\{{f(x_0)+4f(x_1)+2f(x_2)+\\cdots+4f(x_{{{}}})+f(x_{{{n}}})\\}}$ で近似した値を求めよ。", n - 1).replace("+2f(x_2)+\\cdots+4f(x_{1})", "")
    } else {
        format!("${int_tex}$ を、区間を ${n}$ 等分した台形公式 $\\frac{{h}}{{2}}\\{{f(x_0)+2f(x_1)+\\cdots+2f(x_{{{}}})+f(x_{{{n}}})\\}}$ で近似した値を求めよ。", n - 1).replace("+\\cdots+2f(x_{1})", "")
    };
    let steps = vec![
        show(format!("$h={}$、$x_i={}+ih$ として値を代入する", tex(&nq(h)), a), sum),
        show("計算すると", tex(&value)),
    ];
    Ok(quadrature(statement, f, a, b, n, simpson, value, false, steps))
}

fn trapezoid(p: &Params) -> Result<Built, String> {
    rule_problem(p, false)
}
fn simpson(p: &Params) -> Result<Built, String> {
    rule_problem(p, true)
}

fn simpson_cubic(p: &Params) -> Result<Built, String> {
    let (c2, lo, w) = (p.i("c2"), p.i("lo"), p.i("w"));
    let (a, b) = (qi(lo), qi(lo + w));
    let f = poly(&[(qi(1), 3), (qi(c2), 2)]);
    let (value, sum) = rule_value(&f, a, b, 2, true);
    let big = integrate_poly(&f, 'x');
    let (bracket, exact) = eval_bracket(&big, 'x', &nq(a), &nq(b));
    if !exact.same(&value) {
        return Err("三次式で一致しない".into());
    }
    let statement = format!("$\\int_{{{lo}}}^{{{}}} {}\\,dx$ の値と、シンプソン公式 $\\frac{{h}}{{3}}\\{{f(x_0)+4f(x_1)+f(x_2)\\}}$ による近似値を求め、両者が一致することを確かめよ。", lo + w, tex_integrand(&f));
    let steps = vec![
        show("積分の値", format!("{} = {}", bracket, tex(&exact))),
        show(format!("$h={}$ としてシンプソン公式を使う", w / 2), format!("{} = {}", sum, tex(&value))),
        say("両者は一致する。シンプソン公式は 3 次以下の多項式に対して正確な値を与える。"),
    ];
    Ok(quadrature(statement, f, a, b, 2, true, value, false, steps))
}

fn error_value(p: &Params) -> Result<Built, String> {
    let code = p.i("f");
    let (f, a, b, int_tex) = quad_fn(code);
    let (approx, sum) = rule_value(&f, a, b, 2, true);
    let exact = ln(num(match code {
        3 | 4 => 3,
        _ => 2,
    }));
    let value = simp(exact.clone() - approx.clone());
    let statement = format!("${int_tex}$ の値と、シンプソン公式 $\\frac{{h}}{{3}}\\{{f(x_0)+4f(x_1)+f(x_2)\\}}$ による近似値との差（真の値 $-$ 近似値）を求めよ。");
    let steps = vec![
        show("真の値", format!("{int_tex} = {}", tex(&exact))),
        show("シンプソン公式による近似値", format!("{} = {}", sum, tex(&approx))),
        show("差は", tex(&value)),
    ];
    Ok(quadrature(statement, f, a, b, 2, true, value, true, steps))
}

