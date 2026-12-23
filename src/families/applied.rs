//! 応用：motion, area_between, volume_rotation, volume_shell, mean_centroid, curve_length.
use super::{def, Def};
use crate::expr::*;
use crate::model::*;

pub fn defs() -> Vec<Def> {
    vec![
        def("motion", "displacement", || grid(&[("al", vec![1, 2]), ("d", vec![1, 2]), ("ext", vec![1, 2])]), || params(&[("al", 1), ("d", 1), ("ext", 1)]), displacement),
        def("motion", "distance", || grid(&[("al", vec![1, 2]), ("d", vec![1, 2]), ("ext", vec![1, 2])]), || params(&[("al", 1), ("d", 1), ("ext", 1)]), distance),
        def("motion", "plane_distance", || grid(&[("k", vec![1, 2]), ("tt", vec![1, 2])]), || params(&[("k", 1), ("tt", 1)]), plane_distance),
        def("motion", "acceleration_position", || grid(&[("cos", vec![0, 1]), ("tt", vec![6, 12, 24])]), || params(&[("cos", 0), ("tt", 12)]), acceleration_position),
        def("area_between", "parabola_line", || grid(&[("roots", vec![0, 1, 2, 3, 4]), ("a", vec![1, 2])]), || params(&[("roots", 0), ("a", 1)]), parabola_line),
        def("area_between", "integrate_in_y", || grid(&[("k", vec![1, 2, 3])]), || params(&[("k", 1)]), integrate_in_y),
        def("area_between", "exp_curve", || grid(&[("c", vec![1, 2]), ("k", vec![1, 2])]), || params(&[("c", 1), ("k", 1)]), exp_curve),
        def("area_between", "trig_curves", || grid(&[("a", vec![1, 2]), ("k", vec![1, 2])]), || params(&[("a", 1), ("k", 1)]), trig_curves),
        def("area_between", "tangent_area", || grid(&[("curve", vec![0, 1]), ("k", vec![1, 2])]), || params(&[("curve", 0), ("k", 1)]), tangent_area),
        def("area_between", "parametric_area", || grid(&[("r", vec![1, 2, 3])]), || params(&[("r", 1)]), parametric_area),
        def("volume_rotation", "cross_section", || grid(&[("shape", vec![0, 1]), ("f", vec![0, 1])]), || params(&[("shape", 0), ("f", 0)]), cross_section),
        def("volume_rotation", "polynomial_x", || grid(&[("a", vec![1, 2, 3]), ("c", vec![1, 2])]), || params(&[("a", 2), ("c", 1)]), polynomial_x),
        def("volume_rotation", "exp_x", || grid(&[("k", vec![1, -1]), ("b", vec![1, 2])]), || params(&[("k", 1), ("b", 1)]), exp_x),
        def("volume_rotation", "trig_x", || grid(&[("cos", vec![0, 1]), ("half", vec![0, 1]), ("a", vec![1, 2])]), || params(&[("cos", 0), ("half", 0), ("a", 1)]), trig_x),
        def("volume_rotation", "log_x", || grid(&[("b", vec![1, 2])]), || params(&[("b", 1)]), log_x),
        def("volume_rotation", "exp_sin_x", || grid(&[("s", vec![-1, 1]), ("cos", vec![0, 1])]), || params(&[("s", -1), ("cos", 0)]), exp_sin_x),
        def("volume_rotation", "overlap", || grid(&[("c", vec![0, 1, 2]), ("cos", vec![0, 1])]), || params(&[("c", 0), ("cos", 0)]), overlap),
        def("volume_shell", "shell_exp", || grid(&[("k", vec![1, 2]), ("b", vec![1, 2])]), || params(&[("k", 1), ("b", 1)]), shell_exp),
        def("volume_shell", "shell_sine", || grid(&[("kind", vec![0, 1, 2]), ("a", vec![1, 2])]), || params(&[("kind", 0), ("a", 1)]), shell_sine),
        def("volume_shell", "log_curve", || grid(&[("k", vec![1, 2])]), || params(&[("k", 1)]), log_curve),
        def("mean_centroid", "mean_value", || grid(&[("f", vec![0, 1, 2, 3])]), || params(&[("f", 0)]), mean_value),
        def("mean_centroid", "pappus_torus", || grid(&[("pair", vec![0, 1, 2, 3])]), || params(&[("pair", 0)]), pappus_torus),
        def("mean_centroid", "centroid_semicircle", || grid(&[("r", vec![1, 2, 3])]), || params(&[("r", 1)]), centroid_semicircle),
        def("curve_length", "catenary", || grid(&[("b", vec![1, 2]), ("sym", vec![0, 1])]), || params(&[("b", 1), ("sym", 0)]), catenary),
        def("curve_length", "cycloid", || grid(&[("r", vec![1, 2, 3]), ("half", vec![0, 1])]), || params(&[("r", 1), ("half", 0)]), cycloid),
        def("curve_length", "astroid", || grid(&[("a", vec![1, 2, 3]), ("quarter", vec![0, 1])]), || params(&[("a", 1), ("quarter", 0)]), astroid),
        def("curve_length", "parabola", || grid(&[("b", vec![0, 2, 3]), ("c", vec![0, 1])]), || params(&[("b", 0), ("c", 0)]), parabola),
        def("curve_length", "surface_sphere", || grid(&[("r", vec![2, 3]), ("span", vec![0, 1, 2])]).into_iter().filter(|p| !(p.i("r") == 2 && p.i("span") == 2)).collect(), || params(&[("r", 2), ("span", 0)]), surface_sphere),
        def("curve_length", "surface_cubic", || grid(&[("kind", vec![0, 1, 2])]), || params(&[("kind", 0)]), surface_cubic),
    ]
}

fn simp(e: Expr) -> Expr {
    tidy(&expand(&e))
}
fn app(statement: String, value: Expr, steps: Vec<Step>, expr: Expr) -> Built {
    valued(statement, value.clone(), steps).claim(Claim::Val { expr, value })
}
fn pre(c: i128) -> String {
    if c == 1 {
        String::new()
    } else {
        c.to_string()
    }
}
fn tv(v: &Expr) -> String {
    tex(v)
}

// ---------- motion ----------

fn velocity(al: i128, d: i128) -> Expr {
    let be = al + d;
    poly_in(t(), &[(qi(1), 2), (qi(-(al + be)), 1), (qi(al * be), 0)])
}

fn displacement(p: &Params) -> Result<Built, String> {
    let (al, d, ext) = (p.i("al"), p.i("d"), p.i("ext"));
    let big_t = al + d + ext;
    let v = velocity(al, d);
    let big = integrate_poly(&v, 't');
    let (bracket, value) = eval_bracket(&big, 't', &zero(), &num(big_t));
    let statement = format!("数直線上を動く点 P の時刻 $t$ における速度が $v(t)={}$ であるとき、$t=0$ から $t={big_t}$ までの P の位置の変化量を求めよ。", tex(&v));
    let steps = vec![
        say("位置の変化量は速度の定積分で、符号のついたまま積分する。"),
        show("計算すると", format!("\\int_0^{{{big_t}}} v(t)\\,dt = {} = {}", bracket, tex(&value))),
    ];
    Ok(app(statement, value, steps, integral(v, 't', zero(), num(big_t))))
}

