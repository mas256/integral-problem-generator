//! 対称性：parity, periodicity, interval_reversal, reciprocal_substitution.
use super::{def, Def};
use crate::expr::*;
use crate::model::*;

pub fn defs() -> Vec<Def> {
    vec![
        def("parity", "odd_transcendental", || grid(&[("m", vec![1, 2, 3]), ("k", vec![1, 2]), ("b", vec![0, 1, 2])]), || params(&[("m", 2), ("k", 1), ("b", 0)]), odd_transcendental),
        def("parity", "mixed_parity", || grid(&[("c3", vec![-3, 2]), ("c2", vec![1, 3]), ("c0", vec![0, 1]), ("a", vec![1, 2])]), || params(&[("c3", -3), ("c2", 1), ("c0", 0), ("a", 2)]), mixed_parity),
        def("parity", "even_double", || grid(&[("k", vec![1, 2]), ("odd", vec![0, 1, 2]), ("b", vec![2, 4, 6])]), || params(&[("k", 1), ("odd", 0), ("b", 6)]), even_double),
        def("periodicity", "shifted_period", || grid(&[("cos", vec![0, 1]), ("al", vec![2, 3, 4]), ("m", vec![1, 2]), ("c", vec![1, 2])]), || params(&[("cos", 0), ("al", 4), ("m", 2), ("c", 1)]), shifted_period),
        def("periodicity", "many_periods", || grid(&[("cos", vec![0, 1]), ("n", vec![2, 3, 4, 5]), ("k", vec![1, 2])]), || params(&[("cos", 0), ("n", 5), ("k", 1)]), many_periods),
        def("interval_reversal", "sum_to_one_exp", || grid(&[("g", vec![0, 1]), ("a", vec![1, 2, 3]), ("k", vec![1, 2])]), || params(&[("g", 0), ("a", 2), ("k", 1)]), sum_to_one_exp),
        def("interval_reversal", "complementary_trig", || grid(&[("n", vec![1, 2, 3, 4]), ("cosnum", vec![0, 1])]), || params(&[("n", 3), ("cosnum", 0)]), complementary_trig),
        def("interval_reversal", "x_times_trig_power", || grid(&[("kind", vec![0, 1, 2]), ("c", vec![1, 2])]), || params(&[("kind", 1), ("c", 1)]), x_times_trig_power),
        def("interval_reversal", "king_log", || grid(&[("c", vec![1, 2, 4])]), || params(&[("c", 1)]), king_log),
        def("interval_reversal", "x_weighted", || grid(&[("k", vec![1, 3]), ("c", vec![1, 2, 4])]).into_iter().filter(|p| (p.i("k"), p.i("c")) != (3, 1)).collect(), || params(&[("k", 1), ("c", 1)]), x_weighted),
        def("interval_reversal", "king_log_rational", || grid(&[("c", vec![1, 2, 4])]), || params(&[("c", 1)]), king_log_rational),
        def("reciprocal_substitution", "log_vanish", || grid(&[("b", vec![0, 1, 2]), ("a", vec![2, 3]), ("c", vec![1, 2])]), || params(&[("b", 0), ("a", 2), ("c", 1)]), log_vanish),
        def("reciprocal_substitution", "rational_pair", || grid(&[("n", vec![3, 4, 5, 6, 7]), ("w", vec![0, 1])]), || params(&[("n", 3), ("w", 0)]), rational_pair),
    ]
}

fn simp(e: Expr) -> Expr {
    tidy(&expand(&e))
}
fn sym(f: Expr, a: Expr, value: Expr, steps: Vec<Step>) -> Built {
    definite(f, -a.clone(), a, value, steps)
}

// ---------- parity ----------

fn odd_transcendental(p: &Params) -> Result<Built, String> {
    let (m, k, b) = (p.i("m"), p.i("k"), p.i("b"));
    let a = match b {
        0 => pi(),
        1 => pik(6),
        _ => one(),
    };
    let kx = num(k) * x();
    let (f, why) = if m % 2 == 0 { (powi(x(), m) * sin(kx), format!("$x^{m}$ は偶関数、$\\sin$ は奇関数")) } else { (powi(x(), m) * cos(kx), format!("$x^{{{m}}}$ は奇関数、$\\cos$ は偶関数").replace("x^{1}", "x")) };
    let steps = vec![
        say(format!("{why}なので、積 $f(x)$ は $f(-x)=-f(x)$ を満たす奇関数。")),
        show("区間が原点について対称なので", format!("{} = 0", integral_tex(&f, &(-a.clone()), &a, "x"))),
    ];
    Ok(sym(f, a, zero(), steps))
}

