//! 根号・逆関数・指数関数の組：sine_substitution, tangent_substitution,
//! root_substitution, inverse_function_integral, exponential_hyperbolic.
use super::{def, points, Def, ALL};
use crate::expr::*;
use crate::model::*;

pub fn defs() -> Vec<Def> {
    vec![
        def("sine_substitution", "reciprocal_root", || grid(&[("a", vec![1, 2, 3]), ("th", vec![2, 3, 4]), ("c", vec![1, 2])]), || params(&[("a", 1), ("th", 2), ("c", 1)]), reciprocal_root),
        def("sine_substitution", "quarter_circle", || grid(&[("a", vec![1, 2, 3]), ("whole", vec![0, 1]), ("c", vec![1, 2])]), || params(&[("a", 2), ("whole", 0), ("c", 1)]), quarter_circle),
        def("sine_substitution", "partial_range", || grid(&[("a", vec![1, 2, 3]), ("th", vec![2, 3, 4])]), || params(&[("a", 2), ("th", 2)]), partial_range),
        def("sine_substitution", "complete_square_root", || grid(&[("p", vec![1, 2, 3]), ("r", vec![2, 4]), ("span", vec![0, 1, 2])]), || params(&[("p", 2), ("r", 2), ("span", 0)]), complete_square_root),
        def("sine_substitution", "x_squared_root", || grid(&[("a", vec![1, 2, 3]), ("c", vec![1, 2])]), || params(&[("a", 1), ("c", 1)]), x_squared_root),
        def("tangent_substitution", "basic", || grid(&[("lo", vec![-4, -3, -2, 0]), ("hi", vec![2, 3, 4]), ("c", vec![1, 2])]), || params(&[("lo", 0), ("hi", 3), ("c", 1)]), tan_basic),
        def("tangent_substitution", "scaled", || grid(&[("m", vec![2, 3, 4, 5]), ("th", vec![2, 3, 4])]), || params(&[("m", 3), ("th", 3)]), tan_scaled),
        def("tangent_substitution", "power_three_halves", || grid(&[("a", vec![1, 2]), ("th", vec![2, 3, 4])]), || params(&[("a", 1), ("th", 3)]), three_halves),
        def("tangent_substitution", "squared_denominator", || grid(&[("a", vec![1, 2]), ("th", vec![2, 3, 4])]), || params(&[("a", 1), ("th", 3)]), squared_denominator),
        def("root_substitution", "root_ratio_definite", || grid(&[("kind", vec![0, 1]), ("n", vec![1, 2, 3])]), || params(&[("kind", 0), ("n", 1)]), root_ratio),
        def("root_substitution", "linear_root_fraction", || grid(&[("k", vec![1, 2, 3]), ("c", vec![1, 2])]), || params(&[("k", 1), ("c", 1)]), linear_root_fraction),
        def("root_substitution", "exp_root_definite", || grid(&[("th", vec![2, 3, 4]), ("c", vec![1, 2])]), || params(&[("th", 3), ("c", 1)]), exp_root),
        def("root_substitution", "euler_definite", || grid(&[("pair", vec![0, 1, 2, 3])]), || params(&[("pair", 0)]), euler_definite),
        def("root_substitution", "root_square_definite", || grid(&[("pair", vec![0, 1, 2, 3])]), || params(&[("pair", 0)]), root_square_definite),
        def("root_substitution", "root_square_exponential", || grid(&[("pair", vec![4, 5, 6, 7])]), || params(&[("pair", 4)]), root_square_exponential),
        def("inverse_function_integral", "polynomial_inverse", || grid(&[("p", vec![1, 2, 3]), ("n", vec![1, 2])]), || params(&[("p", 1), ("n", 1)]), polynomial_inverse),
        def("inverse_function_integral", "sine_inverse", || grid(&[("th", vec![2, 3, 4])]), || params(&[("th", 2)]), sine_inverse),
        def("inverse_function_integral", "exp_product_inverse", || grid(&[("n", vec![1, 2])]), || params(&[("n", 1)]), exp_product_inverse),
        def("inverse_function_integral", "tangent_inverse", || grid(&[("th", vec![2, 3, 4])]), || params(&[("th", 3)]), tangent_inverse),
        def("inverse_function_integral", "exponential_inverse", || grid(&[("kind", vec![0, 1]), ("m", vec![2, 3])]), || params(&[("kind", 0), ("m", 2)]), exponential_inverse),
        def("exponential_hyperbolic", "square_sum", || grid(&[("s", vec![1, -1]), ("a", vec![1, 2])]), || params(&[("s", 1), ("a", 1)]), square_sum),
        def("exponential_hyperbolic", "reciprocal_sum_definite", || grid(&[("span", vec![0, 1, 2, 3]), ("c", vec![1, 2])]), || params(&[("span", 0), ("c", 1)]), reciprocal_sum),
        def("exponential_hyperbolic", "log_root_parts", || grid(&[("pair", vec![0, 1, 2, 3])]), || params(&[("pair", 0)]), log_root_parts),
    ]
}