fn distance(p: &Params) -> Result<Built, String> {
    let (al, d, ext) = (p.i("al"), p.i("d"), p.i("ext"));
    let be = al + d;
    let big_t = be + ext;
    let v = velocity(al, d);
    let big = integrate_poly(&v, 't');
    let at = |s: i128| big.subs('t', &num(s));
    let value = simp(add(vec![at(al) - at(0), -(at(be) - at(al)), at(big_t) - at(be)]));
    let statement = format!("数直線上を動く点 P の時刻 $t$ における速度が $v(t)={}$ であるとき、$t=0$ から $t={big_t}$ までに P が動いた道のりを求めよ。", tex(&v));
    let vt = tex(&v);
    let steps = vec![
        show(format!("道のりは $|v(t)|$ の積分。$v(t)=(t-{al})(t-{be})$ は ${al}<t<{be}$ で負"), format!("\\int_0^{{{big_t}}} |v(t)|\\,dt = \\int_0^{{{al}}} v(t)\\,dt - \\int_{{{al}}}^{{{be}}} v(t)\\,dt + \\int_{{{be}}}^{{{big_t}}} v(t)\\,dt")),
        show("それぞれの区間で積分する", format!("\\int_0^{{{al}}} ({vt})\\,dt = {},\\quad \\int_{{{al}}}^{{{be}}} ({vt})\\,dt = {},\\quad \\int_{{{be}}}^{{{big_t}}} ({vt})\\,dt = {}", tex(&simp(at(al) - at(0))), tex(&simp(at(be) - at(al))), tex(&simp(at(big_t) - at(be))))),
        show("符号に注意して足すと", tex(&value)),
    ];
    Ok(app(statement, value, steps, integral(abs(v), 't', zero(), num(big_t))))
}

fn plane_distance(p: &Params) -> Result<Built, String> {
    let (k, tt) = (p.i("k"), p.i("tt"));
    let ekt = exp(num(k) * t());
    let (xs, ys) = (ekt.clone() * cos(t()), ekt.clone() * sin(t()));
    let speed = sqrt(add(vec![powi(xs.deriv('t'), 2), powi(ys.deriv('t'), 2)]));
    let value = simp(sqrt(num(k * k + 1)) * nq(q(1, k)) * add(vec![exp(num(k * tt)), num(-1)]));
    let ek = if k == 1 { "e^t".to_string() } else { format!("e^{{{k}t}}") };
    let statement = format!("座標平面上を動く点 P の時刻 $t$ における座標が $x={ek}\\cos t,\\ y={ek}\\sin t$ であるとき、$0\\le t\\le {tt}$ で P が動く道のりを求めよ。");
    let kt = pre(k);
    let steps = vec![
        show("速度の成分は", format!("\\frac{{dx}}{{dt}} = {ek}({kt}\\cos t-\\sin t),\\quad \\frac{{dy}}{{dt}} = {ek}({kt}\\sin t+\\cos t)")),
        show("2乗して足すと $\\sin t\\cos t$ の項が消え、速さは", format!("\\sqrt{{\\left(\\frac{{dx}}{{dt}}\\right)^2+\\left(\\frac{{dy}}{{dt}}\\right)^2}} = {}{ek}", tex(&sqrt(num(k * k + 1))))),
        show("積分すると", format!("\\int_0^{{{tt}}} {}{ek}\\,dt = {}\\left[{ek}\\right]_0^{{{tt}}} = {}", tex(&sqrt(num(k * k + 1))), tex(&(sqrt(num(k * k + 1)) * rat(1, k))), tex(&value))),
    ];
    Ok(app(statement, value, steps, integral(speed, 't', zero(), num(tt))))
}

fn acceleration_position(p: &Params) -> Result<Built, String> {
    let (c, tt) = (p.i("cos") == 1, p.i("tt"));
    let big_t = pik(tt);
    let (a, v, xpos, name) = if c { (cos(t()), sin(t()), add(vec![one(), -cos(t())]), "\\cos t") } else { (sin(t()), add(vec![one(), -cos(t())]), add(vec![t(), -sin(t())]), "\\sin t") };
    let value = simp(xpos.subs('t', &big_t));
    let statement = format!("数直線上を動く点 P の時刻 $t$ における加速度が $a(t)={name}$ で、$t=0$ のとき速度も位置も 0 である。$t={}$ における P の位置を求めよ。", tv(&big_t));
    let steps = vec![
        show("速度は加速度を 0 から $t$ まで積分したもの", format!("v(t) = \\int_0^t a(s)\\,ds = {}", tex(&v))),
        show("位置は速度を 0 から $t$ まで積分したもの", format!("x(t) = \\int_0^t v(s)\\,ds = {}", tex(&xpos))),
        show(format!("$t={}$ を代入すると", tv(&big_t)), tex(&value)),
    ];
    let alt = vec![
        show("$x(T)=\\int_0^T v(t)\\,dt$ を部分積分すると、$v(0)=0$ から", "x(T) = \\left[(t-T)v(t)\\right]_0^T - \\int_0^T (t-T)a(t)\\,dt = \\int_0^T (T-t)a(t)\\,dt".to_string()),
        show(format!("$T={}$ として計算すると", tv(&big_t)), format!("\\int_0^{{{}}} \\left({} - t\\right){name}\\,dt = {}", tv(&big_t), tv(&big_t), tex(&value))),
    ];
    let expr = integral((big_t.clone() - t()) * a, 't', zero(), big_t);
    Ok(app(statement, value, steps, expr).alt(alt))
}

// ---------- areas ----------

fn parabola_line(p: &Params) -> Result<Built, String> {
    let (code, a) = (p.i("roots"), p.i("a"));
    let (r1, r2) = [(-1, 2), (-2, 1), (0, 3), (-1, 3), (1, 3)][code as usize];
    let parab = num(a) * powi(x(), 2);
    let line = poly(&[(qi(a * (r1 + r2)), 1), (qi(-a * r1 * r2), 0)]);
    let value = nq(q(a * (r2 - r1).pow(3), 6));
    let statement = format!("放物線 $y={}$ と直線 $y={}$ で囲まれた部分の面積を求めよ。", tex(&parab), tex(&line));
    let steps = vec![
        show("交点の $x$ 座標を求める", format!("{} = {} \\iff x = {r1},\\ {r2}", tex(&parab), tex(&line))),
        show("直線が上にあるので", format!("\\int_{{{r1}}}^{{{r2}}} \\left({}\\right)dx = {}\\int_{{{r1}}}^{{{r2}}} (x{})(x{})\\,dx", tex(&simp(line.clone() - parab.clone())), if a == 1 { "-".to_string() } else { format!("-{a}") }, sg(-r1), sg(-r2))),
        show("$\\int_\\alpha^\\beta (x-\\alpha)(x-\\beta)\\,dx=-\\frac{(\\beta-\\alpha)^3}{6}$ を使うと", tex(&value)),
    ];
    Ok(app(statement, value, steps, integral(line - parab, 'x', num(r1), num(r2))))
}
fn sg(v: i128) -> String {
    if v < 0 {
        format!("-{}", -v)
    } else if v == 0 {
        String::new()
    } else {
        format!("+{v}")
    }
}