fn mixed_parity(p: &Params) -> Result<Built, String> {
    let (c3, c2, c0, a) = (p.i("c3"), p.i("c2"), p.i("c0"), p.i("a"));
    let f = poly(&[(qi(1), 5), (qi(c3), 3), (qi(c2), 2), (qi(c0), 0)]);
    let even = poly(&[(qi(c2), 2), (qi(c0), 0)]);
    let big = integrate_poly(&even, 'x');
    let (bracket, half) = eval_bracket(&big, 'x', &zero(), &num(a));
    let value = simp(num(2) * half);
    let steps = vec![
        say("奇数次の項は奇関数なので、対称な区間での積分は 0。偶数次の項は 0 から $a$ までの 2 倍になる。"),
        show("偶数次の項だけを残すと", format!("{} = 2\\int_0^{{{a}}} {} \\, dx = 2{} = {}", integral_tex(&f, &num(-a), &num(a), "x"), tex_integrand(&even), bracket, tex(&value))),
    ];
    Ok(sym(f, num(a), value, steps))
}

fn even_double(p: &Params) -> Result<Built, String> {
    let (k, odd, b) = (p.i("k"), p.i("odd"), p.i("b"));
    let a = pik(b);
    let (odd_part, name) = match odd {
        0 => (x() * cos(x()), "x\\cos x"),
        1 => (powi(x(), 2) * sin(x()), "x^2\\sin x"),
        _ => (powi(sin(x()), 3), "\\sin^3 x"),
    };
    let f = add(vec![num(k) * cos(x()), odd_part]);
    let value = simp(num(2 * k) * sin(a.clone()));
    let steps = vec![
        say(format!("${name}$ は奇関数なので対称な区間で 0、$\\cos x$ は偶関数なので 0 からの 2 倍。")),
        show("よって", format!("{} = {}\\int_0^{{{}}} \\cos x\\,dx = {}", integral_tex(&f, &(-a.clone()), &a, "x"), 2 * k, tex(&a), tex(&value))),
    ];
    Ok(sym(f, a, value, steps))
}

// ---------- periodicity ----------

fn shifted_period(p: &Params) -> Result<Built, String> {
    let (use_cos, al, m, c) = (p.i("cos") == 1, p.i("al"), p.i("m"), p.i("c"));
    let lo = pik(al);
    let hi = simp(pik(al + 12 * m));
    let base = if use_cos { cos(x()) } else { sin(x()) };
    let f = num(c) * powi(base, 2);
    let value = simp(nq(q(c * m, 2)) * pi());
    let rule = if use_cos { "\\cos^2 x=\\frac{1+\\cos 2x}{2}" } else { "\\sin^2 x=\\frac{1-\\cos 2x}{2}" };
    let steps = vec![
        say(format!("被積分関数は周期 $\\pi$ の関数で、区間の長さは ${}$。周期関数の 1 周期分の積分は始点によらない。", tex(&(num(m) * pi())))),
        show(format!("${rule}$ で、$\\cos 2x$ の部分は 1 周期分で 0 になる"), format!("{} = {}\\int_0^{{{}}} \\frac{{1}}{{2}}\\,dx = {}", integral_tex(&f, &lo, &hi, "x"), if c == 1 { String::new() } else { c.to_string() }, tex(&(num(m) * pi())), tex(&value))),
    ];
    Ok(definite(f, lo, hi, value, steps))
}

fn many_periods(p: &Params) -> Result<Built, String> {
    let (use_cos, n, k) = (p.i("cos") == 1, p.i("n"), p.i("k"));
    let kx = num(k) * x();
    let f = abs(if use_cos { cos(kx) } else { sin(kx) });
    let hi = simp(num(n) * pi());
    let value = num(2 * n);
    let period = if k == 1 { "\\pi".to_string() } else { format!("\\frac{{\\pi}}{{{k}}}") };
    let steps = vec![
        say(format!("$|{}|$ は周期 ${period}$ の関数で、区間 $[0,{}]$ には ${}$ 周期分が入る。", if use_cos { "\\cos" } else { "\\sin" }, tex(&hi), n * k)),
        show("1 周期分の積分は", format!("\\int_0^{{{period}}} {}\\,dx = {}", tex(&f), tex(&rat(2, k)))),
        show("よって", format!("{} = {}\\cdot{} = {}", integral_tex(&f, &zero(), &hi, "x"), n * k, tex(&rat(2, k)), 2 * n)),
    ];
    Ok(definite(f, zero(), hi, value, steps))
}

// ---------- interval reversal ----------

