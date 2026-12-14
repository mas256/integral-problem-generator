//! The finite check. It runs in the browser too. It verifies every claim of a
//! built problem at finitely many points or by numerical integration; it is
//! not a proof (that is the Lean step).
use crate::expr::*;
use crate::model::*;
use serde::Serialize;

pub const TOLERANCE: f64 = 1e-9;
const RIEMANN_TERMS: usize = 4000;
const RIEMANN_TOLERANCE: f64 = 2e-3;
const LIMIT_STEP: f64 = 1e-6;
const LIMIT_TOLERANCE: f64 = 1e-4;

#[derive(Clone, Debug, Serialize)]
pub struct CheckRecord {
    pub kind: String,
    pub passed: bool,
    pub detail: String,
}

fn close(a: f64, b: f64, tol: f64) -> bool {
    a.is_finite() && b.is_finite() && (a - b).abs() <= tol * b.abs().max(1.0)
}

/// The integrand is finite at both ends and at interior points of [a, b].
pub fn proper(f: &Expr, v: char, a: f64, b: f64) -> bool {
    if !(a.is_finite() && b.is_finite()) {
        return false;
    }
    (0..=64).all(|i| {
        let s = a + (b - a) * (i as f64) / 64.0;
        f.at(v, s).is_finite()
    })
}

fn proper_integrals(e: &Expr) -> Result<(), String> {
    let mut bad = None;
    e.walk(&mut |node| {
        if let Expr::Int(f, v, lo, hi) = node {
            if !lo.has_any_var() && !hi.has_any_var() && !f.has_any_var_except(*v) && !proper(f, *v, lo.eval(&[]), hi.eval(&[])) {
                bad = Some(format!("広義積分になる積分があります：{}", tex(node)));
            }
        }
    });
    bad.map_or(Ok(()), Err)
}

impl Expr {
    fn has_any_var_except(&self, v: char) -> bool {
        let mut found = false;
        self.walk(&mut |e| {
            if let Expr::Var(c) = e {
                if *c != v {
                    found = true
                }
            }
        });
        found
    }
}