fn integrate_in_y(p: &Params) -> Result<Built, String> {
    let k = p.i("k");
    let value = simp(add(vec![exp(num(k)), num(-1)]));
    let statement = format!("曲線 $y=\\log x$、$y$ 軸、直線 $y=0$、直線 $y={k}$ で囲まれた部分の面積を求めよ。");
    let steps = vec![
        show("$x=e^y$ と表して $y$ で積分する", format!("\\int_0^{{{k}}} e^y\\,dy = {}", tex(&value))),
    ];
    let ek = tex(&exp(num(k)));
    let alt = vec![
        show(format!("$x$ で積分すると、長方形 $0\\le x\\le {ek},\\ 0\\le y\\le {k}$ から曲線の下の部分を除いたもの"), format!("{k}\\cdot {ek} - \\int_1^{{{ek}}} \\log x\\,dx").replace("1\\cdot ", "")),
        show("$\\int\\log x\\,dx=x\\log x-x$ から", tex(&value)),
    ];
    Ok(app(statement, value, steps, integral(exp(t()), 't', zero(), num(k))).alt(alt))
}

fn exp_curve(p: &Params) -> Result<Built, String> {
    let (c, k) = (p.i("c"), p.i("k"));
    let ub = nq(q(k, c));
    let curve = exp(num(c) * x());
    let top = exp(num(k));
    let value = simp(add(vec![ub.clone() * top.clone(), nq(q(-1, c)) * add(vec![top.clone(), num(-1)])]));
    let statement = format!("曲線 $y={}$、直線 $y={}$、$y$ 軸で囲まれた部分の面積を求めよ。", tex(&curve), tex(&top));
    let steps = vec![
        show("交点は", format!("x = {}", tex(&ub))),
        show("直線が上にあるので", format!("\\int_0^{{{}}} \\left({} - {}\\right)dx = {}", tex(&ub), tex(&top), tex(&curve), tex(&value))),
    ];
    Ok(app(statement, value, steps, integral(top - curve, 'x', zero(), ub)))
}

fn trig_curves(p: &Params) -> Result<Built, String> {
    let (a, k) = (p.i("a"), p.i("k"));
    let kx = num(k) * x();
    let (s, c) = (num(a) * sin(kx.clone()), num(a) * cos(kx));
    let (lo, hi) = (simp(pik(3) / num(k)), simp(pik(15) / num(k)));
    let value = simp(num(2 * a) * sqrt(num(2)) / num(k));
    let statement = format!("${}\\le x\\le {}$ において、2 曲線 $y={}$、$y={}$ で囲まれた部分の面積を求めよ。", tv(&lo), tv(&hi), tex(&s), tex(&c));
    let steps = vec![
        say("この区間の両端が交点で、間では $\\sin$ の方が上にある。"),
        show("計算すると", {
            let big = nq(q(-1, k)) * (s.clone() + c.clone());
            format!("\\int_{{{}}}^{{{}}} \\left({} - {}\\right)dx = {} = {}", tv(&lo), tv(&hi), tex(&s), tex(&c), eval_bracket(&big, 'x', &lo, &hi).0, tex(&value))
        }),
    ];
    Ok(app(statement, value, steps, integral(s - c, 'x', lo, hi)))
}

fn tangent_area(p: &Params) -> Result<Built, String> {
    let (curve, k) = (p.i("curve"), p.i("k"));
    let value = simp(nq(q(1, k)) * add(vec![rat(1, 2) * e(), num(-1)]));
    let kx = if k == 1 { "x".to_string() } else { format!("{k}x") };
    if curve == 0 {
        let statement = format!("曲線 $y=\\log {kx}$ に原点から引いた接線と、この曲線および $x$ 軸で囲まれた部分の面積を求めよ。");
        let tp = simp(e() / num(k));
        let steps = vec![
            show("接点を $(s,\\log ks)$ とすると、接線が原点を通る条件から $\\log ks=1$", format!("s = {},\\quad y = \\frac{{{kx}}}{{e}}", tex(&tp))),
            show("三角形の面積から曲線の下の部分を引く", format!("\\frac{{1}}{{2}}\\cdot {}\\cdot 1 - \\int_{{{}}}^{{{}}} \\log {kx}\\,dx = {} - \\left[x\\log {kx}-x\\right]_{{{}}}^{{{}}} = {}", tex(&tp), tex(&nq(q(1, k))), tex(&tp), tex(&simp(rat(1, 2) * tp.clone())), tex(&nq(q(1, k))), tex(&tp), tex(&value)).replace("ks", &if k == 1 { "s".to_string() } else { format!("{k}s") })),
        ];
        let mut steps = steps;
        steps[0].text = steps[0].text.replace("ks", &format!("{k}s"));
        if k == 1 {
            steps[0].text = "接点を $(s,\\log s)$ とすると、接線が原点を通る条件から $\\log s=1$".into();
        }
        let expr = integral(num(k) * x() / e(), 'x', zero(), tp.clone()) - integral(ln(num(k) * x()), 'x', nq(q(1, k)), tp);
        Ok(app(statement, value, steps, expr))
    } else {
        let statement = format!("曲線 $y=e^{{{kx}}}$ に原点から引いた接線と、この曲線および $y$ 軸で囲まれた部分の面積を求めよ。");
        let tp = nq(q(1, k));
        let steps = vec![
            show("接点を $(s,e^{ks})$ とすると、接線が原点を通る条件から $ks=1$".replace("ks", &if k == 1 { "s".to_string() } else { format!("{k}s") }), format!("s = {},\\quad y = {}x", tex(&tp), tex(&simp(num(k) * e())))),
            show("曲線と接線の間を積分する", format!("\\int_0^{{{}}} \\left(e^{{{kx}}} - {}x\\right)dx = {} = {}", tex(&tp), tex(&simp(num(k) * e())), format!("\\left[{}-{}x^2\\right]_0^{{{}}}", tex(&(nq(q(1, k)) * exp(num(k) * x()))), tex(&(rat(k, 2) * e())), tex(&tp)), tex(&value))),
        ];
        let expr = integral(exp(num(k) * x()) - num(k) * e() * x(), 'x', zero(), tp);
        Ok(app(statement, value, steps, expr))
    }
}