fn th_tex(k: i128) -> String {
    tex(&pik(k))
}
fn sq(e: &Expr) -> Expr {
    powi(e.clone(), 2)
}
fn simp(e: Expr) -> Expr {
    tidy(&expand(&e))
}

// ---------- sine substitution ----------

fn reciprocal_root(p: &Params) -> Result<Built, String> {
    let (a, th, c) = (p.i("a"), p.i("th"), p.i("c"));
    let hi = simp(num(a) * sin(pik(th)));
    let f = num(c) / sqrt(add(vec![num(a * a), -powi(x(), 2)]));
    let value = num(c) * pik(th);
    let steps = vec![
        show(format!("$x={a}\\sin\\theta$ とおくと $dx={a}\\cos\\theta\\,d\\theta$、$\\theta$ は $0$ から ${}$ まで。この範囲で $\\cos\\theta>0$ なので $\\sqrt{{{}-x^2}}={a}\\cos\\theta$", th_tex(th), a * a).replace("x=1\\sin", "x=\\sin").replace("=1\\cos", "=\\cos"), format!("{} = {}\\int_0^{{{}}} d\\theta = {}", integral_tex(&f, &zero(), &hi, "x"), if c == 1 { String::new() } else { c.to_string() }, th_tex(th), tex(&value))),
    ];
    Ok(definite(f, zero(), hi, value, steps))
}

fn quarter_circle(p: &Params) -> Result<Built, String> {
    let (a, whole, c) = (p.i("a"), p.i("whole") == 1, p.i("c"));
    let f = num(c) * sqrt(add(vec![num(a * a), -powi(x(), 2)]));
    let lo = if whole { num(-a) } else { zero() };
    let value = simp(nq(q(c * a * a, if whole { 2 } else { 4 })) * pi());
    let shape = if whole { "半円" } else { "四分円" };
    let steps = vec![
        show(format!("$y=\\sqrt{{{}-x^2}}$ は半径 ${a}$ の円の上半分。積分区間から、求める値は{shape}の面積の ${c}$ 倍", a * a).replace(" ${1}$ 倍", ""), format!("{} = {}", integral_tex(&f, &lo, &num(a), "x"), tex(&value))),
    ];
    let mut out = definite(f, lo, num(a), value, steps);
    out.steps.insert(0, say(format!("$x={a}\\sin\\theta$ と置換しても計算できるが、図形の面積として読むのが早い。")));
    Ok(out)
}

fn partial_range(p: &Params) -> Result<Built, String> {
    let (a, th) = (p.i("a"), p.i("th"));
    let hi = simp(num(a) * sin(pik(th)));
    let f = sqrt(add(vec![num(a * a), -powi(x(), 2)]));
    let big = nq(q(a * a, 2)) * add(vec![t(), rat(1, 2) * sin(num(2) * t())]);
    let (bracket, value) = eval_bracket(&big, 't', &zero(), &pik(th));
    let _ = bracket;
    let steps = vec![
        show(format!("$x={a}\\sin\\theta$ とおくと $\\theta$ は $0$ から ${}$ まで", th_tex(th)), format!("{} = {}\\int_0^{{{}}} \\cos^2\\theta\\,d\\theta", integral_tex(&f, &zero(), &hi, "x"), a * a, th_tex(th))),
        show("半角の公式 $\\cos^2\\theta=\\frac{1+\\cos 2\\theta}{2}$ で次数を下げて積分する", format!("{}\\left[\\theta+\\frac{{1}}{{2}}\\sin 2\\theta\\right]_0^{{{}}} = {}", tex(&nq(q(a * a, 2))), th_tex(th), tex(&value))),
    ];
    Ok(definite(f, zero(), hi, value, steps))
}

