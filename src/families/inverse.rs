//! 逆関数 f⁻¹(x) の定積分。逆関数は問題文で f から定め、固有の名前は使わない。
use super::combined::{int, simp};
use super::{def, Def};
use crate::expr::*;
use crate::model::*;

pub fn defs() -> Vec<Def> {
    vec![
        def("inverse_function_integral", "polynomial_inverse", || grid(&[("p", vec![1, 2, 3]), ("n", vec![1, 2])]), || params(&[("p", 1), ("n", 1)]), polynomial_inverse),
        def("inverse_function_integral", "sine_inverse", || grid(&[("th", vec![2, 3, 4])]), || params(&[("th", 2)]), sine_inverse),
        def("inverse_function_integral", "tangent_inverse", || grid(&[("th", vec![2, 3, 4])]), || params(&[("th", 3)]), tangent_inverse),
        def("inverse_function_integral", "exp_product_inverse", || grid(&[("n", vec![1, 2])]), || params(&[("n", 1)]), exp_product_inverse),
        def("inverse_function_integral", "exponential_inverse", || grid(&[("kind", vec![0, 1]), ("m", vec![2, 3])]), || params(&[("kind", 0), ("m", 2)]), exponential_inverse),
        def("inverse_function_integral", "inverse_pair", || grid(&[("kind", vec![0, 1, 2]), ("iv", vec![0, 1, 2])]).into_iter().filter(|p| p.i("kind") != 1 || p.i("iv") == 0).collect(), || params(&[("kind", 0), ("iv", 0)]), inverse_pair),
    ]
}

fn th_tex(k: i128) -> String {
    tex(&pik(k))
}

/// ∫_a^b f⁻¹(x) dx = [t f(t)] - ∫ f(t) dt; f increases on `dom`, f(ta) = a, f(tb) = b.
#[allow(clippy::too_many_arguments)]
fn inverse_problem(f_tex: &str, f: Expr, dom: (Expr, Expr), a: Expr, b: Expr, ta: Expr, tb: Expr, value: Expr, mid: Step) -> Built {
    let inv = Expr::Inv { f: Box::new(f.subs('x', &t())), v: 't', lo: Box::new(dom.0), hi: Box::new(dom.1), arg: Box::new(x()) };
    let whole = int(&a, &b, "f^{-1}(x)", "x");
    let (tat, tbt) = (tex(&ta), tex(&tb));
    let steps = vec![
        show(
            format!("$x=f(t)$ とおくと $f^{{-1}}(x)=t$、$dx=f'(t)\\,dt$、$t$ は ${tat}$ から ${tbt}$ まで"),
            format!("{whole} = {}", int(&ta, &tb, "t f'(t)", "t")),
        ),
        show("部分積分すると、$f$ の積分になる", format!("{} = \\left[t f(t)\\right]_{{{tat}}}^{{{tbt}}} - {}", int(&ta, &tb, "t f'(t)", "t"), int(&ta, &tb, "f(t)", "t"))),
        mid,
        show("よって", tex(&tidy(&value))),
    ];
    definite(inv, a, b, value, steps).statement(format!("${f_tex}$ の逆関数を $f^{{-1}}(x)$ とする。次の定積分を求めよ。")).shown("f^{-1}(x)").count(&f)
}

fn polynomial_inverse(p: &Params) -> Result<Built, String> {
    let (pp, n) = (p.i("p"), p.i("n"));
    let f = poly(&[(qi(1), 3), (qi(pp), 1)]);
    let top = n * n * n + pp * n;
    let area = q(n.pow(4), 4) + q(pp * n * n, 2);
    let value = nq(qi(n * top) - area);
    let mid = show("右辺を計算する", format!("{n}\\cdot {top} - {}", tex(&nq(area))));
    Ok(inverse_problem(&format!("f(x)={}", tex(&f)), f, (num(-1), num(n + 1)), zero(), num(top), zero(), num(n), value, mid))
}

fn sine_inverse(p: &Params) -> Result<Built, String> {
    let th = p.i("th");
    let b = simp(sin(pik(th)));
    let value = simp(add(vec![b.clone() * pik(th), cos(pik(th)), num(-1)]));
    let mid = show("右辺を計算する", format!("{}\\cdot {} - \\left[-\\cos t\\right]_0^{{{}}}", tex(&b), th_tex(th), th_tex(th)));
    let f_tex = "f(x)=\\sin x\\ \\left(-\\frac{\\pi}{2}\\le x\\le\\frac{\\pi}{2}\\right)";
    Ok(inverse_problem(f_tex, sin(x()), (pik(-6), pik(6)), zero(), b, zero(), pik(th), value, mid))
}

fn tangent_inverse(p: &Params) -> Result<Built, String> {
    let th = p.i("th");
    let b = simp(tan(pik(th)));
    let value = simp(add(vec![b.clone() * pik(th), ln(cos(pik(th)))]));
    let mid = show("$\\int \\tan t\\,dt=-\\log|\\cos t|+C$ を使う", format!("{}\\cdot {} - \\left[-\\log|\\cos t|\\right]_0^{{{}}}", tex(&b), th_tex(th), th_tex(th)));
    let f_tex = "f(x)=\\tan x\\ \\left(-\\frac{\\pi}{2}< x<\\frac{\\pi}{2}\\right)";
    Ok(inverse_problem(f_tex, tan(x()), (pik(-5), pik(5)), zero(), b, zero(), pik(th), value, mid))
}