fn parametric_area(p: &Params) -> Result<Built, String> {
    let r = p.i("r");
    let value = simp(num(3 * r * r) * pi());
    let rr = pre(r);
    let statement = format!("曲線 $x={rr}(\\theta-\\sin\\theta),\\ y={rr}(1-\\cos\\theta)\\ (0\\le\\theta\\le 2\\pi)$ と $x$ 軸で囲まれた部分の面積を求めよ。").replace("{}(", "(");
    let statement = if r == 1 { statement.replace("x=(", "x=").replace("\\sin\\theta),", "\\sin\\theta,").replace("y=(1-\\cos\\theta)", "y=1-\\cos\\theta") } else { statement };
    let steps = vec![
        show("$x$ で積分して $\\theta$ に置換する。$dx={rr}(1-\\cos\\theta)d\\theta$".replace("{rr}", &rr), format!("\\int y\\,dx = {}\\int_0^{{2\\pi}} (1-\\cos\\theta)^2\\,d\\theta", r * r).replace("= 1\\int", "= \\int")),
        show("展開して、半角の公式で次数を下げる", "\\int_0^{2\\pi} (1-\\cos\\theta)^2\\,d\\theta = \\int_0^{2\\pi} \\left(\\frac{3}{2}-2\\cos\\theta+\\frac{\\cos 2\\theta}{2}\\right)d\\theta = \\left[\\frac{3\\theta}{2}-2\\sin\\theta+\\frac{\\sin 2\\theta}{4}\\right]_0^{2\\pi} = 3\\pi"),
        show("よって、面積は", tex(&value)),
    ];
    let th = t();
    let expr = integral(num(r * r) * powi(add(vec![one(), -cos(th)]), 2), 't', zero(), num(2) * pi());
    Ok(app(statement, value, steps, expr))
}

// ---------- volumes ----------

fn cross_section(p: &Params) -> Result<Built, String> {
    let (shape, f) = (p.i("shape"), p.i("f"));
    let (side, side_tex, lo, hi, base) = if f == 0 { (sin(x()), "\\sin x", zero(), pi(), pik(6)) } else { (sqrt(x()), "\\sqrt{x}", zero(), num(2), num(2)) };
    let (factor, name) = if shape == 0 { (one(), "正方形") } else { (rat(1, 4) * sqrt(num(3)), "正三角形") };
    let value = simp(factor.clone() * base);
    let statement = format!("${}\\le x\\le {}$ の範囲にある立体を、$x$ 軸に垂直な平面で切った断面が、1 辺の長さ ${side_tex}$ の{name}であるとき、この立体の体積を求めよ。", tv(&lo), tv(&hi));
    let steps = vec![
        show("断面積を $x$ の式で表す", format!("S(x) = {}", tex(&(factor.clone() * powi(side.clone(), 2))))),
        show("断面積を積分する", {
            let big = if f == 0 { add(vec![rat(1, 2) * x(), rat(-1, 4) * sin(num(2) * x())]) } else { rat(1, 2) * powi(x(), 2) };
            let body = if f == 0 { "\\frac{1-\\cos 2x}{2}" } else { "x" };
            let c = coef(&factor);
            format!("{c}\\int_{{{}}}^{{{}}} {body}\\,dx = {c}{} = {}", tv(&lo), tv(&hi), eval_bracket(&big, 'x', &lo, &hi).0, tex(&value))
        }),
    ];
    Ok(app(statement, value, steps, integral(factor * powi(side, 2), 'x', lo, hi)))
}

fn polynomial_x(p: &Params) -> Result<Built, String> {
    let (a, c) = (p.i("a"), p.i("c"));
    let f = num(c) * x() * add(vec![num(a), -x()]);
    let value = simp(nq(q(c * c * a.pow(5), 30)) * pi());
    let statement = format!("曲線 $y={}$ と $x$ 軸で囲まれた部分を、$x$ 軸の周りに 1 回転してできる立体の体積を求めよ。", tex(&f));
    let steps = vec![
        show("回転体の体積は断面の円の面積を積分したもの", format!("\\pi\\int_0^{{{a}}} {}\\,dx", tex(&powi(f.clone(), 2)))),
        show("展開して積分すると", format!("\\pi{} = {}", eval_bracket(&integrate_poly(&powi(f.clone(), 2), 'x'), 'x', &zero(), &num(a)).0, tex(&value))),
    ];
    Ok(app(statement, value, steps, pi() * integral(powi(f, 2), 'x', zero(), num(a))))
}

fn exp_x(p: &Params) -> Result<Built, String> {
    let (k, b) = (p.i("k"), p.i("b"));
    let f = exp(num(k) * x());
    let value = simp(nq(q(1, 2 * k)) * pi() * add(vec![exp(num(2 * k * b)), num(-1)]));
    let statement = format!("曲線 $y={}\\ (0\\le x\\le {b})$ と $x$ 軸、$y$ 軸、直線 $x={b}$ で囲まれた部分を、$x$ 軸の周りに 1 回転してできる立体の体積を求めよ。", tex(&f));
    let steps = vec![show("断面の円の面積を積分する", format!("\\pi\\int_0^{{{b}}} {}\\,dx = {}", tex(&exp(num(2 * k) * x())), tex(&value)))];
    Ok(app(statement, value, steps, pi() * integral(powi(f, 2), 'x', zero(), num(b))))
}

fn trig_x(p: &Params) -> Result<Built, String> {
    let (c, half, a) = (p.i("cos") == 1, p.i("half") == 1, p.i("a"));
    let (lo, hi) = match (c, half) {
        (false, false) => (zero(), pi()),
        (false, true) => (zero(), pik(6)),
        (true, false) => (pik(-6), pik(6)),
        (true, true) => (zero(), pik(6)),
    };
    let f = num(a) * if c { cos(x()) } else { sin(x()) };
    let len = simp(hi.clone() - lo.clone());
    let value = simp(nq(q(a * a, 2)) * pi() * len.clone());
    let statement = format!("曲線 $y={}\\ ({}\\le x\\le {})$ と $x$ 軸で囲まれた部分を、$x$ 軸の周りに 1 回転してできる立体の体積を求めよ。", tex(&f), tv(&lo), tv(&hi));
    let steps = vec![
        show("断面の円の面積を積分する", format!("\\pi\\int_{{{}}}^{{{}}} {}\\,dx", tv(&lo), tv(&hi), tex(&powi(f.clone(), 2)))),
        show("半角の公式で次数を下げて積分する", {
            let sg = if c { 1 } else { -1 };
            let big = add(vec![rat(1, 2) * x(), rat(sg, 4) * sin(num(2) * x())]);
            let k = tex(&(num(a * a) * pi()));
            format!("{k}\\int_{{{}}}^{{{}}} \\frac{{1{}\\cos 2x}}{{2}}\\,dx = {k}{} = {}", tv(&lo), tv(&hi), if c { "+" } else { "-" }, eval_bracket(&big, 'x', &lo, &hi).0, tex(&value))
        }),
    ];
    Ok(app(statement, value, steps, pi() * integral(powi(f, 2), 'x', lo, hi)))
}