fn complete_square_root(p: &Params) -> Result<Built, String> {
    let (pp, r, sp) = (p.i("p"), p.i("r"), p.i("span"));
    let h = r / 2;
    let (lo, hi, k) = match sp {
        0 => (pp - h, pp + h, 4),
        1 => (pp, pp + h, 2),
        _ => (pp - h, pp, 2),
    };
    let inner = add(vec![num(2 * pp) * x(), -powi(x(), 2), num(r * r - pp * pp)]);
    let f = recip(sqrt(inner.clone()));
    let value = pik(k);
    let steps = vec![
        show("根号の中を平方完成する", format!("{} = {}", tex(&inner), tex(&add(vec![num(r * r), -powi(lin(1, -pp), 2)])))),
        show(format!("$x-{pp}={r}\\sin\\theta$ とおくと $dx={r}\\cos\\theta\\,d\\theta$、$\\cos\\theta>0$ より根号は ${r}\\cos\\theta$ となり、$\\theta$ は ${}$ から ${}$ まで", th_tex(if sp == 1 { 0 } else { -2 }), th_tex(if sp == 2 { 0 } else { 2 })), format!("{} = \\int_{{{}}}^{{{}}} d\\theta = {}", integral_tex(&f, &num(lo), &num(hi), "x"), th_tex(if sp == 1 { 0 } else { -2 }), th_tex(if sp == 2 { 0 } else { 2 }), tex(&value))),
    ];
    Ok(definite(f, num(lo), num(hi), value, steps))
}

fn x_squared_root(p: &Params) -> Result<Built, String> {
    let (a, c) = (p.i("a"), p.i("c"));
    let f = num(c) * powi(x(), 2) * sqrt(add(vec![num(a * a), -powi(x(), 2)]));
    let value = simp(nq(q(c * a.pow(4), 16)) * pi());
    let steps = vec![
        show(
            format!("$x={}\\sin\\theta$ とおくと $dx={}\\cos\\theta\\,d\\theta$、$\\sqrt{{{}-x^2}}={}\\cos\\theta$（$\\cos\\theta\\ge 0$）、$\\theta$ は $0$ から $\\frac{{\\pi}}{{2}}$ まで", coef(&num(a)), coef(&num(a)), a * a, coef(&num(a))),
            format!("{} = {}\\int_0^{{\\frac{{\\pi}}{{2}}}} \\sin^2\\theta\\cos^2\\theta\\,d\\theta", integral_tex(&f, &zero(), &num(a), "x"), coef(&num(c * a.pow(4)))),
        ),
        show(
            "$\\sin^2\\theta\\cos^2\\theta=\\frac{1}{4}\\sin^2 2\\theta=\\frac{1-\\cos 4\\theta}{8}$ を使うと",
            format!("{}\\int_0^{{\\frac{{\\pi}}{{2}}}} \\frac{{1-\\cos 4\\theta}}{{8}}\\,d\\theta = {}\\left[\\frac{{\\theta}}{{8}}-\\frac{{\\sin 4\\theta}}{{32}}\\right]_0^{{\\frac{{\\pi}}{{2}}}} = {}\\cdot\\frac{{\\pi}}{{16}} = {}", coef(&num(c * a.pow(4))), coef(&num(c * a.pow(4))), c * a.pow(4), tex(&value)).replace("= 1\\cdot\\frac{\\pi}{16} = \\frac{\\pi}{16}", "= \\frac{\\pi}{16}"),
        ),
    ];
    Ok(definite(f, zero(), num(a), value, steps))
}

// ---------- tangent substitution ----------

fn tan_basic(p: &Params) -> Result<Built, String> {
    let (l, h, c) = (p.i("lo"), p.i("hi"), p.i("c"));
    let (lo, hi) = (simp(tan(pik(l))), simp(tan(pik(h))));
    let f = num(c) / add(vec![powi(x(), 2), one()]);
    let value = simp(num(c) * pik(h - l));
    let steps = vec![show(
        format!("$x=\\tan\\theta$ とおくと $dx=\\frac{{d\\theta}}{{\\cos^2\\theta}}$、$1+x^2=\\frac{{1}}{{\\cos^2\\theta}}$。$\\theta$ は ${}$ から ${}$ まで", th_tex(l), th_tex(h)),
        format!("{} = {}\\int_{{{}}}^{{{}}} d\\theta = {}", integral_tex(&f, &lo, &hi, "x"), if c == 1 { String::new() } else { c.to_string() }, th_tex(l), th_tex(h), tex(&value)),
    )];
    Ok(definite(f, lo, hi, value, steps))
}

fn tan_scaled(p: &Params) -> Result<Built, String> {
    let (m, th) = (p.i("m"), p.i("th"));
    let a = sqrt(num(m));
    let hi = simp(a.clone() * tan(pik(th)));
    let f = recip(add(vec![powi(x(), 2), num(m)]));
    let value = simp(pik(th) / a.clone());
    let steps = vec![show(
        format!("$x={}\\tan\\theta$ とおくと $\\theta$ は $0$ から ${}$ まで", tex(&a), th_tex(th)),
        format!("{} = \\frac{{1}}{{{}}}\\int_0^{{{}}} d\\theta = {}", integral_tex(&f, &zero(), &hi, "x"), tex(&a), th_tex(th), tex(&value)),
    )];
    Ok(definite(f, zero(), hi, value, steps))
}