fn sum_to_one_exp(p: &Params) -> Result<Built, String> {
    let (g, a, k) = (p.i("g"), p.i("a"), p.i("k"));
    let top = if g == 0 { one() } else { powi(x(), 2) };
    let f = top.clone() / add(vec![one(), exp(num(k) * x())]);
    let value = if g == 0 { num(a) } else { nq(q(a * a * a, 3)) };
    let ex = if k == 1 { "x".to_string() } else { format!("{k}x") };
    let steps = vec![
        show(format!("$x=-t$ とおくと、求める積分 $I$ は"), format!("I = \\int_{{{}}}^{{{a}}} \\frac{{{}e^{{{ex}}}}}{{1+e^{{{ex}}}}}\\,dx", -a, tex(&top)).replace("{1e", "{e")),
        show("もとの式と足すと、分母がそろって", format!("2I = \\int_{{{}}}^{{{a}}} {}\\,dx = {}", -a, tex(&top), tex(&simp(num(2) * value.clone())))),
        show("よって", format!("I = {}", tex(&value))),
    ];
    Ok(sym(f, num(a), value, steps))
}

fn complementary_trig(p: &Params) -> Result<Built, String> {
    let (n, cosnum) = (p.i("n"), p.i("cosnum") == 1);
    let (s, c) = (powi(sin(x()), n), powi(cos(x()), n));
    let f = (if cosnum { c.clone() } else { s.clone() }) / add(vec![s.clone(), c.clone()]);
    let hi = pik(6);
    let value = pik(3);
    let steps = vec![
        {
            let other = (if cosnum { s.clone() } else { c.clone() }) / add(vec![s.clone(), c.clone()]);
            show("求める積分を $I$ とする。$x=\\frac{\\pi}{2}-t$ とおくと $\\sin$ と $\\cos$ が入れ替わるので、文字を $x$ に戻して", format!("I = {}", integral_tex(&other, &zero(), &hi, "x")))
        },
        show("もとの積分と足すと、分子が分母と等しくなり", "2I = \\int_0^{\\frac{\\pi}{2}} 1\\,dx = \\frac{\\pi}{2}"),
        show("よって", format!("I = {}", tex(&value))),
    ];
    Ok(definite(f, zero(), hi, value, steps))
}

fn x_times_trig_power(p: &Params) -> Result<Built, String> {
    let (kind, c) = (p.i("kind"), p.i("c"));
    let (trig, n) = match kind {
        0 => (sin(x()), 2),
        1 => (sin(x()), 3),
        _ => (cos(x()), 2),
    };
    let f = num(c) * x() * powi(trig.clone(), n);
    // ∫_0^π (trig)^n dx
    let whole = if n == 2 { pik(6) } else { rat(4, 3) };
    let value = simp(nq(q(c, 2)) * pi() * whole.clone());
    let (reduce, parts) = match kind {
        0 => ("\\sin^2 x=\\frac{1-\\cos 2x}{2}", "\\int_0^{\\pi} x\\cos 2x\\,dx = \\left[\\frac{x\\sin 2x}{2}\\right]_0^{\\pi}-\\int_0^{\\pi}\\frac{\\sin 2x}{2}\\,dx = 0"),
        1 => ("\\sin^3 x=\\frac{3\\sin x-\\sin 3x}{4}", "\\int_0^{\\pi} x\\sin kx\\,dx = \\left[-\\frac{x\\cos kx}{k}\\right]_0^{\\pi}+\\int_0^{\\pi}\\frac{\\cos kx}{k}\\,dx = \\frac{\\pi}{k}\\ (k=1,3)"),
        _ => ("\\cos^2 x=\\frac{1+\\cos 2x}{2}", "\\int_0^{\\pi} x\\cos 2x\\,dx = \\left[\\frac{x\\sin 2x}{2}\\right]_0^{\\pi}-\\int_0^{\\pi}\\frac{\\sin 2x}{2}\\,dx = 0"),
    };
    // the reduced integrand, and how the pieces add up
    let (rewritten, combine) = match kind {
        1 => (
            format!("{}x\\sin x - {}x\\sin 3x", coef(&rat(3 * c, 4)), coef(&rat(c, 4))),
            format!("{}\\cdot\\pi - {}\\cdot\\frac{{\\pi}}{{3}}", tex(&rat(3 * c, 4)), tex(&rat(c, 4))),
        ),
        _ => {
            let (h, op) = (rat(c, 2), if kind == 0 { "-" } else { "+" });
            let combine = if c == 2 {
                format!("\\int_0^{{\\pi}} x\\,dx {op} 0")
            } else {
                format!("{}\\int_0^{{\\pi}} x\\,dx {op} {}\\cdot 0 = {}\\cdot\\frac{{\\pi^2}}{{2}}", coef(&h), tex(&h), tex(&h))
            };
            (format!("{}x {op} {}x\\cos 2x", coef(&h), coef(&h)), combine)
        }
    };
    let steps = vec![
        show(format!("${reduce}$ で次数を下げる"), format!("{} = {}", tex(&f), rewritten)),
        show("$x$ を微分する側にして部分積分する", parts.to_string()),
        show("合わせると", format!("{} = {} = {}", integral_tex(&f, &zero(), &pi(), "x"), combine, tex(&value))),
    ];
    let name = if kind == 2 { "\\cos" } else { "\\sin" };
    let alt = vec![
        show(format!("$x=\\pi-t$ とおくと ${name}^{n}(\\pi-t)={name}^{n} t$ なので、求める積分 $I$ は").replace("^{n}", &format!("^{n}")), format!("I = \\int_0^{{\\pi}} {}(\\pi-t){name}^{n} t\\,dt", if c == 1 { String::new() } else { c.to_string() })),
        show("もとの式と足して $x$ を外す", format!("2I = {}\\pi\\int_0^{{\\pi}} {name}^{n} x\\,dx = {}\\pi\\cdot{}", if c == 1 { String::new() } else { c.to_string() }, if c == 1 { String::new() } else { c.to_string() }, tex(&whole))),
        show("よって", format!("I = {}", tex(&value))),
    ];
    Ok(definite(f, zero(), pi(), value, steps).alt(alt))
}