fn log_x(p: &Params) -> Result<Built, String> {
    let b = p.i("b");
    let hi = exp(num(b));
    // [x((log x)^2 - 2 log x + 2)]_1^{e^b}
    let value = simp(pi() * add(vec![exp(num(b)) * num(b * b - 2 * b + 2), num(-2)]));
    let statement = format!("曲線 $y=\\log x$、$x$ 軸、直線 $x={}$ で囲まれた部分を、$x$ 軸の周りに 1 回転してできる立体の体積を求めよ。", tex(&hi));
    let steps = vec![
        show("断面の円の面積を積分する", format!("\\pi\\int_1^{{{}}} (\\log x)^2\\,dx", tex(&hi))),
        show("$1=(x)'$ とみて部分積分を2回する", "\\int (\\log x)^2\\,dx = x(\\log x)^2 - 2\\int \\log x\\,dx = x(\\log x)^2-2x\\log x+2x + C"),
        show("端点を代入すると", format!("\\pi\\left[x(\\log x)^2-2x\\log x+2x\\right]_1^{{{}}} = {}", tex(&hi), tex(&value))),
    ];
    Ok(app(statement, value, steps, pi() * integral(powi(ln(x()), 2), 'x', one(), hi)))
}

fn exp_sin_x(p: &Params) -> Result<Built, String> {
    let (s, c) = (p.i("s"), p.i("cos") == 1);
    let f = exp(num(s) * x()) * if c { cos(x()) } else { sin(x()) };
    let big_e = add(vec![exp(num(2 * s) * pi()), num(-1)]);
    let value = simp(nq(q(s * if c { 3 } else { 1 }, 8)) * pi() * big_e.clone());
    let statement = format!("曲線 $y={}\\ (0\\le x\\le\\pi)$ と $x$ 軸で囲まれた部分を、$x$ 軸の周りに 1 回転してできる立体の体積を求めよ。", tex(&f));
    let sq = if c { "\\cos^2 x=\\frac{1+\\cos 2x}{2}" } else { "\\sin^2 x=\\frac{1-\\cos 2x}{2}" };
    let ex = if s == 1 { "2x" } else { "-2x" };
    let e2 = exp(num(2 * s) * x());
    let e_t = tex(&exp(num(2 * s) * pi()));
    let plain = simp(nq(q(s, 2)) * big_e.clone()); // ∫_0^π e^{2sx} dx
    let j = simp(nq(q(s, 4)) * big_e.clone()); // ∫_0^π e^{2sx} cos 2x dx
    let (op, j_name) = (if c { "+" } else { "-" }, format!("J=\\int_0^{{\\pi}} e^{{{ex}}}\\cos 2x\\,dx"));
    let reduce = show(
        format!("${sq}$ で次数を下げ、${j_name}$ とおく"),
        format!("V = \\pi\\int_0^{{\\pi}} {}\\,dx = \\frac{{\\pi}}{{2}}\\left(\\int_0^{{\\pi}} e^{{{ex}}}\\,dx {op} J\\right)", tex(&powi(f.clone(), 2))),
    );
    let first = show("前の積分は", format!("\\int_0^{{\\pi}} e^{{{ex}}}\\,dx = \\left[{}\\right]_0^{{\\pi}} = {}", tex(&(nq(q(s, 2)) * e2.clone())), tex(&plain)));
    let last = show("合わせると", format!("V = \\frac{{\\pi}}{{2}}\\left\\{{{} {op} {}\\right\\}} = {}", tex(&plain), if c && s == 1 { tex(&j) } else { format!("\\left({}\\right)", tex(&j)) }, tex(&value)));
    let (a_c, b_c) = (nq(q(s, 4)), rat(1, 4));
    let steps = vec![
        reduce.clone(),
        first.clone(),
        show(
            format!("$J$ は、$\\left\\{{e^{{{ex}}}(a\\cos 2x+b\\sin 2x)\\right\\}}'=e^{{{ex}}}\\left\\{{({}a+2b)\\cos 2x+({}b-2a)\\sin 2x\\right\\}}$ の係数を ${}a+2b=1$、${}b-2a=0$ と決める", 2 * s, 2 * s, 2 * s, 2 * s).replace("{1", "{").replace("(1a", "(a"),
            format!("a = {},\\quad b = {}", tex(&a_c), tex(&b_c)),
        ),
        show(
            "よって",
            format!("J = \\left[e^{{{ex}}}\\left({}\\cos 2x + \\frac{{1}}{{4}}\\sin 2x\\right)\\right]_0^{{\\pi}} = {}", tex(&a_c), tex(&j)),
        ),
        last.clone(),
    ];
    // J by parts twice: J = −s K, K = ∫ e^{2sx} sin 2x = −(e^{2sπ}−1)/2 + s J
    let ks = if s == 1 { "-" } else { "+" };
    let alt = vec![
        reduce,
        first,
        show(
            format!("$e^{{{ex}}}$ を微分する側にして $J$ を部分積分する（$K=\\int_0^{{\\pi}} e^{{{ex}}}\\sin 2x\\,dx$）"),
            format!("J = \\left[\\frac{{e^{{{ex}}}\\sin 2x}}{{2}}\\right]_0^{{\\pi}} {ks} \\int_0^{{\\pi}} e^{{{ex}}}\\sin 2x\\,dx = {}K", if s == 1 { "-" } else { "" }),
        ),
        show(
            "$K$ も同じように部分積分すると、$J$ が現れる",
            format!("K = \\left[-\\frac{{e^{{{ex}}}\\cos 2x}}{{2}}\\right]_0^{{\\pi}} {} J = -\\frac{{{e_t} - 1}}{{2}} {} J", if s == 1 { "+" } else { "-" }, if s == 1 { "+" } else { "-" }),
        ),
        show(
            "代入して $J$ について解くと",
            format!("J = {} - J \\quad\\text{{より}}\\quad J = {}", tex(&simp(nq(q(s, 2)) * big_e.clone())), tex(&j)),
        ),
        last,
    ];
    Ok(app(statement, value, steps, pi() * integral(powi(f, 2), 'x', zero(), pi()))
        .alt(alt)
        .claim(Claim::Def { f: e2 * cos(num(2) * x()), v: 'x', a: zero(), b: pi(), value: j }))
}

fn overlap(p: &Params) -> Result<Built, String> {
    let (code, c) = (p.i("c"), p.i("cos") == 1);
    let k = [q(1, 2), q(1, 3), qi(2)][code as usize];
    let g = if c { cos(x()) } else { sin(x()) };
    let (lo, hi) = if c { (pik(-6), pik(6)) } else { (zero(), pi()) };
    let r = if k > qi(1) { k } else { qi(1) };
    let value = simp(nq(r * r / qi(2)) * powi(pi(), 2));
    let lower = nq(-k) * g.clone();
    let statement = format!("${}\\le x\\le {}$、${}\\le y\\le {}$ で表される部分を、$x$ 軸の周りに 1 回転してできる立体の体積を求めよ。", tv(&lo), tv(&hi), tex(&lower), tex(&g));
    let far = if r == qi(1) { tex(&g) } else { tex(&(nq(r) * g.clone())) };
    let steps = vec![
        say("$x$ 軸の上下にある部分は、回転すると重なる。各 $x$ での断面は、$x$ 軸から遠い方の長さを半径とする円になる。"),
        show("断面の半径は", far.clone()),
        show("体積は、半角の公式で次数を下げて", {
            let big = add(vec![rat(1, 2) * x(), rat(if c { 1 } else { -1 }, 4) * sin(num(2) * x())]);
            format!("\\pi\\int_{{{}}}^{{{}}} \\left({far}\\right)^2 dx = {}{} = {}", tv(&lo), tv(&hi), tex(&(nq(r * r) * pi())), eval_bracket(&big, 'x', &lo, &hi).0, tex(&value))
        }),
    ];
    Ok(app(statement, value, steps, pi() * integral(powi(nq(r) * g, 2), 'x', lo, hi)))
}