fn three_halves(p: &Params) -> Result<Built, String> {
    let (a, th) = (p.i("a"), p.i("th"));
    let hi = simp(num(a) * tan(pik(th)));
    let f = pow(add(vec![powi(x(), 2), num(a * a)]), q(-3, 2));
    let value = simp(sin(pik(th)) / num(a * a));
    let steps = vec![show(
        format!("$x={a}\\tan\\theta$ とおくと $(x^2+{})^{{\\frac{{3}}{{2}}}}=\\frac{{{}}}{{\\cos^3\\theta}}$、$\\theta$ は $0$ から ${}$ まで", a * a, a * a * a, th_tex(th)),
        format!("{} = \\frac{{1}}{{{}}}\\int_0^{{{}}} \\cos\\theta\\,d\\theta = {}", integral_tex(&f, &zero(), &hi, "x"), a * a, th_tex(th), tex(&value)),
    )];
    Ok(definite(f, zero(), hi, value, steps))
}

fn squared_denominator(p: &Params) -> Result<Built, String> {
    let (a, th) = (p.i("a"), p.i("th"));
    let hi = simp(num(a) * tan(pik(th)));
    let f = recip(powi(add(vec![powi(x(), 2), num(a * a)]), 2));
    let big = nq(q(1, 2 * a * a * a)) * add(vec![t(), rat(1, 2) * sin(num(2) * t())]);
    let value = simp(big.subs('t', &pik(th)));
    let steps = vec![
        show(format!("$x={a}\\tan\\theta$ とおくと $dx=\\frac{{{a}}}{{\\cos^2\\theta}}d\\theta$、$(x^2+{})^2=\\frac{{{}}}{{\\cos^4\\theta}}$、$\\theta$ は $0$ から ${}$ まで", a * a, a.pow(4), th_tex(th)).replace("x=1\\tan", "x=\\tan").replace("\\frac{1}{\\cos^2\\theta}d\\theta", "\\frac{d\\theta}{\\cos^2\\theta}"), format!("{} = \\frac{{1}}{{{}}}\\int_0^{{{}}} \\cos^2\\theta\\,d\\theta", integral_tex(&f, &zero(), &hi, "x"), a * a * a, th_tex(th))),
        show("半角の公式 $\\cos^2\\theta=\\frac{1+\\cos 2\\theta}{2}$ で次数を下げて積分する", format!("{}\\left[\\theta+\\frac{{1}}{{2}}\\sin 2\\theta\\right]_0^{{{}}} = {}", tex(&nq(q(1, 2 * a * a * a))), th_tex(th), tex(&value))),
    ];
    Ok(definite(f, zero(), hi, value, steps))
}

// ---------- root substitution ----------

fn root_ratio(p: &Params) -> Result<Built, String> {
    let (kind, n) = (p.i("kind"), p.i("n"));
    let hi = num(n * n);
    let sx = sqrt(x());
    let (f, value, inner) = if kind == 0 {
        (sx.clone() / (one() + sx.clone()), simp(add(vec![num(n * n - 2 * n), num(2) * ln(num(1 + n))])), "2\\left(t-1+\\frac{1}{t+1}\\right)")
    } else {
        (recip(one() + sx.clone()), simp(add(vec![num(2 * n), num(-2) * ln(num(1 + n))])), "2\\left(1-\\frac{1}{t+1}\\right)")
    };
    let steps = vec![
        show(format!("$t=\\sqrt{{x}}$ とおくと $x=t^2$、$dx=2t\\,dt$、$t$ は $0$ から ${n}$ まで"), format!("{} = \\int_0^{{{n}}} {}\\,dt", integral_tex(&f, &zero(), &hi, "x"), inner)),
        show("積分して端点を代入する", format!("2\\left[{}\\right]_0^{{{n}}} = {}", if kind == 0 { "\\frac{t^2}{2}-t+\\log(t+1)" } else { "t-\\log(t+1)" }, tex(&value))),
    ];
    Ok(definite(f, zero(), hi, value, steps))
}

