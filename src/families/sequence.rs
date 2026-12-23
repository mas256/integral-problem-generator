//! 積分の漸化式：integral_reduction.
use super::{def, Def};
use crate::expr::*;
use crate::model::*;

pub fn defs() -> Vec<Def> {
    vec![
        def("integral_reduction", "tan_power", || grid(&[("n", vec![3, 4, 5, 6])]), || params(&[("n", 6)]), tan_power),
        def("integral_reduction", "wallis_even", || grid(&[("cos", vec![0, 1]), ("n", vec![4, 6, 8, 10])]), || params(&[("cos", 0), ("n", 6)]), wallis_even),
        def("integral_reduction", "wallis_odd", || grid(&[("cos", vec![0, 1]), ("n", vec![5, 7, 9, 11])]), || params(&[("cos", 1), ("n", 7)]), wallis_odd),
        def("integral_reduction", "poly_exp_n", || grid(&[("n", vec![3, 4, 5])]), || params(&[("n", 4)]), poly_exp_n),
        def("integral_reduction", "beta_integer", || grid(&[("m", vec![1, 2, 3]), ("n", vec![2, 3]), ("p", vec![0, 1]), ("w", vec![1, 2])]).into_iter().filter(|p| p.i("m") + p.i("n") >= 4).collect(), || params(&[("m", 2), ("n", 3), ("p", 1), ("w", 2)]), beta_integer),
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
