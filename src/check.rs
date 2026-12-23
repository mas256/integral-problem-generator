//! The finite check. It runs in the browser too. It verifies every claim of a
//! built problem at finitely many points or by numerical integration; it is
//! not a proof (that is the Lean step).
use crate::expr::*;
use crate::model::*;
use serde::Serialize;

pub const TOLERANCE: f64 = 1e-9;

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
        Claim::Val { expr, value } => ("定積分の和", (|| {
            let (mut inside, mut finite) = (0, true);
            expr.walk(&mut |e| {
                if let Expr::Int(f, v, lo, hi) = e {
                    inside += 1;
                    finite &= proper(f, *v, lo.eval(&[]), hi.eval(&[]));
                }
            });
            if inside == 0 || !finite {
                return Err("区間で被積分関数が有限ではありません（広義積分）".into());
            }
            let (numeric, stated) = (expr.eval(&[]), value.eval(&[]));
            if !close(numeric, stated, TOLERANCE) {
                return Err(format!("数値積分 {numeric} と答え {stated} が一致しません"));
            }
            Ok(format!("数値積分 {numeric:.12} と一致"))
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