pub fn check_claim(c: &Claim) -> CheckRecord {
    let (kind, result): (&str, Result<String, String>) = match c {
        Claim::Anti { f, big_f, v, points } => ("原始関数", (|| {
            if points.is_empty() {
                return Err("確かめる点がありません".into());
            }
            let d = big_f.deriv(*v);
            for p in points {
                let (lhs, rhs) = (d.at(*v, *p), f.at(*v, *p));
                if !close(lhs, rhs, TOLERANCE) {
                    return Err(format!("{v}={p} で導関数 {lhs} と被積分関数 {rhs} が一致しません"));
                }
            }
            Ok(format!("{} 点で導関数が被積分関数に一致", points.len()))
        })()),
        Claim::Def { f, v, a, b, value } => ("定積分", (|| {
            let (lo, hi) = (a.eval(&[]), b.eval(&[]));
            if !proper(f, *v, lo, hi) {
                return Err("区間で被積分関数が有限ではありません（広義積分）".into());
            }
            let numeric = crate::quad::integrate(&mut |s| f.at(*v, s), lo, hi);
            let stated = value.eval(&[]);
            if !close(numeric, stated, TOLERANCE) {
                return Err(format!("数値積分 {numeric} と答え {stated} が一致しません"));
            }
            Ok(format!("数値積分 {numeric:.12} と一致"))
        })()),
        Claim::Val { expr, value } => ("値", (|| {
            proper_integrals(expr)?;
            let (lhs, rhs) = (expr.eval(&[]), value.eval(&[]));
            if !close(lhs, rhs, TOLERANCE) {
                return Err(format!("{lhs} と答え {rhs} が一致しません"));
            }
            Ok(format!("数値 {lhs:.12} と一致"))
        })()),
        Claim::Same { lhs, rhs, v, points } => ("恒等式", (|| {
            proper_integrals(lhs)?;
            proper_integrals(rhs)?;
            for p in points {
                let (l, r) = (lhs.at(*v, *p), rhs.at(*v, *p));
                if !close(l, r, TOLERANCE) {
                    return Err(format!("{v}={p} で {l} と {r} が一致しません"));
                }
            }
            Ok(format!("{} 点で一致", points.len()))
        })()),
        Claim::Riemann { summand, value, exp } => ("区分求積", (|| {
            let n = RIEMANN_TERMS as f64;
            let mut total: f64 = (1..=RIEMANN_TERMS).map(|k| summand.eval(&[('k', k as f64), ('n', n)])).sum();
            if *exp {
                total = total.exp();
            }
            let target = value.eval(&[]);
            if !close(total, target, RIEMANN_TOLERANCE) {
                return Err(format!("n={RIEMANN_TERMS} の和 {total} が極限 {target} から離れています"));
            }
            Ok(format!("n={RIEMANN_TERMS} の和 {total:.6}"))
        })()),
        Claim::PointLimit { expr, v, at, value } => ("極限", (|| {
            let target = value.eval(&[]);
            for side in [-1.0, 1.0] {
                let near = expr.at(*v, at + side * LIMIT_STEP);
                if !close(near, target, LIMIT_TOLERANCE) {
                    return Err(format!("{v}={} の近くで {near} が {target} から離れています", at + side * LIMIT_STEP));
                }
            }
            Ok("両側の近くで一致".into())
        })()),
        Claim::Quadrature { f, a, b, n, simpson, value, error } => ("求積公式", (|| {
            let h = (*b - *a) / qi(*n as i128);
            let ys: Vec<Expr> = (0..=*n).map(|i| f.subs('x', &nq(*a + h * qi(i as i128)))).collect();
            let weights: Vec<i128> = (0..=*n)
                .map(|i| if i == 0 || i == *n { 1 } else if *simpson { if i % 2 == 1 { 4 } else { 2 } } else { 2 })
                .collect();
            let factor = if *simpson { h / qi(3) } else { h / qi(2) };
            let sum = add(ys.iter().zip(&weights).map(|(y, w)| num(*w) * y.clone()).collect());
            let approx = expand(&(nq(factor) * sum));
            let exact = crate::quad::integrate(&mut |s| f.at('x', s), crate::expr::Expr::Num(*a).eval(&[]), crate::expr::Expr::Num(*b).eval(&[]));
            let got = if *error { exact - approx.eval(&[]) } else { approx.eval(&[]) };
            let stated = value.eval(&[]);
            if !close(got, stated, TOLERANCE) {
                return Err(format!("近似の和 {} から得た {got} が答え {stated} と一致しません", tex(&approx)));
            }
            Ok(format!("近似の和 {}", tex(&approx)))
        })()),
        Claim::Ode { solution, equation, points, x0, y0 } => ("微分方程式", (|| {
            let p = solution.deriv('x');
            for s in points {
                let residual = equation.eval(&[('x', *s), ('f', solution.at('x', *s)), ('p', p.at('x', *s))]);
                if !close(residual, 0.0, TOLERANCE) {
                    return Err(format!("x={s} で方程式が {residual} だけずれています"));
                }
            }
            let (at, want) = (solution.at('x', x0.eval(&[])), y0.eval(&[]));
            if !close(at, want, TOLERANCE) {
                return Err(format!("初期条件が {at} で {want} ではありません"));
            }
            Ok(format!("{} 点で方程式、初期条件も成り立つ", points.len()))
        })()),
    };
    match result {
        Ok(detail) => CheckRecord { kind: kind.into(), passed: true, detail },
        Err(detail) => CheckRecord { kind: kind.into(), passed: false, detail },
    }
}

pub fn check_all(claims: &[Claim]) -> Vec<CheckRecord> {
    claims.iter().map(check_claim).collect()
}