fn king_log(p: &Params) -> Result<Built, String> {
    let c = p.i("c");
    let f = num(c) * ln(add(vec![one(), tan(x())]));
    let value = simp(nq(q(c, 8)) * pi() * ln(num(2)));
    let steps = vec![
        show("$x=\\frac{\\pi}{4}-t$ とおくと、加法定理から", "1+\\tan\\left(\\frac{\\pi}{4}-t\\right) = \\frac{2}{1+\\tan t}".to_string()),
        show("したがって求める積分 $I$ について", format!("I = {}\\int_0^{{\\frac{{\\pi}}{{4}}}} \\left(\\log 2-\\log(1+\\tan t)\\right)dt", if c == 1 { String::new() } else { c.to_string() })),
        show(
            "右辺の積分は $I$ そのものなので",
            format!("I = {}\\cdot\\frac{{\\pi}}{{4}}\\log 2 - I \\quad\\text{{より}}\\quad I = {}", if c == 1 { "1".to_string() } else { c.to_string() }, tex(&value)).replace("= 1\\cdot", "= "),
        ),
    ];
    Ok(definite(f, zero(), pik(3), value, steps))
}

fn x_weighted(p: &Params) -> Result<Built, String> {
    let (k, c) = (p.i("k"), p.i("c"));
    let f = num(c) * x() * sin(x()) / add(vec![num(k), powi(cos(x()), 2)]);
    // ∫_0^π sin/(k+cos²) = ∫_{-1}^{1} du/(k+u²)
    let inner = if k == 1 { pik(6) } else { simp(pik(4) / sqrt(num(3))) };
    let value = simp(nq(q(c, 2)) * pi() * inner.clone());
    let steps = vec![
        show(
            "$x=\\pi-t$ とおくと $\\sin(\\pi-t)=\\sin t$、$\\cos^2(\\pi-t)=\\cos^2 t$ なので",
            format!("I = {}\\int_0^{{\\pi}} \\frac{{(\\pi-t)\\sin t}}{{{k}+\\cos^2 t}}\\,dt = {}\\pi\\int_0^{{\\pi}} \\frac{{\\sin t}}{{{k}+\\cos^2 t}}\\,dt - I", coef(&num(c)), coef(&num(c))),
        ),
        show("移項すると $x$ が外れる", format!("2I = {}\\pi\\int_0^{{\\pi}} \\frac{{\\sin x}}{{{k}+\\cos^2 x}}\\,dx", coef(&num(c)))),
        show("$u=\\cos x$ とおくと $du=-\\sin x\\,dx$、$u$ は $1$ から $-1$ まで", format!("\\int_0^{{\\pi}} \\frac{{\\sin x}}{{{k}+\\cos^2 x}}\\,dx = \\int_{{-1}}^{{1}} \\frac{{du}}{{{k}+u^2}}")),
        show(
            if k == 1 { "$u=\\tan\\theta$ とおくと $\\theta$ は $-\\frac{\\pi}{4}$ から $\\frac{\\pi}{4}$ まで".to_string() } else { "$u=\\sqrt{3}\\tan\\theta$ とおくと $\\theta$ は $-\\frac{\\pi}{6}$ から $\\frac{\\pi}{6}$ まで".to_string() },
            if k == 1 { format!("\\int_{{-1}}^{{1}} \\frac{{du}}{{1+u^2}} = \\int_{{-\\frac{{\\pi}}{{4}}}}^{{\\frac{{\\pi}}{{4}}}} d\\theta = {}", tex(&inner)) } else { format!("\\int_{{-1}}^{{1}} \\frac{{du}}{{3+u^2}} = \\frac{{1}}{{\\sqrt{{3}}}}\\int_{{-\\frac{{\\pi}}{{6}}}}^{{\\frac{{\\pi}}{{6}}}} d\\theta = {}", tex(&inner)) },
        ),
        show("よって", format!("2I = {}\\pi\\cdot{} \\quad\\text{{より}}\\quad I = {}", coef(&num(c)), tex(&inner), tex(&value))),
    ];
    Ok(definite(f, zero(), pi(), value, steps))
}