fn linear_root_fraction(p: &Params) -> Result<Built, String> {
    let (k, c) = (p.i("k"), p.i("c"));
    let b = k * k;
    let s = sqrt(lin(1, b));
    let f = num(c) / (x() * s.clone());
    let big = nq(q(c, k)) * ln_abs(add(vec![s.clone(), num(-k)]) / add(vec![s.clone(), num(k)]));
    let steps = vec![
        show(format!("$t=\\sqrt{{x+{b}}}$ とおくと $x=t^2-{b}$、$dx=2t\\,dt$"), format!("{} = \\int \\frac{{{}}}{{t^2-{b}}}\\,dt", indef_tex(&f, "x"), 2 * c)),
        show("部分分数に分ける", format!("\\frac{{{}}}{{t^2-{b}}} = {}", 2 * c, if c == k { format!("\\frac{{1}}{{t-{k}}}-\\frac{{1}}{{t+{k}}}") } else { format!("{}\\left(\\frac{{1}}{{t-{k}}}-\\frac{{1}}{{t+{k}}}\\right)", tex(&nq(q(c, k)))) })),
        show("積分して $t$ を戻すと", format!("{} + C", tex(&big))),
    ];
    let lo = -(b as f64);
    Ok(indefinite(f, steps, big.clone(), big, &points(|v| v > lo + 0.05 && v.abs() > 0.1)))
}

fn exp_root(p: &Params) -> Result<Built, String> {
    let (th, c) = (p.i("th"), p.i("c"));
    let tv = simp(tan(pik(th)));
    let hi = simp(ln(one() + sq(&tv)));
    let f = num(c) * sqrt(add(vec![exp(x()), num(-1)]));
    let value = simp(num(2 * c) * add(vec![tv.clone(), -pik(th)]));
    let steps = vec![
        show(format!("$t=\\sqrt{{e^x-1}}$ とおくと $x=\\log(1+t^2)$、$dx=\\frac{{2t}}{{1+t^2}}dt$、$t$ は $0$ から ${}$ まで", tex(&tv)), format!("{} = {}\\int_0^{{{}}} \\frac{{2t^2}}{{1+t^2}}\\,dt", integral_tex(&f, &zero(), &hi, "x"), if c == 1 { String::new() } else { c.to_string() }, tex(&tv))),
        show(
            "$\\frac{t^2}{1+t^2}=1-\\frac{1}{1+t^2}$ と分ける",
            format!("{}\\int_0^{{{}}} \\left(1-\\frac{{1}}{{1+t^2}}\\right)dt = {}\\left({} - \\int_0^{{{}}} \\frac{{dt}}{{1+t^2}}\\right)", coef(&num(2 * c)), tex(&tv), coef(&num(2 * c)), tex(&tv), tex(&tv)),
        ),
        show(
            format!("$t=\\tan\\theta$ とおくと $\\frac{{dt}}{{1+t^2}}=d\\theta$、$\\theta$ は $0$ から ${}$ まで", tex(&pik(th))),
            format!("\\int_0^{{{}}} \\frac{{dt}}{{1+t^2}} = {}", tex(&tv), tex(&pik(th))),
        ),
        show("よって", format!("{} = {}", integral_tex(&f, &zero(), &hi, "x"), tex(&value))),
    ];
    Ok(definite(f, zero(), hi, value, steps))
}

/// (a, b) with √(b²+a²) simple.
fn pair(code: i128) -> (Expr, Expr) {
    match code {
        0 => (one(), one()),
        1 => (num(3), num(4)),
        2 => (num(4), num(3)),
        3 => (one(), sqrt(num(3))),
        4 => (one(), rat(3, 4)),
        5 => (num(2), rat(3, 2)),
        6 => (one(), rat(4, 3)),
        _ => (num(3), num(4)),
    }
}

fn euler_definite(p: &Params) -> Result<Built, String> {
    let (a, b) = pair(p.i("pair"));
    let s = simp(sqrt(add(vec![sq(&b), sq(&a)])));
    let f = recip(sqrt(add(vec![powi(x(), 2), simp(sq(&a))])));
    let value = simp(ln(simp((b.clone() + s.clone()) / a.clone())));
    let steps = vec![
        show(format!("$t=x+\\sqrt{{x^2+{}}}$ とおくと $\\frac{{dt}}{{dx}}=\\frac{{t}}{{\\sqrt{{x^2+{}}}}}$", tex(&simp(sq(&a))), tex(&simp(sq(&a)))), format!("{} = \\int_{{{}}}^{{{}}} \\frac{{dt}}{{t}}", integral_tex(&f, &zero(), &b, "x"), tex(&a), tex(&simp(b.clone() + s.clone())))),
        show("$t>0$ なので", format!("\\left[\\log t\\right]_{{{}}}^{{{}}} = {}", tex(&a), tex(&simp(b.clone() + s.clone())), tex(&value))),
    ];
    Ok(definite(f, zero(), b, value, steps))
}