fn shell_exp(p: &Params) -> Result<Built, String> {
    let (k, b) = (p.i("k"), p.i("b"));
    let f = exp(num(-k) * powi(x(), 2));
    let value = simp(nq(q(1, k)) * pi() * add(vec![one(), -exp(num(-k * b * b))]));
    let statement = format!("$0\\le x\\le {b}$、$0\\le y\\le {}$ で表される部分を、$y$ 軸の周りに 1 回転してできる立体の体積を求めよ。", tex(&f));
    let steps = vec![
        show("円筒に分けて考えると、体積は", format!("2\\pi\\int_0^{{{b}}} x{}\\,dx", tex(&f))),
        show("$t=x^2$ とおくと $dt=2x\\,dx$", format!("\\pi\\int_0^{{{}}} e^{{{}}}\\,dt = \\pi\\left[{}\\right]_0^{{{}}} = {}", b * b, tex(&(num(-k) * t())), tex(&(nq(q(-1, k)) * exp(num(-k) * t()))), b * b, tex(&value))),
    ];
    Ok(app(statement, value, steps, num(2) * pi() * integral(x() * f, 'x', zero(), num(b))))
}

fn shell_sine(p: &Params) -> Result<Built, String> {
    let (kind, a) = (p.i("kind"), p.i("a"));
    let (g, hi, inner) = match kind {
        0 => (sin(x()), pi(), pi()),
        1 => (sin(x()), pik(6), one()),
        _ => (cos(x()), pik(6), add(vec![pik(6), num(-1)])),
    };
    let f = num(a) * g;
    let value = simp(num(2 * a) * pi() * inner);
    let statement = format!("$0\\le x\\le {}$、$0\\le y\\le {}$ で表される部分を、$y$ 軸の周りに 1 回転してできる立体の体積を求めよ。", tv(&hi), tex(&f));
    let steps = vec![
        show("円筒に分けて考えると、体積は", format!("2\\pi\\int_0^{{{}}} x\\cdot {}\\,dx", tv(&hi), tex(&f))),
        show("$x$ を微分する側にして部分積分する", {
            let big = if kind == 2 { add(vec![x() * sin(x()), cos(x())]) } else { add(vec![num(-1) * x() * cos(x()), sin(x())]) };
            format!("{}{} = {}", tex(&(num(2 * a) * pi())), eval_bracket(&big, 'x', &zero(), &hi).0, tex(&value))
        }),
    ];
    Ok(app(statement, value, steps, num(2) * pi() * integral(x() * f, 'x', zero(), hi)))
}

fn log_curve(p: &Params) -> Result<Built, String> {
    let k = p.i("k");
    let e2 = exp(num(2 * k));
    let value = simp(pi() * add(vec![num(k) * e2.clone(), rat(-1, 2) * add(vec![e2.clone(), num(-1)])]));
    let ek = tex(&exp(num(k)));
    let statement = format!("曲線 $y=\\log x$、$x$ 軸、直線 $x={ek}$ で囲まれた部分を、$y$ 軸の周りに 1 回転してできる立体の体積を求めよ。");
    let steps = vec![
        show(format!("$y$ で積分する。高さ $y$ の断面は、半径 ${ek}$ の円から半径 $e^y$ の円を除いたもの"), format!("\\pi\\int_0^{{{k}}} \\left({} - e^{{2y}}\\right)dy", tex(&e2))),
        show("積分して端点を代入する", format!("\\pi\\left[{}y-\\frac{{e^{{2y}}}}{{2}}\\right]_0^{{{k}}} = {}", tex(&e2), tex(&value))),
    ];
    let alt = vec![
        show("円筒に分けて $x$ で積分する", format!("2\\pi\\int_1^{{{ek}}} x\\log x\\,dx")),
        show("部分積分すると", format!("2\\pi\\left[\\frac{{x^2}}{{2}}\\log x - \\frac{{x^2}}{{4}}\\right]_1^{{{ek}}} = {}", tex(&value))),
    ];
    Ok(app(statement, value, steps, pi() * integral(e2 - exp(num(2) * t()), 't', zero(), num(k))).alt(alt))
}

// ---------- mean, centroid ----------

fn mean_value(p: &Params) -> Result<Built, String> {
    let code = p.i("f");
    let (f, lo, hi, ftex) = match code {
        0 => (sin(x()), zero(), pi(), "\\sin x"),
        1 => (cos(x()), zero(), pik(6), "\\cos x"),
        2 => (exp(x()), zero(), one(), "e^x"),
        _ => (ln(x()), one(), e(), "\\log x"),
    };
    let integral_value = match code {
        0 => num(2),
        1 => one(),
        2 => add(vec![e(), num(-1)]),
        _ => one(),
    };
    let len = simp(hi.clone() - lo.clone());
    let value = simp(integral_value.clone() / len.clone());
    let statement = format!("${}\\le x\\le {}$ における関数 ${ftex}$ の平均値 $\\frac{{1}}{{b-a}}\\int_a^b f(x)\\,dx$ を求めよ。", tv(&lo), tv(&hi));
    let steps = vec![
        show("積分を計算する", format!("\\int_{{{}}}^{{{}}} {ftex}\\,dx = {}", tv(&lo), tv(&hi), tex(&integral_value))),
        show(format!("区間の長さ ${}$ で割ると", tex(&len)), tex(&value)),
    ];
    Ok(app(statement, value, steps, integral(f, 'x', lo, hi) / len))
}

fn pappus_torus(p: &Params) -> Result<Built, String> {
    let (big_r, r) = [(2, 1), (3, 1), (3, 2), (4, 1)][p.i("pair") as usize];
    let value = simp(num(2 * big_r * r * r) * powi(pi(), 2));
    let statement = format!("円板 $(x-{big_r})^2+y^2\\le {}$ を $y$ 軸の周りに 1 回転してできる立体の体積を求めよ。図形を軸の周りに回転してできる立体の体積は「図形の面積 × 重心が描く円周の長さ」に等しいこと（パップス＝ギュルダンの定理）を用いてよい。", r * r);
    let steps = vec![
        show("円板の面積と、重心 $({big_r},0)$ が描く円周の長さは".replace("{big_r}", &big_r.to_string()), format!("{}\\pi,\\quad {}\\pi", pre(r * r), 2 * big_r)),
        show("掛け合わせると", tex(&value)),
    ];
    let alt = vec![
        show("円筒に分けて $x$ で積分する。高さは $2\\sqrt{r^2-(x-R)^2}$".replace("r^2", &(r * r).to_string()).replace("R", &big_r.to_string()), format!("2\\pi\\int_{{{}}}^{{{}}} x\\cdot 2\\sqrt{{{}-(x-{big_r})^2}}\\,dx", big_r - r, big_r + r, r * r)),
        show(format!("$x-{big_r}={}\\sin\\theta$ と置換し、奇関数の部分が消えることを使うと", pre(r)), tex(&value)),
    ];
    let height = num(2) * sqrt(add(vec![num(r * r), -powi(lin(1, -big_r), 2)]));
    let expr = num(2) * pi() * integral(x() * height, 'x', num(big_r - r), num(big_r + r));
    Ok(app(statement, value, steps, expr).alt(alt))
}