fn king_log_rational(p: &Params) -> Result<Built, String> {
    let c = p.i("c");
    let f = num(c) * ln(lin(1, 1)) / add(vec![powi(x(), 2), one()]);
    let value = simp(nq(q(c, 8)) * pi() * ln(num(2)));
    let steps = vec![
        show("$x=\\tan\\theta$ とおくと $\\frac{dx}{1+x^2}=d\\theta$、$\\theta$ は $0$ から $\\frac{\\pi}{4}$ まで", format!("{} = {}J,\\quad J=\\int_0^{{\\frac{{\\pi}}{{4}}}} \\log(1+\\tan\\theta)\\,d\\theta", integral_tex(&f, &zero(), &one(), "x"), if c == 1 { String::new() } else { c.to_string() })),
        show("$\\theta=\\frac{\\pi}{4}-t$ とおくと、加法定理から", "1+\\tan\\left(\\frac{\\pi}{4}-t\\right) = 1+\\frac{1-\\tan t}{1+\\tan t} = \\frac{2}{1+\\tan t}".to_string()),
        show("したがって", "J = \\int_0^{\\frac{\\pi}{4}} \\left(\\log 2-\\log(1+\\tan t)\\right)dt = \\frac{\\pi}{4}\\log 2 - J \\quad\\text{より}\\quad J = \\frac{\\pi\\log 2}{8}".to_string()),
        show("よって", format!("{} = {}", integral_tex(&f, &zero(), &one(), "x"), tex(&value))),
    ];
    Ok(definite(f, zero(), one(), value, steps))
}

// ---------- reciprocal substitution ----------

fn log_vanish(p: &Params) -> Result<Built, String> {
    let (b, a, c) = (p.i("b"), p.i("a"), p.i("c"));
    let den = poly(&[(qi(1), 2), (qi(b), 1), (qi(1), 0)]);
    let f = num(c) * ln(x()) / den.clone();
    let steps = vec![
        show("$x=\\frac{1}{t}$ とおくと $dx=-\\frac{dt}{t^2}$、端点は入れ替わる", format!("I = \\int_{{{}}}^{{{}}} \\frac{{-{}\\log t}}{{{}}}\\,dt = -I", tex(&nq(q(1, a))), a, if c == 1 { String::new() } else { c.to_string() }, tex(&den.subs('x', &t())))),
        show("よって $2I=0$ で", "I = 0".to_string()),
    ];
    Ok(definite(f, nq(q(1, a)), num(a), zero(), steps))
}

fn rational_pair(p: &Params) -> Result<Built, String> {
    let (n, w) = (p.i("n"), p.i("w"));
    let (lo, hi, th) = if w == 0 { (simp(tan(pik(2))), simp(tan(pik(4))), 2) } else { (simp(tan(pik(1))), simp(tan(pik(5))), 4) };
    let f = recip(add(vec![powi(x(), 2), one()]) * add(vec![powi(x(), n), one()]));
    let value = simp(pik(th) / num(2));
    let steps = vec![
        show("$x=\\frac{1}{t}$ とおくと、端点が入れ替わって", format!("I = \\int_{{{}}}^{{{}}} \\frac{{t^{n}}}{{(1+t^2)(1+t^{n})}}\\,dt", tex(&lo), tex(&hi))),
        show("もとの式と足すと", format!("2I = \\int_{{{}}}^{{{}}} \\frac{{dx}}{{1+x^2}} = {}", tex(&lo), tex(&hi), tex(&pik(th)))),
        show("よって", format!("I = {}", tex(&value))),
    ];
    Ok(definite(f, lo, hi, value, steps))
}