fn root_square_value(a: &Expr, b: &Expr) -> Expr {
    let s = simp(sqrt(add(vec![sq(b), sq(a)])));
    simp(rat(1, 2) * add(vec![b.clone() * s.clone(), sq(a) * ln(simp((b.clone() + s) / a.clone()))]))
}

fn root_square_definite(p: &Params) -> Result<Built, String> {
    let (a, b) = pair(p.i("pair"));
    let a2 = simp(sq(&a));
    let f = sqrt(add(vec![powi(x(), 2), a2.clone()]));
    let value = root_square_value(&a, &b);
    let (steps, claim) = root_square_steps(&a, &b, 'x');
    let _ = a2;
    Ok(definite(f, zero(), b, value, steps).claim(claim))
}

fn root_square_exponential(p: &Params) -> Result<Built, String> {
    let (a, b) = pair(p.i("pair"));
    let a2 = simp(sq(&a));
    let f = sqrt(add(vec![powi(x(), 2), a2.clone()]));
    let value = root_square_value(&a, &b);
    let u = simp(ln(simp((b.clone() + sqrt(add(vec![sq(&b), sq(&a)]))) / a.clone())));
    let steps = vec![
        show(format!("$x={}\\cdot\\frac{{e^u-e^{{-u}}}}{{2}}$ とおくと $\\sqrt{{x^2+{}}}={}\\cdot\\frac{{e^u+e^{{-u}}}}{{2}}$、$u$ は $0$ から ${}$ まで", tex(&a), tex(&a2), tex(&a), tex(&u)), format!("{} = {}\\int_0^{{{}}} \\left(\\frac{{e^u+e^{{-u}}}}{{2}}\\right)^2 du", integral_tex(&f, &zero(), &b, "x"), coef(&a2), tex(&u))),
        show("展開すると", format!("\\left(\\frac{{e^u+e^{{-u}}}}{{2}}\\right)^2 = \\frac{{e^{{2u}}+2+e^{{-2u}}}}{{4}}")),
        {
            let r = simp((b.clone() + sqrt(add(vec![sq(&b), sq(&a)]))) / a.clone());
            let inner = format!("\\frac{{{}-{}}}{{8}}+\\frac{{{}}}{{2}}", tex(&simp(r.clone() * r.clone())), tex(&simp(one() / (r.clone() * r.clone()))), tex(&u));
            let at_end = if a2 == one() { inner } else { format!("{}\\left({inner}\\right)", coef(&a2)) };
            show(
                format!("$e^{{{}}}={}$ を使って積分すると", tex(&u), tex(&r)),
                format!("{}\\left[\\frac{{e^{{2u}}-e^{{-2u}}}}{{8}}+\\frac{{u}}{{2}}\\right]_0^{{{}}} = {at_end} = {}", coef(&a2), tex(&u), tex(&value)),
            )
        },
    ];
    Ok(definite(f, zero(), b, value, steps))
}

// ---------- inverse functions ----------

fn inverse_problem(f_tex: &str, f: Expr, dom: (Expr, Expr), a: Expr, b: Expr, ta: Expr, tb: Expr, value: Expr, mid: Vec<Step>) -> Built {
    let statement = format!("${f_tex}$ の逆関数を $f^{{-1}}(x)$ とする。$\\int_{{{}}}^{{{}}} f^{{-1}}(x)\\,dx$ を求めよ。", tex(&a), tex(&b));
    let inv = Expr::Inv { f: Box::new(f.subs('x', &t())), v: 't', lo: Box::new(dom.0), hi: Box::new(dom.1), arg: Box::new(x()) };
    let mut steps = vec![show(
        format!("$x=f(t)$ と置換する。$x$ が ${}$ から ${}$ まで動くとき $t$ は ${}$ から ${}$ まで", tex(&a), tex(&b), tex(&ta), tex(&tb)),
        format!("\\int_{{{}}}^{{{}}} f^{{-1}}(x)\\,dx = \\int_{{{}}}^{{{}}} t f'(t)\\,dt = \\left[t f(t)\\right]_{{{}}}^{{{}}} - \\int_{{{}}}^{{{}}} f(t)\\,dt", tex(&a), tex(&b), tex(&ta), tex(&tb), tex(&ta), tex(&tb), tex(&ta), tex(&tb)),
    )];
    steps.extend(mid);
    steps.push(show("よって", tex(&tidy(&value))));
    let mut out = valued(statement, value.clone(), steps).claim(Claim::Val { expr: integral(inv, 'x', a.clone(), b.clone()), value });
    out.display = None;
    out.count(&f).count(&a).count(&b)
}

