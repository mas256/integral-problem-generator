//! 技巧を3つ以上重ねる不定積分（Lv4・5）。置き換え・部分積分・部分分数・共役などを
//! 続けて使い、x の式へ戻す。系統は既存のものに属する。
use super::antiderivative::{cn, domain, scaled, with_c};
use super::{def, points, Def, ALL, POSITIVE};
use crate::expr::*;
use crate::model::*;

pub fn defs() -> Vec<Def> {
    vec![
        def("parts_with_substitution", "x_sine_over_cos_squared", || grid(&[("cos", vec![1, 0]), ("c", vec![1, 2, 4])]), || params(&[("cos", 1), ("c", 1)]), x_sine_over_cos_squared),
        def("root_substitution", "root_of_quotient", || grid(&[("a", vec![1, 2, 3, 4]), ("c", vec![1, 2])]), || params(&[("a", 1), ("c", 1)]), root_of_quotient),
        def("root_substitution", "root_over_square", || grid(&[("m", vec![1, 2, 3, 4, 9]), ("c", vec![1, 2])]), || params(&[("m", 1), ("c", 1)]), root_over_square),
        def("root_substitution", "root_conjugate", || grid(&[("a", vec![1, 2, 3]), ("c", vec![1, 2, 3])]), || params(&[("a", 1), ("c", 1)]), root_conjugate),
    ]
}

// ---------- helpers ----------

fn root(m: i128) -> Expr {
    sqrt(add(vec![powi(x(), 2), num(m)]))
}
/// ∫ g dv = result
fn done(g: &Expr, v: &str, big: &Expr) -> String {
    format!("{} = {}", indef_tex(g, v), with_c(big))
}

// ---------- trigonometric ----------

/// t = cos x (dt = -sin x dx) or t = sin x, for 1/(sin x·g(cos x)) and 1/(cos x·g(sin x)).
struct Swap {
    outer: Expr,
    inner: Expr,
    sign: i128,
}
fn swap(use_cos: bool) -> Swap {
    if use_cos {
        Swap { outer: cos(x()), inner: sin(x()), sign: 1 }
    } else {
        Swap { outer: sin(x()), inner: cos(x()), sign: -1 }
    }
}

// ---------- integration by parts with other techniques ----------

fn x_sine_over_cos_squared(p: &Params) -> Result<Built, String> {
    // x sin x/cos²x: (1/cos x)' ; x cos x/sin²x: (-1/sin x)'
    let (use_cos, c) = (p.i("cos") == 1, p.i("c"));
    let w = swap(use_cos);
    let sg = w.sign;
    let f = num(c) * x() * w.inner.clone() / powi(w.outer.clone(), 2);
    let first = num(sg * c) * x() / w.outer.clone();
    let rest = one() / w.outer.clone();
    let i = w.inner.clone();
    // ∫dx/outer = ±(1/2)log((1+inner)/(1-inner)); the outer sign cancels
    let half = nq(q(-c, 2));
    let raw = add(vec![first.clone(), half.clone() * ln_abs(one() + i.clone()), nq(q(c, 2)) * ln_abs(one() - i.clone())]);
    let fin = add(vec![first.clone(), nq(q(c, 2)) * ln((one() - i.clone()) / (one() + i.clone()))]);
    let (ot, it) = (tex(&w.outer), tex(&i));
    let minus = if sg < 0 { "-" } else { "" };
    let steps = vec![
        show(
            format!("$\\left({minus}\\frac{{1}}{{{ot}}}\\right)'=\\frac{{{it}}}{{{}}}$ を積分する側、$x$ を微分する側にして部分積分する", tex(&powi(w.outer.clone(), 2))),
            format!("{} = {} {} {}{}", indef_tex(&f, "x"), tex(&first), if sg > 0 { "-" } else { "+" }, cn(c), indef_tex(&rest, "x")),
        ),
        show(
            format!("残りの積分は、分母・分子に ${ot}$ を掛けて $t={it}$ とおき（$dt={minus}{ot}\\,dx$）、部分分数に分ける"),
            format!("{} = {minus}\\int \\frac{{1}}{{1-t^2}}\\,dt = {minus}\\frac{{1}}{{2}}\\int\\left(\\frac{{1}}{{1+t}}+\\frac{{1}}{{1-t}}\\right)dt", indef_tex(&rest, "x")),
        ),
        show(format!("積分して $t={it}$ を戻すと"), with_c(&raw)),
        say(format!("$1+{it}>0$、$1-{it}>0$ なので、log をまとめて絶対値を外せる。")),
    ];
    let o = w.outer.clone();
    Ok(indefinite(f, steps, raw, fin, &points(move |v| o.at('x', v).abs() > 0.1)))
}

// ---------- roots ----------