fn centroid_semicircle(p: &Params) -> Result<Built, String> {
    let r = p.i("r");
    let value = simp(nq(q(4 * r, 3)) / pi());
    let statement = format!("半円板 $x^2+y^2\\le {},\\ y\\ge 0$ の重心の $y$ 座標を求めよ。ただし、重心の $y$ 座標は、面積を $S$、高さ $y$ での横幅を $w(y)$ として $\\frac{{1}}{{S}}\\int y\\,w(y)\\,dy$ で表される。", r * r);
    let steps = vec![
        show("高さ $y$ での横幅と面積は", format!("w(y) = 2\\sqrt{{{}-y^2}},\\quad S = {}", r * r, tex(&simp(nq(q(r * r, 2)) * pi())))),
        show("$u={}-y^2$ とおくと $du=-2y\\,dy$ なので".replace("{}", &(r * r).to_string()), format!("\\int_0^{{{r}}} 2y\\sqrt{{{}-y^2}}\\,dy = \\int_0^{{{}}} \\sqrt{{u}}\\,du = \\left[\\frac{{2}}{{3}}u\\sqrt{{u}}\\right]_0^{{{}}} = {}", r * r, r * r, r * r, tex(&nq(q(2 * r * r * r, 3))))),
        show("$S$ で割ると", tex(&value)),
    ];
    let expr = integral(num(2) * t() * sqrt(add(vec![num(r * r), -powi(t(), 2)])), 't', zero(), num(r)) / (nq(q(r * r, 2)) * pi());
    Ok(app(statement, value, steps, expr))
}

// ---------- lengths ----------

fn catenary(p: &Params) -> Result<Built, String> {
    let (b, sym) = (p.i("b"), p.i("sym") == 1);
    let f = rat(1, 2) * add(vec![exp(x()), exp(-x())]);
    let lo = if sym { num(-b) } else { zero() };
    let half = rat(1, 2) * add(vec![exp(num(b)), -exp(num(-b))]);
    let value = simp(if sym { num(2) * half } else { half });
    let statement = format!("曲線 $y=\\frac{{e^x+e^{{-x}}}}{{2}}\\ ({}\\le x\\le {b})$ の長さを求めよ。", tv(&lo));
    let steps = vec![
        show("$y'=\\frac{e^x-e^{-x}}{2}$ なので", "1+(y')^2 = \\left(\\frac{e^x+e^{-x}}{2}\\right)^2".to_string()),
        show("根号が外れて", format!("\\int_{{{}}}^{{{b}}} \\frac{{e^x+e^{{-x}}}}{{2}}\\,dx = \\left[\\frac{{e^x-e^{{-x}}}}{{2}}\\right]_{{{}}}^{{{b}}} = {}", tv(&lo), tv(&lo), tex(&value))),
    ];
    let expr = integral(sqrt(add(vec![one(), powi(f.deriv('x'), 2)])), 'x', lo, num(b));
    Ok(app(statement, value, steps, expr))
}

fn cycloid(p: &Params) -> Result<Built, String> {
    let (r, half) = (p.i("r"), p.i("half") == 1);
    let hi = if half { pi() } else { num(2) * pi() };
    let value = num(if half { 4 * r } else { 8 * r });
    let rr = pre(r);
    let statement = format!("曲線 $x={rr}(\\theta-\\sin\\theta),\\ y={rr}(1-\\cos\\theta)\\ (0\\le\\theta\\le {})$ の長さを求めよ。", tv(&hi));
    let statement = if r == 1 { statement.replace("x=(\\theta-\\sin\\theta)", "x=\\theta-\\sin\\theta").replace("y=(1-\\cos\\theta)", "y=1-\\cos\\theta") } else { statement };
    let steps = vec![
        show("微分して2乗の和をとる", format!("\\left(\\frac{{dx}}{{d\\theta}}\\right)^2+\\left(\\frac{{dy}}{{d\\theta}}\\right)^2 = {} = {}(1-\\cos\\theta)", if r == 1 { "(1-\\cos\\theta)^2+\\sin^2\\theta".to_string() } else { format!("{}\\left\\{{(1-\\cos\\theta)^2+\\sin^2\\theta\\right\\}}", r * r) }, 2 * r * r)),
        show("$1-\\cos\\theta=2\\sin^2\\frac{\\theta}{2}$ を使うと、速さは", format!("\\sqrt{{\\left(\\frac{{dx}}{{d\\theta}}\\right)^2+\\left(\\frac{{dy}}{{d\\theta}}\\right)^2}} = {}\\sqrt{{2(1-\\cos\\theta)}} = {}\\sin\\frac{{\\theta}}{{2}}", rr, 2 * r)),
        show(format!("$0\\le\\theta\\le {}$ で $\\sin\\frac{{\\theta}}{{2}}\\ge 0$ なので", tv(&hi)), format!("\\int_0^{{{}}} {}\\sin\\frac{{\\theta}}{{2}}\\,d\\theta = {}\\left[-\\cos\\frac{{\\theta}}{{2}}\\right]_0^{{{}}} = {}", tv(&hi), 2 * r, 4 * r, tv(&hi), tex(&value))),
    ];
    let (xs, ys) = (num(r) * add(vec![t(), -sin(t())]), num(r) * add(vec![one(), -cos(t())]));
    let expr = integral(sqrt(add(vec![powi(xs.deriv('t'), 2), powi(ys.deriv('t'), 2)])), 't', zero(), hi);
    Ok(app(statement, value, steps, expr))
}