fn polynomial_inverse(p: &Params) -> Result<Built, String> {
    let (pp, n) = (p.i("p"), p.i("n"));
    let f = poly(&[(qi(1), 3), (qi(pp), 1)]);
    let fn_ = n * n * n + pp * n;
    let area = q(n.pow(4), 4) + q(pp * n * n, 2);
    let value = nq(qi(n * fn_) - area);
    let mid = vec![show("右辺を計算する", format!("{}\\cdot {} - {}", n, fn_, tex(&nq(area))))];
    Ok(inverse_problem(&format!("f(x)={}", tex(&f)), f, (num(-1), num(n + 1)), zero(), num(fn_), zero(), num(n), value, mid))
}

fn sine_inverse(p: &Params) -> Result<Built, String> {
    let th = p.i("th");
    let b = simp(sin(pik(th)));
    let value = simp(add(vec![b.clone() * pik(th), cos(pik(th)), num(-1)]));
    let mid = vec![show("右辺を計算する", format!("{}\\cdot {} - \\left[-\\cos t\\right]_0^{{{}}}", tex(&b), th_tex(th), th_tex(th)))];
    let f_tex = "f(x)=\\sin x\\ \\left(-\\frac{\\pi}{2}\\le x\\le\\frac{\\pi}{2}\\right)";
    Ok(inverse_problem(f_tex, sin(x()), (pik(-6), pik(6)), zero(), b, zero(), pik(th), value, mid))
}

fn exp_product_inverse(p: &Params) -> Result<Built, String> {
    let n = p.i("n");
    let f = x() * exp(x());
    let b = simp(num(n) * exp(num(n)));
    let value = simp(add(vec![num(n * n - n + 1) * exp(num(n)), num(-1)]));
    let mid = vec![show("$\\int t e^t\\,dt=(t-1)e^t$ を使う", format!("{}\\cdot {} - \\left[(t-1)e^t\\right]_0^{{{n}}}", n, tex(&b)))];
    Ok(inverse_problem("f(x)=xe^x\\ (x\\ge 0)", f, (zero(), num(n + 1)), zero(), b, zero(), num(n), value, mid))
}

fn tangent_inverse(p: &Params) -> Result<Built, String> {
    let th = p.i("th");
    let b = simp(tan(pik(th)));
    let value = simp(add(vec![b.clone() * pik(th), ln(cos(pik(th)))]));
    let mid = vec![show("$\\int \\tan t\\,dt=-\\log|\\cos t|$ を使う", format!("{}\\cdot {} - \\left[-\\log\\cos t\\right]_0^{{{}}}", tex(&b), th_tex(th), th_tex(th)))];
    let f_tex = "f(x)=\\tan x\\ \\left(-\\frac{\\pi}{2}< x<\\frac{\\pi}{2}\\right)";
    Ok(inverse_problem(f_tex, tan(x()), (pik(-5), pik(5)), zero(), b, zero(), pik(th), value, mid))
}

fn exponential_inverse(p: &Params) -> Result<Built, String> {
    let (kind, m) = (p.i("kind"), p.i("m"));
    let l = ln(num(m));
    let sinh_v = q(m * m - 1, 2 * m);
    let cosh_v = q(m * m + 1, 2 * m);
    if kind == 0 {
        let f = rat(1, 2) * add(vec![exp(x()), -exp(-x())]);
        let value = simp(add(vec![nq(sinh_v) * l.clone(), nq(-(cosh_v - qi(1)))]));
        let mid = vec![show("右辺を計算する", format!("{}\\cdot {} - \\left[\\frac{{e^t+e^{{-t}}}}{{2}}\\right]_0^{{{}}}", tex(&nq(sinh_v)), tex(&l), tex(&l)))];
        Ok(inverse_problem("f(x)=\\frac{e^x-e^{-x}}{2}", f, (num(-3), num(3)), zero(), nq(sinh_v), zero(), l, value, mid))
    } else {
        let f = rat(1, 2) * add(vec![exp(x()), exp(-x())]);
        let value = simp(add(vec![nq(cosh_v) * l.clone(), nq(-sinh_v)]));
        let mid = vec![show("右辺を計算する", format!("{}\\cdot {} - 1\\cdot 0 - \\left[\\frac{{e^t-e^{{-t}}}}{{2}}\\right]_0^{{{}}}", tex(&nq(cosh_v)), tex(&l), tex(&l)))];
        Ok(inverse_problem("f(x)=\\frac{e^x+e^{-x}}{2}\\ (x\\ge 0)", f, (zero(), num(3)), one(), nq(cosh_v), zero(), l, value, mid))
    }
}

// ---------- exponential forms ----------