fn root_of_quotient(p: &Params) -> Result<Built, String> {
    let (a, c) = (p.i("a"), p.i("c"));
    let (s, r) = (sqrt(x()), sqrt(lin(1, a)));
    let f = num(c) * s.clone() / r.clone();
    let first = num(c) * s.clone() * r.clone();
    let raw = add(vec![first.clone(), nq(q(a * c, 2)) * ln((r.clone() - s.clone()) / (r.clone() + s.clone()))]);
    let fin = add(vec![first, num(-a * c) * ln(add(vec![s, r]))]);
    let lead = 2 * a * c;
    let whole = "\\frac{t^2}{(1-t^2)^2}";
    let k = nq(q(a * c, 2));
    let steps = vec![
        show(
            format!("$t=\\sqrt{{\\frac{{x}}{{x+{a}}}}}$ とおくと $x=\\frac{{{}t^2}}{{1-t^2}}$、$dx=\\frac{{{}t}}{{(1-t^2)^2}}dt$", cn(a), 2 * a),
            format!("{} = {lead}\\int {whole}\\,dt", indef_tex(&f, "x")),
        ),
        show("重複因数を含む部分分数に分ける", format!("{whole} = \\frac{{1}}{{4}}\\left\\{{\\frac{{1}}{{(1-t)^2}}+\\frac{{1}}{{(1+t)^2}}-\\frac{{1}}{{1-t}}-\\frac{{1}}{{1+t}}\\right\\}}")),
        show("$0<t<1$ に注意して積分する", format!("{lead}\\int {whole}\\,dt = {} + C", scaled(&k, "\\frac{2t}{1-t^2}+\\log\\frac{1-t}{1+t}"))),
        show(format!("$1-t^2=\\frac{{{a}}}{{x+{a}}}$ を使って $t$ を戻すと"), with_c(&raw)),
        say(format!("log の中の分母・分子に $\\sqrt{{x+{a}}}+\\sqrt{{x}}$ を掛けると、分子は ${a}$ になる。定数は $C$ に含める。")),
    ];
    let mut built = indefinite(f, steps, raw, fin, &points(POSITIVE)).statement(domain("x>0"));
    // x > 0, so √x √(x + a) is written as one root (the constructors split it)
    let split = format!("\\sqrt{{x}} \\sqrt{{{}}}", tex(&lin(1, a)));
    let joined = format!("\\sqrt{{x ({})}}", tex(&lin(1, a)));
    built.answer = built.answer.replace(&split, &joined);
    for math in built.steps.iter_mut().filter_map(|s| s.math.as_mut()) {
        *math = math.replace(&split, &joined);
    }
    Ok(built)
}

/// ∫ dx/√(x²+m) = log(x+√(x²+m)) + C by t = x + √(x²+m)
fn euler_step(m: i128) -> Step {
    let r = root(m);
    let rt = tex(&r);
    show(
        format!("$t=x+{rt}$ とおくと $\\frac{{dx}}{{{rt}}}=\\frac{{dt}}{{t}}$、$t>0$ なので"),
        done(&(one() / r.clone()), "x", &ln(add(vec![x(), r]))),
    )
}
/// ∫ √(x²+m)/x² dx = -√(x²+m)/x + ∫ dx/√(x²+m)
fn root_parts_step(m: i128) -> Step {
    let r = root(m);
    let rt = tex(&r);
    show(
        format!("$\\left(-\\frac{{1}}{{x}}\\right)'=\\frac{{1}}{{x^2}}$、$\\left({rt}\\right)'=\\frac{{x}}{{{rt}}}$ なので、部分積分すると"),
        format!("{} = {} + {}", indef_tex(&(r.clone() / powi(x(), 2)), "x"), tex(&(num(-1) * r.clone() / x())), indef_tex(&(one() / r), "x")),
    )
}

fn root_over_square(p: &Params) -> Result<Built, String> {
    let (m, c) = (p.i("m"), p.i("c"));
    let r = root(m);
    let f = num(c) * r.clone() / powi(x(), 2);
    let big = add(vec![num(c) * ln(add(vec![x(), r.clone()])), num(-c) * r / x()]);
    let steps = vec![root_parts_step(m), euler_step(m), show("よって", with_c(&big))];
    Ok(indefinite(f, steps, big.clone(), big, &points(ALL)))
}

fn root_conjugate(p: &Params) -> Result<Built, String> {
    let (a, c) = (p.i("a"), p.i("c"));
    let a2 = a * a;
    let r = root(a2);
    let rt = tex(&r);
    let f = num(c) / add(vec![r.clone(), num(a)]);
    let log = num(c) * ln(add(vec![x(), r.clone()]));
    let raw = add(vec![num(-c) * r.clone() / x(), log.clone(), num(a * c) / x()]);
    let fin = add(vec![log, num(-c) * x() / add(vec![r.clone(), num(a)])]);
    let steps = vec![
        show(
            format!("分母・分子に ${rt}-{a}$ を掛けると、分母は $(x^2+{a2})-{a2}=x^2$"),
            format!("{} = {}\\int \\frac{{{rt}}}{{x^2}}\\,dx - \\int \\frac{{{}}}{{x^2}}\\,dx", indef_tex(&f, "x"), cn(c), a * c),
        ),
        root_parts_step(a2),
        euler_step(a2),
        show("合わせると", with_c(&raw)),
        say(format!("$\\frac{{{rt}-{a}}}{{x}}=\\frac{{x}}{{{rt}+{a}}}$ とまとめると、$x=0$ でも成り立つ形になる。")),
    ];
    Ok(indefinite(f, steps, raw, fin, &points(ALL)))
}