fn exp_product_inverse(p: &Params) -> Result<Built, String> {
    let n = p.i("n");
    let b = simp(num(n) * exp(num(n)));
    let value = simp(add(vec![num(n * n - n + 1) * exp(num(n)), num(-1)]));
    let mid = show("$\\int t e^t\\,dt=(t-1)e^t+C$ を使う", format!("{n}\\cdot {} - \\left[(t-1)e^t\\right]_0^{{{n}}}", tex(&b)));
    Ok(inverse_problem("f(x)=xe^x\\ (x\\ge 0)", x() * exp(x()), (zero(), num(n + 1)), zero(), b, zero(), num(n), value, mid))
}

fn exponential_inverse(p: &Params) -> Result<Built, String> {
    let (kind, m) = (p.i("kind"), p.i("m"));
    let l = ln(num(m));
    let (sh, ch) = (q(m * m - 1, 2 * m), q(m * m + 1, 2 * m));
    let half = |s: i128| rat(1, 2) * add(vec![exp(x()), num(s) * exp(-x())]);
    let lt = tex(&l);
    if kind == 0 {
        let value = simp(add(vec![nq(sh) * l.clone(), nq(qi(1) - ch)]));
        let mid = show("右辺を計算する", format!("{}\\cdot {lt} - \\left[\\frac{{e^t+e^{{-t}}}}{{2}}\\right]_0^{{{lt}}}", tex(&nq(sh))));
        Ok(inverse_problem("f(x)=\\frac{e^x-e^{-x}}{2}", half(-1), (num(-3), num(3)), zero(), nq(sh), zero(), l, value, mid))
    } else {
        let value = simp(add(vec![nq(ch) * l.clone(), nq(-sh)]));
        let mid = show("右辺を計算する", format!("{}\\cdot {lt} - \\left[\\frac{{e^t-e^{{-t}}}}{{2}}\\right]_0^{{{lt}}}", tex(&nq(ch))));
        Ok(inverse_problem("f(x)=\\frac{e^x+e^{-x}}{2}\\ (x\\ge 0)", half(1), (zero(), num(3)), one(), nq(ch), zero(), l, value, mid))
    }
}

/// ∫_a^b f dx + ∫_{f(a)}^{f(b)} g dx = b f(b) - a f(a) for g = f⁻¹
fn inverse_pair(p: &Params) -> Result<Built, String> {
    let (kind, iv) = (p.i("kind"), p.i("iv"));
    let (a, b) = [(0, 1), (1, 2), (0, 2)][iv as usize];
    let x2 = powi(x(), 2);
    let (f, g, g_tex, ends): (Expr, Expr, &str, &str) = match kind {
        0 => (exp(x2), sqrt(ln(x())), "\\sqrt{\\log x}", "y=e^{x^2}\\ (x\\ge 0)"),
        1 => (apow(2, x2), sqrt(ln(x()) / ln(num(2))), "\\sqrt{\\log_2 x}", "y=2^{x^2}\\ (x\\ge 0)"),
        _ => (sqrt(add(vec![powi(x(), 3), one()])), pow(add(vec![x2, num(-1)]), q(1, 3)), "\\sqrt[3]{x^2-1}", "y=\\sqrt{x^3+1}\\ (x\\ge 0)"),
    };
    let at = |k: i128| simp(f.subs('x', &num(k)));
    let (fa, fb) = (at(a), at(b));
    let value = simp(add(vec![num(b) * fb.clone(), num(-a) * fa.clone()]));
    let first = integral_tex(&f, &num(a), &num(b), "x");
    let second = int(&fa, &fb, g_tex, "x");
    let steps = vec![
        show(
            format!("$f(x)={}$ とおく。${ends}$ を $x$ について解くと、後の積分の被積分関数は $f$ の逆関数だとわかる", tex(&f)),
            format!("f^{{-1}}(x) = {g_tex}"),
        ),
        show(format!("後の積分で $x=f(t)$ とおくと $f^{{-1}}(x)=t$、$t$ は ${a}$ から ${b}$ まで"), format!("{second} = \\int_{{{a}}}^{{{b}}} t f'(t)\\,dt")),
        show("2つの積分を足すと、積の微分の形になる", format!("\\int_{{{a}}}^{{{b}}} \\left\\{{f(t)+t f'(t)\\right\\}}dt = \\left[t f(t)\\right]_{{{a}}}^{{{b}}} = {}", tex(&tidy(&value)))),
    ];
    let expr = add(vec![integral(f.clone(), 'x', num(a), num(b)), integral(g, 'x', fa.clone(), fb.clone())]);
    let out = Built {
        kind: Some(Kind::Definite),
        statement: "次の値を求めよ。".into(),
        display: Some(format!("{first} + {second}")),
        answer: tex(&tidy(&value)),
        steps,
        claims: vec![Claim::Val { expr, value: value.clone() }],
        ..Default::default()
    };
    Ok(out.count(&f).count(&value))
}