fn square_sum(p: &Params) -> Result<Built, String> {
    let (s, a) = (p.i("s"), p.i("a"));
    let ax = num(a) * x();
    let inner = rat(1, 2) * add(vec![exp(ax.clone()), num(s) * exp(-ax.clone())]);
    let f = powi(inner, 2);
    let expanded = rat(1, 4) * add(vec![exp(num(2 * a) * x()), num(2 * s), exp(num(-2 * a) * x())]);
    let big = add(vec![nq(q(1, 8 * a)) * add(vec![exp(num(2 * a) * x()), -exp(num(-2 * a) * x())]), nq(q(s, 2)) * x()]);
    let sign = if s > 0 { "+" } else { "-" };
    let ex = if a == 1 { "x".to_string() } else { format!("{a}x") };
    let shown = format!("\\left(\\frac{{e^{{{ex}}}{sign}e^{{-{ex}}}}}{{2}}\\right)^{{2}}");
    let steps = vec![
        show("展開する", format!("{} = {}", shown, tex(&expanded))),
        show("項ごとに積分すると", format!("{} + C", tex(&big))),
    ];
    Ok(indefinite(f, steps, big.clone(), big, &points(ALL)).shown(&shown))
}

fn reciprocal_sum(p: &Params) -> Result<Built, String> {
    let (sp, c) = (p.i("span"), p.i("c"));
    // (lower θ, upper θ) of u = e^x = tan θ
    let (tl, tu) = match sp {
        0 => (3, 4),
        1 => (2, 3),
        2 => (2, 4),
        _ => (3, 5),
    };
    let lo = simp(ln(simp(tan(pik(tl)))));
    let hi = simp(ln(simp(tan(pik(tu)))));
    let f = num(2 * c) / add(vec![exp(x()), exp(-x())]);
    let value = simp(num(2 * c) * pik(tu - tl));
    let steps = vec![
        show("分母と分子に $e^x$ を掛ける", format!("{} = \\frac{{{}e^x}}{{e^{{2x}}+1}}", tex(&f), 2 * c)),
        show("$u=e^x$ とおくと $du=e^x\\,dx$", format!("{} = {}\\int_{{{}}}^{{{}}} \\frac{{1}}{{u^2+1}}\\,du", integral_tex(&f, &lo, &hi, "x"), 2 * c, tex(&simp(tan(pik(tl)))), tex(&simp(tan(pik(tu)))))),
        show(format!("$u=\\tan\\theta$ とおくと $\\frac{{du}}{{u^2+1}}=d\\theta$、$\\theta$ は ${}$ から ${}$ まで", th_tex(tl), th_tex(tu)), format!("{} = {}\\int_{{{}}}^{{{}}} d\\theta = {}", integral_tex(&f, &lo, &hi, "x"), 2 * c, th_tex(tl), th_tex(tu), tex(&value))),
    ];
    let shown = if c == 1 { "\\frac{2}{e^{x}+e^{-x}}".to_string() } else { format!("\\frac{{{}}}{{e^{{x}}+e^{{-x}}}}", 2 * c) };
    Ok(definite(f, lo, hi, value, steps).shown(&shown))
}

fn log_root_parts(p: &Params) -> Result<Built, String> {
    let b = match p.i("pair") {
        0 => one(),
        1 => rat(3, 4),
        2 => sqrt(num(3)),
        _ => rat(4, 3),
    };
    let s = simp(sqrt(add(vec![sq(&b), one()])));
    let f = ln(add(vec![x(), sqrt(add(vec![powi(x(), 2), one()]))]));
    let value = simp(add(vec![b.clone() * ln(simp(b.clone() + s.clone())), -s.clone(), one()]));
    let steps = vec![
        show("$(\\log(x+\\sqrt{x^2+1}))'=\\frac{1}{\\sqrt{x^2+1}}$ に注意して部分積分する", format!("{} = \\left[x\\log(x+\\sqrt{{x^2+1}})\\right]_0^{{{}}} - \\int_0^{{{}}} \\frac{{x}}{{\\sqrt{{x^2+1}}}}\\,dx", integral_tex(&f, &zero(), &b, "x"), tex(&b), tex(&b))),
        show("後ろの積分は $\\left(\\sqrt{x^2+1}\\right)'=\\frac{x}{\\sqrt{x^2+1}}$ から", format!("\\int_0^{{{}}} \\frac{{x}}{{\\sqrt{{x^2+1}}}}\\,dx = \\left[\\sqrt{{x^2+1}}\\right]_0^{{{}}} = {}", tex(&b), tex(&b), tex(&simp(s.clone() - one())))),
        show("合わせると", tex(&value)),
    ];
    Ok(definite(f, zero(), b, value, steps))
}