fn astroid(p: &Params) -> Result<Built, String> {
    let (a, quarter) = (p.i("a"), p.i("quarter") == 1);
    let hi = if quarter { pik(6) } else { num(2) * pi() };
    let value = if quarter { nq(q(3 * a, 2)) } else { num(6 * a) };
    let aa = pre(a);
    let statement = format!("曲線 $x={aa}\\cos^3\\theta,\\ y={aa}\\sin^3\\theta\\ (0\\le\\theta\\le {})$ の長さを求めよ。", tv(&hi));
    let steps = vec![
        show("微分すると", format!("\\frac{{dx}}{{d\\theta}} = -{}\\cos^2\\theta\\sin\\theta,\\quad \\frac{{dy}}{{d\\theta}} = {}\\sin^2\\theta\\cos\\theta", 3 * a, 3 * a)),
        show("$\\sin^2\\theta+\\cos^2\\theta=1$ を使うと、速さは", format!("\\sqrt{{\\left(\\frac{{dx}}{{d\\theta}}\\right)^2+\\left(\\frac{{dy}}{{d\\theta}}\\right)^2}} = {}|\\sin\\theta\\cos\\theta|", 3 * a)),
        show(if quarter { "$0\\le\\theta\\le\\frac{\\pi}{2}$ で絶対値が外れて".to_string() } else { "対称性から $0\\le\\theta\\le\\frac{\\pi}{2}$ の 4 倍".to_string() }, format!("{}\\int_0^{{\\frac{{\\pi}}{{2}}}} {}\\sin\\theta\\cos\\theta\\,d\\theta = {}\\left[\\frac{{\\sin^2\\theta}}{{2}}\\right]_0^{{\\frac{{\\pi}}{{2}}}} = {}", if quarter { "" } else { "4" }, 3 * a, if quarter { 3 * a } else { 12 * a }, tex(&value))),
    ];
    let (xs, ys) = (num(a) * powi(cos(t()), 3), num(a) * powi(sin(t()), 3));
    let expr = integral(sqrt(add(vec![powi(xs.deriv('t'), 2), powi(ys.deriv('t'), 2)])), 't', zero(), hi);
    Ok(app(statement, value, steps, expr))
}

fn parabola(p: &Params) -> Result<Built, String> {
    let (code, c) = (p.i("b"), p.i("c"));
    let b = match code {
        0 => one(),
        1 => rat(3, 4),
        2 => sqrt(num(3)),
        _ => rat(4, 3),
    };
    let s = simp(sqrt(add(vec![powi(b.clone(), 2), one()])));
    let base = simp(rat(1, 2) * add(vec![b.clone() * s.clone(), ln(simp(b.clone() + s))]));
    let (f, hi, value) = if c == 0 { (rat(1, 2) * powi(x(), 2), b.clone(), base) } else { (powi(x(), 2), simp(b.clone() / num(2)), simp(rat(1, 2) * base)) };
    let statement = format!("曲線 $y={}\\ (0\\le x\\le {})$ の長さを求めよ。", tex(&f), tv(&hi));
    let mut steps = vec![show(
        format!("$y'={}$ を長さの式 $\\int\\sqrt{{1+(y')^2}}\\,dx$ に代入する", tex(&f.deriv('x'))),
        format!("L = \\int_0^{{{}}} \\sqrt{{1+{}}}\\,dx", tv(&hi), tex(&powi(f.deriv('x'), 2))),
    )];
    let (inner, claim) = root_square_steps(&one(), &b, if c == 0 { 'x' } else { 'u' });
    if c == 1 {
        steps.push(show(format!("$u=2x$ とおくと $du=2\\,dx$、$u$ は $0$ から ${}$ まで", tv(&b)), format!("L = \\frac{{1}}{{2}}\\int_0^{{{}}} \\sqrt{{u^2+1}}\\,du", tv(&b))));
    }
    steps.extend(inner);
    if c == 1 {
        steps.push(show("したがって", format!("L = \\frac{{1}}{{2}}I = {}", tex(&value))));
    }
    let expr = integral(sqrt(add(vec![one(), powi(f.deriv('x'), 2)])), 'x', zero(), hi);
    Ok(app(statement, value, steps, expr).claim(claim))
}

fn surface_sphere(p: &Params) -> Result<Built, String> {
    let (r, sp) = (p.i("r"), p.i("span"));
    let (lo, hi) = [(0, 1), (-1, 1), (1, 2)][sp as usize];
    let f = sqrt(add(vec![num(r * r), -powi(x(), 2)]));
    let value = simp(num(2 * r * (hi - lo)) * pi());
    let statement = format!("曲線 $y={}\\ ({lo}\\le x\\le {hi})$ を $x$ 軸の周りに 1 回転してできる曲面の面積を求めよ。曲線 $y=f(x)$ を回転してできる曲面の面積が $2\\pi\\int f(x)\\sqrt{{1+f'(x)^2}}\\,dx$ で表されることを用いてよい。", tex(&f));
    let steps = vec![
        show("$f(x)\\sqrt{1+f'(x)^2}$ を計算すると", format!("{} \\cdot \\frac{{{r}}}{{{}}} = {r}", tex(&f), tex(&f))),
        show("積分すると", format!("2\\pi\\int_{{{lo}}}^{{{hi}}} {r}\\,dx = {}", tex(&value))),
    ];
    let expr = num(2) * pi() * integral(f.clone() * sqrt(add(vec![one(), powi(f.deriv('x'), 2)])), 'x', num(lo), num(hi));
    Ok(app(statement, value, steps, expr))
}

fn surface_cubic(p: &Params) -> Result<Built, String> {
    let kind = p.i("kind");
    // y = k x^3 on [0, b]: 2π/(54k) ((1+9k²b⁴)^{3/2} - 1)
    let (k, b) = match kind {
        0 => (q(1, 3), one()),
        1 => (q(2, 3), one()),
        _ => (q(1, 3), sqrt(num(2))),
    };
    let f = nq(k) * powi(x(), 3);
    let inner = simp(add(vec![one(), nq(qi(9) * k * k) * powi(b.clone(), 4)]));
    let value = simp(pi() * nq(q(1, 27) / k) * add(vec![inner.clone() * sqrt(inner.clone()), num(-1)]));
    let statement = format!("曲線 $y={}\\ (0\\le x\\le {})$ を $x$ 軸の周りに 1 回転してできる曲面の面積を求めよ。曲線 $y=f(x)$ を回転してできる曲面の面積が $2\\pi\\int f(x)\\sqrt{{1+f'(x)^2}}\\,dx$ で表されることを用いてよい。", tex(&f), tv(&b));
    let steps = vec![
        show("公式に代入する", format!("2\\pi\\int_0^{{{}}} {}\\sqrt{{1+{}}}\\,dx", tv(&b), tex(&f), tex(&powi(f.deriv('x'), 2)))),
        {
            let du = powi(f.deriv('x'), 2).deriv('x');
            let c = simp(num(2) * pi() * nq(k) * powi(x(), 3) / du.clone());
            show(
                format!("$u=1+{}$ とおくと $du={}\\,dx$、$u$ は $1$ から ${}$ まで", tex(&powi(f.deriv('x'), 2)), tex(&du), tex(&inner)),
                format!("{}\\int_1^{{{}}} \\sqrt{{u}}\\,du = {}\\left[\\frac{{2}}{{3}}u\\sqrt{{u}}\\right]_1^{{{}}} = {}", tex(&c), tex(&inner), tex(&c), tex(&inner), tex(&value)),
            )
        },
    ];
    let expr = num(2) * pi() * integral(f.clone() * sqrt(add(vec![one(), powi(f.deriv('x'), 2)])), 'x', zero(), b);
    Ok(app(statement, value, steps, expr))
}
