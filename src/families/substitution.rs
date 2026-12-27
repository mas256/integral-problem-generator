//! 置換：visible_composition, substitution_rewrite.
use super::{def, points, Def, ALL};
use crate::expr::*;
use crate::model::*;

pub fn defs() -> Vec<Def> {
    vec![
        def("visible_composition", "power_chain", || grid(&[("m", vec![2, 3]), ("k", vec![1, 2, 3, -1]), ("n", vec![2, 3, 4])]), || params(&[("m", 2), ("k", 1), ("n", 3)]), power_chain),
        def("visible_composition", "exp_chain", || grid(&[("m", vec![2, 3]), ("a", vec![1, -1, 2])]), || params(&[("m", 2), ("a", 1)]), exp_chain),
        def("visible_composition", "trig_chain", || grid(&[("cos", vec![0, 1]), ("n", vec![2, 3, 4])]), || params(&[("cos", 0), ("n", 3)]), trig_chain),
        def("visible_composition", "log_chain", || grid(&[("n", vec![1, 2, 3]), ("c", vec![1, 2, 3])]), || params(&[("n", 2), ("c", 1)]), log_chain),
        def("substitution_rewrite", "exp_rational", || grid(&[("k", vec![1, 2, 3])]), || params(&[("k", 1)]), exp_rational),
    ]
}

fn power_chain(p: &Params) -> Result<Built, String> {
    let (m, k, n) = (p.i("m"), p.i("k"), p.i("n"));
    let g = add(vec![powi(x(), m), num(k)]);
    let f = powi(x(), m - 1) * powi(g.clone(), n);
    let big = nq(q(1, m * (n + 1))) * powi(g.clone(), n + 1);
    let steps = vec![
        show(format!("$t={}$ とおくと $dt={}\\,dx$", tex(&g), tex(&g.deriv('x'))), format!("{} = \\frac{{1}}{{{m}}}\\int t^{{{n}}}\\,dt", indef_tex(&f, "x"))),
        show("積分して $t$ を戻すと", format!("{} + C", tex(&big))),
    ];
    Ok(indefinite(f, steps, big.clone(), big, &points(ALL)))
}

fn exp_chain(p: &Params) -> Result<Built, String> {
    let (m, a) = (p.i("m"), p.i("a"));
    let g = num(a) * powi(x(), m);
    let f = powi(x(), m - 1) * exp(g.clone());
    let big = nq(q(1, a * m)) * exp(g.clone());
    let steps = vec![
        show(format!("$t={}$ とおくと $dt={}\\,dx$", tex(&g), tex(&g.deriv('x'))), format!("{} = {}\\int e^t\\,dt", indef_tex(&f, "x"), tex(&nq(q(1, a * m))))),
        show("積分して $t$ を戻すと", format!("{} + C", tex(&big))),
    ];
    Ok(indefinite(f, steps, big.clone(), big, &points(ALL)))
}

fn trig_chain(p: &Params) -> Result<Built, String> {
    let (use_cos, n) = (p.i("cos") == 1, p.i("n"));
    let (g, f, big, sub) = if use_cos {
        (cos(x()), powi(cos(x()), n) * sin(x()), nq(q(-1, n + 1)) * powi(cos(x()), n + 1), "t=\\cos x,\\ dt=-\\sin x\\,dx")
    } else {
        (sin(x()), powi(sin(x()), n) * cos(x()), nq(q(1, n + 1)) * powi(sin(x()), n + 1), "t=\\sin x,\\ dt=\\cos x\\,dx")
    };
    let _ = g;
    let steps = vec![
        show(format!("${sub}$ とおく"), format!("{} = {}\\int t^{{{n}}}\\,dt", indef_tex(&f, "x"), if use_cos { "-" } else { "" })),
        show("積分して $t$ を戻すと", format!("{} + C", tex(&big))),
    ];
    Ok(indefinite(f, steps, big.clone(), big, &points(ALL)))
}

fn log_chain(p: &Params) -> Result<Built, String> {
    let (n, c) = (p.i("n"), p.i("c"));
    let f = num(c) * powi(ln(x()), n) / x();
    let big = nq(q(c, n + 1)) * powi(ln(x()), n + 1);
    let steps = vec![
        show("$t=\\log x$ とおくと $dt=\\frac{dx}{x}$", format!("{} = {}\\int t^{{{n}}}\\,dt", indef_tex(&f, "x"), if c == 1 { String::new() } else { c.to_string() })),
        show("積分して $t$ を戻すと", format!("{} + C", tex(&big))),
    ];
    Ok(indefinite(f, steps, big.clone(), big, &points(|v| v > 0.0)).statement("次の不定積分を求めよ。ただし $x>0$ とする。"))
}

fn exp_rational(p: &Params) -> Result<Built, String> {
    let k = p.i("k");
    let f = recip(add(vec![exp(x()), num(k)]));
    let raw = nq(q(1, k)) * add(vec![ln_abs(t()), -ln_abs(add(vec![t(), num(k)]))]).subs('t', &exp(x()));
    let fin = nq(q(1, k)) * add(vec![x(), -ln(add(vec![exp(x()), num(k)]))]);
    let steps = vec![
        show("$t=e^x$ とおくと $dx=\\frac{dt}{t}$", format!("{} = \\int \\frac{{dt}}{{t(t+{k})}} = \\frac{{1}}{{{k}}}\\int\\left(\\frac{{1}}{{t}}-\\frac{{1}}{{t+{k}}}\\right)dt", indef_tex(&f, "x"))),
        show("積分して $t=e^x$ を戻すと", format!("{} + C", tex(&raw))),
        say(format!("$\\log e^x=x$、$e^x+{k}>0$ で整理する。")),
    ];
    Ok(indefinite(f, steps, raw, fin, &points(ALL)))
}

