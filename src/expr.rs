//! Exact expressions: rational numbers, π, e, square roots, the functions
//! sin, cos, tan, exp, log and |·|, rational powers and integrals.
//!
//! The smart constructors (`add`, `mul`, `pow`, `fun`) keep expressions in a
//! light normal form: numbers are folded, like terms and equal bases are
//! merged, square roots of rationals are reduced, log of a rational is split
//! into logs of primes, and sin, cos, tan at multiples of π/12 are evaluated
//! exactly. They never reorder what the builder wrote, so displayed forms stay
//! as a textbook would write them; `canon` sorts only for comparison.
use num_rational::Ratio;
use num_traits::{One, Signed, ToPrimitive, Zero};
use std::cmp::Ordering;

pub type Q = Ratio<i128>;

pub fn q(n: i128, d: i128) -> Q {
    Q::new(n, d)
}
pub fn qi(n: i128) -> Q {
    Q::from_integer(n)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Fun {
    Sin,
    Cos,
    Tan,
    Exp,
    Log,
    Abs,
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Expr {
    Num(Q),
    Var(char),
    Pi,
    Add(Vec<Expr>),
    Mul(Vec<Expr>),
    /// base^exponent with a rational exponent; √u is u^{1/2}.
    Pow(Box<Expr>, Q),
    /// a^u for a positive rational a other than 1 (2^x).
    Apow(Q, Box<Expr>),
    F(Fun, Box<Expr>),
    /// ∫_lo^hi f dv
    Int(Box<Expr>, char, Box<Expr>, Box<Expr>),
    /// The inverse of the monotone function `f` (in variable v) on [lo, hi],
    /// applied to `arg`. Only problem statements and checks use it.
    Inv { f: Box<Expr>, v: char, lo: Box<Expr>, hi: Box<Expr>, arg: Box<Expr> },
}

use Expr::*;

pub fn num(n: i128) -> Expr {
    Num(qi(n))
}
pub fn rat(n: i128, d: i128) -> Expr {
    Num(q(n, d))
}
pub fn nq(v: Q) -> Expr {
    Num(v)
}
pub fn x() -> Expr {
    Var('x')
}
pub fn t() -> Expr {
    Var('t')
}
pub fn var(c: char) -> Expr {
    Var(c)
}
pub fn pi() -> Expr {
    Pi
}
pub fn e() -> Expr {
    F(Fun::Exp, Box::new(num(1)))
}
pub fn zero() -> Expr {
    num(0)
}
pub fn one() -> Expr {
    num(1)
}

impl Expr {
    pub fn is_num(&self) -> Option<Q> {
        match self {
            Num(v) => Some(*v),
            _ => None,
        }
    }
    pub fn is_zero(&self) -> bool {
        matches!(self, Num(v) if v.is_zero())
    }
    pub fn has_var(&self, v: char) -> bool {
        match self {
            Var(c) => *c == v,
            Num(_) | Pi => false,
            Add(xs) | Mul(xs) => xs.iter().any(|e| e.has_var(v)),
            Pow(b, _) => b.has_var(v),
            Apow(_, u) | F(_, u) => u.has_var(v),
            Int(f, w, lo, hi) => (*w != v && f.has_var(v)) || lo.has_var(v) || hi.has_var(v),
            Inv { arg, .. } => arg.has_var(v),
        }
    }
    pub fn has_any_var(&self) -> bool {
        match self {
            Var(_) => true,
            Num(_) | Pi => false,
            Add(xs) | Mul(xs) => xs.iter().any(|e| e.has_any_var()),
            Pow(b, _) => b.has_any_var(),
            Apow(_, u) | F(_, u) => u.has_any_var(),
            Int(f, w, lo, hi) => {
                let mut inner = false;
                f.walk(&mut |e| {
                    if let Var(c) = e {
                        if c != w {
                            inner = true
                        }
                    }
                });
                inner || lo.has_any_var() || hi.has_any_var()
            }
            Inv { arg, .. } => arg.has_any_var(),
        }
    }
    pub fn walk(&self, visit: &mut dyn FnMut(&Expr)) {
        visit(self);
        match self {
            Add(xs) | Mul(xs) => xs.iter().for_each(|e| e.walk(visit)),
            Pow(b, _) => b.walk(visit),
            Apow(_, u) | F(_, u) => u.walk(visit),
            Int(f, _, lo, hi) => {
                f.walk(visit);
                lo.walk(visit);
                hi.walk(visit)
            }
            Inv { f, lo, hi, arg, .. } => {
                f.walk(visit);
                lo.walk(visit);
                hi.walk(visit);
                arg.walk(visit)
            }
            _ => {}
        }
    }
    /// Every rational number written in the expression (for the numeric cost).
    pub fn rationals(&self) -> Vec<Q> {
        let mut out = Vec::new();
        self.walk(&mut |e| match e {
            Num(v) => out.push(*v),
            Pow(_, p) if !p.is_integer() => out.push(*p),
            _ => {}
        });
        out
    }
    pub fn nodes(&self) -> usize {
        let mut count = 0;
        self.walk(&mut |_| count += 1);
        count
    }
    /// A copy with the children of + and × sorted, for comparing expressions.
    pub fn canon(&self) -> Expr {
        match self {
            Add(xs) => {
                let mut v: Vec<Expr> = xs.iter().map(|e| e.canon()).collect();
                v.sort();
                Add(v)
            }
            Mul(xs) => {
                let mut v: Vec<Expr> = xs.iter().map(|e| e.canon()).collect();
                v.sort();
                Mul(v)
            }
            Pow(b, p) => Pow(Box::new(b.canon()), *p),
            Apow(a, u) => Apow(*a, Box::new(u.canon())),
            F(f, u) => F(*f, Box::new(u.canon())),
            Int(f, v, lo, hi) => Int(Box::new(f.canon()), *v, Box::new(lo.canon()), Box::new(hi.canon())),
            Inv { f, v, lo, hi, arg } => Inv {
                f: Box::new(f.canon()),
                v: *v,
                lo: Box::new(lo.canon()),
                hi: Box::new(hi.canon()),
                arg: Box::new(arg.canon()),
            },
            other => other.clone(),
        }
    }
    pub fn same(&self, other: &Expr) -> bool {
        self.canon() == other.canon()
    }
}

/// (coefficient, rest) with rest = 1 for a number.
pub fn split_coeff(e: &Expr) -> (Q, Expr) {
    match e {
        Num(v) => (*v, one()),
        Mul(xs) => match xs.first() {
            Some(Num(v)) => {
                let rest: Vec<Expr> = xs[1..].to_vec();
                let rest = if rest.len() == 1 { rest.into_iter().next().unwrap() } else { Mul(rest) };
                (*v, rest)
            }
            _ => (Q::one(), e.clone()),
        },
        _ => (Q::one(), e.clone()),
    }
}

pub fn add(items: Vec<Expr>) -> Expr {
    let mut flat = Vec::new();
    for item in items {
        match item {
            Add(xs) => flat.extend(xs),
            other => flat.push(other),
        }
    }
    let mut terms: Vec<(Q, Expr, Expr)> = Vec::new(); // (coefficient, rest, canonical rest)
    for item in flat {
        let (c, rest) = split_coeff(&item);
        if c.is_zero() {
            continue;
        }
        let key = rest.canon();
        if let Some(slot) = terms.iter_mut().find(|(_, _, k)| *k == key) {
            slot.0 += c;
        } else {
            terms.push((c, rest, key));
        }
    }
    let out: Vec<Expr> = terms
        .into_iter()
        .filter(|(c, _, _)| !c.is_zero())
        .map(|(c, rest, _)| if rest == one() { Num(c) } else { mul(vec![Num(c), rest]) })
        .collect();
    match out.len() {
        0 => zero(),
        1 => out.into_iter().next().unwrap(),
        _ => Add(out),
    }
}

fn base_exp(e: &Expr) -> (Expr, Q) {
    match e {
        Pow(b, p) => ((**b).clone(), *p),
        other => (other.clone(), Q::one()),
    }
}

pub fn mul(items: Vec<Expr>) -> Expr {
    let mut flat = Vec::new();
    for item in items {
        match item {
            Mul(xs) => flat.extend(xs),
            other => flat.push(other),
        }
    }
    let mut coef = Q::one();
    let mut factors: Vec<(Expr, Q, Expr)> = Vec::new(); // (base, exponent, canonical base)
    let mut exp_arg: Option<(usize, Vec<Expr>)> = None;
    let mut roots: i128 = 1; // product of square roots of integers: √2·√3 = √6
    for item in flat {
        match item {
            Num(v) => coef *= v,
            Pow(b, p) if p == q(1, 2) && matches!(*b, Num(r) if r.is_integer() && r.is_positive()) => {
                let Num(r) = *b else { unreachable!() };
                roots *= r.to_integer();
            }
            F(Fun::Exp, u) => match &mut exp_arg {
                Some((_, args)) => args.push(*u),
                None => {
                    exp_arg = Some((factors.len(), vec![*u]));
                    factors.push((one(), Q::zero(), one())); // placeholder for e^{...}
                }
            },
            other => {
                let (b, p) = base_exp(&other);
                let key = b.canon();
                if let Some(slot) = factors.iter_mut().find(|(_, _, k)| *k == key) {
                    slot.1 += p;
                } else {
                    factors.push((b, p, key));
                }
            }
        }
    }
    if coef.is_zero() {
        return zero();
    }
    let mut out = Vec::new();
    if roots > 1 {
        match pow(num(roots), q(1, 2)) {
            Num(v) => coef *= v,
            Mul(xs) => {
                for f in xs {
                    match f {
                        Num(v) => coef *= v,
                        other => out.push(other),
                    }
                }
            }
            other => out.push(other),
        }
    }
    for (i, (b, p, _)) in factors.into_iter().enumerate() {
        let built = match &exp_arg {
            Some((at, args)) if *at == i => fun(Fun::Exp, add(args.clone())),
            _ => pow(b, p),
        };
        match built {
            Num(v) => coef *= v,
            Mul(xs) => {
                for f in xs {
                    match f {
                        Num(v) => coef *= v,
                        other => out.push(other),
                    }
                }
            }
            other => out.push(other),
        }
    }
    if coef.is_zero() {
        return zero();
    }
    if out.is_empty() {
        return Num(coef);
    }
    if coef.is_one() && out.len() == 1 {
        return out.pop().unwrap();
    }
    let mut v = Vec::with_capacity(out.len() + 1);
    if !coef.is_one() {
        v.push(Num(coef));
    }
    v.extend(out);
    Mul(v)
}

fn squarefree(n: i128) -> (i128, i128) {
    // n = s² r with r squarefree
    let (mut s, mut r, mut k) = (1i128, n, 2i128);
    while k * k <= r {
        while r % (k * k) == 0 {
            r /= k * k;
            s *= k;
        }
        k += 1;
    }
    (s, r)
}

fn rational_pow_int(b: Q, e: i128) -> Q {
    if e >= 0 {
        num_traits::pow(b, e as usize)
    } else {
        num_traits::pow(b.recip(), (-e) as usize)
    }
}

pub fn pow(b: Expr, e: Q) -> Expr {
    if e.is_zero() {
        return one();
    }
    if e.is_one() {
        return b;
    }
    match b {
        Num(v) => {
            if e.is_integer() {
                return Num(rational_pow_int(v, e.to_integer()));
            }
            if *e.denom() == 2 && v.is_positive() {
                let m = e.floor().to_integer();
                let (s, r) = squarefree(v.numer() * v.denom());
                let factor = Num(rational_pow_int(v, m) * q(s, *v.denom()));
                let root = Pow(Box::new(num(r)), q(1, 2));
                return if r == 1 {
                    factor
                } else if factor == one() {
                    root
                } else {
                    Mul(vec![factor, root])
                };
            }
            Pow(Box::new(Num(v)), e)
        }
        Pow(inner, p) => pow(*inner, p * e),
        Mul(xs) => mul(xs.into_iter().map(|f| pow(f, e)).collect()),
        F(Fun::Exp, u) => fun(Fun::Exp, mul(vec![Num(e), *u])),
        Apow(a, u) => Apow(a, Box::new(mul(vec![Num(e), *u]))),
        other => Pow(Box::new(other), e),
    }
}

pub fn sqrt(b: Expr) -> Expr {
    pow(b, q(1, 2))
}

fn prime_factors(mut n: i128) -> Vec<(i128, i128)> {
    let mut out = Vec::new();
    let mut k = 2;
    while k * k <= n {
        let mut c = 0;
        while n % k == 0 {
            n /= k;
            c += 1;
        }
        if c > 0 {
            out.push((k, c));
        }
        k += 1;
    }
    if n > 1 {
        out.push((n, 1));
    }
    out
}

/// π·r with r rational, if `e` is a rational multiple of π.
pub fn pi_multiple(e: &Expr) -> Option<Q> {
    match e {
        Num(v) if v.is_zero() => Some(Q::zero()),
        Pi => Some(Q::one()),
        Mul(xs) if xs.len() == 2 => match (&xs[0], &xs[1]) {
            (Num(v), Pi) => Some(*v),
            _ => None,
        },
        Add(xs) => xs.iter().map(pi_multiple).sum::<Option<Q>>(),
        _ => None,
    }
}

fn sin_table(k: i128) -> Expr {
    // sin(kπ/12), k in 0..24
    let k = k.rem_euclid(24);
    let (sign, k) = if k >= 12 { (-1, k - 12) } else { (1, k) };
    let k = if k > 6 { 12 - k } else { k };
    let value = match k {
        0 => zero(),
        1 => mul(vec![rat(1, 4), add(vec![sqrt(num(6)), mul(vec![num(-1), sqrt(num(2))])])]),
        2 => rat(1, 2),
        3 => mul(vec![rat(1, 2), sqrt(num(2))]),
        4 => mul(vec![rat(1, 2), sqrt(num(3))]),
        5 => mul(vec![rat(1, 4), add(vec![sqrt(num(6)), sqrt(num(2))])]),
        _ => one(),
    };
    mul(vec![num(sign), value])
}

fn tan_table(k: i128) -> Option<Expr> {
    // tan(kπ/12)
    let k = k.rem_euclid(12);
    let (sign, k) = if k > 6 { (-1, 12 - k) } else { (1, k) };
    let value = match k {
        0 => zero(),
        1 => add(vec![num(2), mul(vec![num(-1), sqrt(num(3))])]),
        2 => mul(vec![rat(1, 3), sqrt(num(3))]),
        3 => one(),
        4 => sqrt(num(3)),
        5 => add(vec![num(2), sqrt(num(3))]),
        _ => return None,
    };
    Some(mul(vec![num(sign), value]))
}

/// A positive constant monomial c·√r₁·√r₂…, as (c, [r…]).
fn constant_monomial(e: &Expr) -> Option<(Q, Vec<i128>)> {
    match e {
        Num(v) if v.is_positive() => Some((*v, vec![])),
        Pow(b, p) if *p == q(1, 2) => match **b {
            Num(v) if v.is_integer() && v.is_positive() => Some((Q::one(), vec![v.to_integer()])),
            _ => None,
        },
        Mul(xs) => {
            let mut c = Q::one();
            let mut roots = vec![];
            for f in xs {
                let (fc, fr) = constant_monomial(f)?;
                c *= fc;
                roots.extend(fr);
            }
            Some((c, roots))
        }
        _ => None,
    }
}

fn log_rational(v: Q) -> Expr {
    let mut terms = Vec::new();
    for (p, c) in prime_factors(*v.numer()) {
        terms.push(mul(vec![num(c), F(Fun::Log, Box::new(num(p)))]));
    }
    for (p, c) in prime_factors(*v.denom()) {
        terms.push(mul(vec![num(-c), F(Fun::Log, Box::new(num(p)))]));
    }
    add(terms)
}

pub fn fun(f: Fun, a: Expr) -> Expr {
    match f {
        Fun::Exp => match a {
            Num(v) if v.is_zero() => one(),
            F(Fun::Log, u) => *u,
            other => F(Fun::Exp, Box::new(other)),
        },
        Fun::Log => {
            if let Some((c, roots)) = constant_monomial(&a) {
                if c.is_one() && roots.is_empty() {
                    return zero();
                }
                let mut terms = vec![log_rational(c)];
                for r in roots {
                    terms.push(mul(vec![rat(1, 2), log_rational(qi(r))]));
                }
                return add(terms);
            }
            match a {
                F(Fun::Exp, u) => *u,
                other => F(Fun::Log, Box::new(other)),
            }
        }
        Fun::Sin | Fun::Cos | Fun::Tan => {
            if let Some(r) = pi_multiple(&a) {
                let k = r * qi(12);
                if k.is_integer() {
                    let k = k.to_integer();
                    return match f {
                        Fun::Sin => sin_table(k),
                        Fun::Cos => sin_table(k + 6),
                        _ => tan_table(k).unwrap_or_else(|| F(Fun::Tan, Box::new(a.clone()))),
                    };
                }
            }
            F(f, Box::new(a))
        }
        Fun::Abs => {
            if !a.has_any_var() {
                let value = a.eval(&[]);
                if value.is_finite() && value.abs() > 1e-12 {
                    return if value > 0.0 { a } else { mul(vec![num(-1), a]) };
                }
            }
            F(Fun::Abs, Box::new(a))
        }
    }
}

pub fn sin(a: Expr) -> Expr {
    fun(Fun::Sin, a)
}
pub fn cos(a: Expr) -> Expr {
    fun(Fun::Cos, a)
}
pub fn tan(a: Expr) -> Expr {
    fun(Fun::Tan, a)
}
pub fn exp(a: Expr) -> Expr {
    fun(Fun::Exp, a)
}
pub fn ln(a: Expr) -> Expr {
    fun(Fun::Log, a)
}
pub fn abs(a: Expr) -> Expr {
    fun(Fun::Abs, a)
}
/// log|a|
pub fn ln_abs(a: Expr) -> Expr {
    ln(abs(a))
}
pub fn apow(base: i128, u: Expr) -> Expr {
    Apow(qi(base), Box::new(u))
}
pub fn powi(b: Expr, n: i128) -> Expr {
    pow(b, qi(n))
}
pub fn recip(b: Expr) -> Expr {
    pow(b, qi(-1))
}
pub fn integral(f: Expr, v: char, lo: Expr, hi: Expr) -> Expr {
    Int(Box::new(f), v, Box::new(lo), Box::new(hi))
}

impl std::ops::Add for Expr {
    type Output = Expr;
    fn add(self, o: Expr) -> Expr {
        add(vec![self, o])
    }
}
impl std::ops::Sub for Expr {
    type Output = Expr;
    fn sub(self, o: Expr) -> Expr {
        add(vec![self, mul(vec![num(-1), o])])
    }
}
impl std::ops::Mul for Expr {
    type Output = Expr;
    fn mul(self, o: Expr) -> Expr {
        mul(vec![self, o])
    }
}
impl std::ops::Div for Expr {
    type Output = Expr;
    fn div(self, o: Expr) -> Expr {
        mul(vec![self, recip(o)])
    }
}
impl std::ops::Neg for Expr {
    type Output = Expr;
    fn neg(self) -> Expr {
        mul(vec![num(-1), self])
    }
}

/// Rebuild an expression through the smart constructors.
pub fn rebuild(e: &Expr, map: &dyn Fn(&Expr) -> Option<Expr>) -> Expr {
    if let Some(r) = map(e) {
        return r;
    }
    match e {
        Num(_) | Var(_) | Pi => e.clone(),
        Add(xs) => add(xs.iter().map(|y| rebuild(y, map)).collect()),
        Mul(xs) => mul(xs.iter().map(|y| rebuild(y, map)).collect()),
        Pow(b, p) => pow(rebuild(b, map), *p),
        Apow(a, u) => Apow(*a, Box::new(rebuild(u, map))),
        F(f, u) => fun(*f, rebuild(u, map)),
        Int(f, v, lo, hi) => integral((**f).clone(), *v, rebuild(lo, map), rebuild(hi, map))
            .with_integrand(|g| if map(&Var(*v)).is_some() { g.clone() } else { rebuild(g, map) }),
        Inv { f, v, lo, hi, arg } => Inv {
            f: f.clone(),
            v: *v,
            lo: lo.clone(),
            hi: hi.clone(),
            arg: Box::new(rebuild(arg, map)),
        },
    }
}

impl Expr {
    fn with_integrand(self, g: impl Fn(&Expr) -> Expr) -> Expr {
        match self {
            Int(f, v, lo, hi) => Int(Box::new(g(&f)), v, lo, hi),
            other => other,
        }
    }
    pub fn subs(&self, v: char, value: &Expr) -> Expr {
        rebuild(self, &|e| match e {
            Var(c) if *c == v => Some(value.clone()),
            _ => None,
        })
    }
    pub fn simplify(&self) -> Expr {
        rebuild(self, &|_| None)
    }
}

/// Distribute products and integer powers over sums.
pub fn expand(e: &Expr) -> Expr {
    match e {
        Add(xs) => add(xs.iter().map(expand).collect()),
        Mul(xs) => {
            let mut acc: Vec<Expr> = vec![one()];
            for f in xs {
                let f = expand(f);
                let parts = match &f {
                    Add(ys) => ys.clone(),
                    other => vec![other.clone()],
                };
                acc = acc.iter().flat_map(|a| parts.iter().map(move |p| mul(vec![a.clone(), p.clone()]))).collect();
            }
            add(acc)
        }
        Pow(b, p) if p.is_integer() && p.to_integer() >= 2 && matches!(**b, Add(_)) => {
            let terms = |e: &Expr| match e {
                Add(ys) => ys.clone(),
                other => vec![other.clone()],
            };
            let base = terms(&expand(b));
            let mut acc = base.clone();
            for _ in 1..p.to_integer() {
                let next: Vec<Expr> = acc.iter().flat_map(|a| base.iter().map(move |c| expand(&mul(vec![a.clone(), c.clone()])))).collect();
                acc = terms(&add(next));
            }
            add(acc)
        }
        Pow(b, p) => pow(expand(b), *p),
        F(f, u) => fun(*f, expand(u)),
        other => other.clone(),
    }
}

// ---------- numeric evaluation ----------

pub type Env<'a> = &'a [(char, f64)];

impl Expr {
    pub fn eval(&self, env: Env) -> f64 {
        match self {
            Num(v) => v.numer().to_f64().unwrap() / v.denom().to_f64().unwrap(),
            Var(c) => env.iter().rev().find(|(k, _)| k == c).map(|(_, v)| *v).unwrap_or(f64::NAN),
            Pi => std::f64::consts::PI,
            Add(xs) => xs.iter().map(|e| e.eval(env)).sum(),
            Mul(xs) => xs.iter().map(|e| e.eval(env)).product(),
            Pow(b, p) => {
                let base = b.eval(env);
                let pf = p.numer().to_f64().unwrap() / p.denom().to_f64().unwrap();
                if p.is_integer() {
                    base.powi(p.to_integer() as i32)
                } else if *p.denom() % 2 == 1 && base < 0.0 {
                    -(-base).powf(pf)
                } else {
                    base.powf(pf)
                }
            }
            Apow(a, u) => (a.numer().to_f64().unwrap() / a.denom().to_f64().unwrap()).powf(u.eval(env)),
            F(f, u) => {
                let v = u.eval(env);
                match f {
                    Fun::Sin => v.sin(),
                    Fun::Cos => v.cos(),
                    Fun::Tan => v.tan(),
                    Fun::Exp => v.exp(),
                    Fun::Log => {
                        if v > 0.0 {
                            v.ln()
                        } else {
                            f64::NAN
                        }
                    }
                    Fun::Abs => v.abs(),
                }
            }
            Int(f, v, lo, hi) => {
                let (a, b) = (lo.eval(env), hi.eval(env));
                let mut scope: Vec<(char, f64)> = env.to_vec();
                crate::quad::integrate(
                    &mut |s| {
                        scope.push((*v, s));
                        let r = f.eval(&scope);
                        scope.pop();
                        r
                    },
                    a,
                    b,
                )
            }
            Inv { f, v, lo, hi, arg } => {
                let target = arg.eval(env);
                let (mut a, mut b) = (lo.eval(env), hi.eval(env));
                let g = |s: f64| f.eval(&[(*v, s)]);
                let increasing = g(b) > g(a);
                for _ in 0..200 {
                    let m = 0.5 * (a + b);
                    if (g(m) < target) == increasing {
                        a = m
                    } else {
                        b = m
                    }
                }
                0.5 * (a + b)
            }
        }
    }
    pub fn at(&self, v: char, value: f64) -> f64 {
        self.eval(&[(v, value)])
    }
}

// ---------- derivative ----------

impl Expr {
    pub fn deriv(&self, v: char) -> Expr {
        match self {
            Num(_) | Pi => zero(),
            Var(c) => {
                if *c == v {
                    one()
                } else {
                    zero()
                }
            }
            Add(xs) => add(xs.iter().map(|e| e.deriv(v)).collect()),
            Mul(xs) => {
                let mut terms = Vec::new();
                for i in 0..xs.len() {
                    let d = xs[i].deriv(v);
                    if d.is_zero() {
                        continue;
                    }
                    let mut fs: Vec<Expr> = xs.clone();
                    fs[i] = d;
                    terms.push(mul(fs));
                }
                add(terms)
            }
            Pow(b, p) => mul(vec![Num(*p), pow((**b).clone(), p - Q::one()), b.deriv(v)]),
            Apow(a, u) => mul(vec![self.clone(), ln(Num(*a)), u.deriv(v)]),
            F(f, u) => {
                let du = u.deriv(v);
                let inner = (**u).clone();
                let outer = match f {
                    Fun::Sin => cos(inner),
                    Fun::Cos => -sin(inner),
                    Fun::Tan => powi(cos(inner), -2),
                    Fun::Exp => self.clone(),
                    Fun::Log => match &inner {
                        F(Fun::Abs, w) => return mul(vec![w.deriv(v), recip((**w).clone())]),
                        _ => recip(inner),
                    },
                    Fun::Abs => mul(vec![inner.clone(), recip(abs(inner))]),
                };
                mul(vec![outer, du])
            }
            Int(f, w, lo, hi) => {
                // d/dv ∫_lo^hi f(w) dw, with f free of v
                let upper = mul(vec![f.subs(*w, hi), hi.deriv(v)]);
                let lower = mul(vec![f.subs(*w, lo), lo.deriv(v)]);
                upper - lower
            }
            Inv { .. } => Num(Q::zero()),
        }
    }
}

// ---------- LaTeX ----------

fn tex_q(v: &Q) -> String {
    if v.is_negative() {
        return format!("-{}", tex_q(&-v));
    }
    if v.is_integer() {
        v.numer().to_string()
    } else {
        format!("\\frac{{{}}}{{{}}}", v.numer(), v.denom())
    }
}

fn tex_var(c: char) -> String {
    match c {
        'θ' => "\\theta".into(),
        other => other.to_string(),
    }
}

/// A function argument that can be written without parentheses: x, 2x, θ.
fn simple_arg(u: &Expr) -> bool {
    match u {
        Var(_) | Num(_) | Pi => true,
        Mul(xs) if xs.len() == 2 => matches!((&xs[0], &xs[1]), (Num(v), Var(_)) if v.is_integer() && v.is_positive()),
        _ => false,
    }
}

fn tex_fun_name(f: Fun) -> &'static str {
    match f {
        Fun::Sin => "\\sin",
        Fun::Cos => "\\cos",
        Fun::Tan => "\\tan",
        Fun::Log => "\\log",
        _ => "",
    }
}

fn tex_fun_arg(u: &Expr) -> String {
    if simple_arg(u) {
        format!(" {}", tex(u))
    } else {
        format!("\\left({}\\right)", tex(u))
    }
}

fn needs_paren_as_base(b: &Expr) -> bool {
    match b {
        Var(_) | Pi => false,
        Num(v) => v.is_negative() || !v.is_integer(),
        F(Fun::Abs, _) => false,
        _ => true,
    }
}

fn tex_factor(f: &Expr) -> String {
    match f {
        Add(_) => format!("\\left({}\\right)", tex(f)),
        _ => tex(f),
    }
}

fn tex_pow(b: &Expr, p: &Q) -> String {
    if p.is_negative() {
        return format!("\\frac{{1}}{{{}}}", tex_pow(b, &-p));
    }
    if *p == q(1, 2) {
        return format!("\\sqrt{{{}}}", tex(b));
    }
    if *p == q(1, 3) {
        return format!("\\sqrt[3]{{{}}}", tex(b));
    }
    if p.is_one() {
        return tex(b);
    }
    if p.is_integer() {
        let n = p.to_integer();
        return match b {
            F(f @ (Fun::Sin | Fun::Cos | Fun::Tan), u) => {
                format!("{}^{{{}}}{}", tex_fun_name(*f), n, tex_fun_arg(u))
            }
            _ if needs_paren_as_base(b) => format!("\\left({}\\right)^{{{}}}", tex(b), n),
            _ => format!("{}^{{{}}}", tex(b), n),
        };
    }
    if *p.denom() == 2 {
        let m = p.floor().to_integer();
        let lead = if m == 1 { tex_factor(b) } else { tex_pow(b, &qi(m)) };
        return format!("{} \\sqrt{{{}}}", lead, tex(b));
    }
    let base = if needs_paren_as_base(b) { format!("\\left({}\\right)", tex(b)) } else { tex(b) };
    format!("{}^{{{}}}", base, tex_q(p))
}

fn tex_mul(xs: &[Expr]) -> String {
    let (mut c, rest) = split_coeff(&Mul(xs.to_vec()));
    let mut sign = "";
    if c.is_negative() {
        sign = "-";
        c = -c;
    }
    let factors: Vec<Expr> = match rest {
        Mul(ys) => ys,
        one_factor if one_factor == one() => vec![],
        other => vec![other],
    };
    let mut top = Vec::new();
    let mut bottom = Vec::new();
    // powers of a variable first: 2x\cos x^2, not 2\cos x^2 x
    let mut factors = factors;
    factors.sort_by_key(|f| match f {
        Var(_) => 0,
        Pow(b, p) if matches!(**b, Var(_)) && p.is_positive() => 0,
        _ => 1,
    });
    for f in &factors {
        match f {
            Pow(b, p) if p.is_negative() => bottom.push(if -*p == Q::one() { tex_factor(b) } else { tex_pow(b, &-p) }),
            F(Fun::Exp, u) if matches!(**u, Num(c) if c.is_negative()) => {
                let Num(c) = **u else { unreachable!() };
                bottom.push(if -c == Q::one() { "e".to_string() } else { format!("e^{{{}}}", tex_q(&-c)) });
            }
            Num(_) => {}
            other => top.push(tex_factor(other)),
        }
    }
    let cn = *c.numer();
    let cd = *c.denom();
    if bottom.is_empty() && cd == 1 {
        let mut s = String::from(sign);
        if cn != 1 || top.is_empty() {
            s += &cn.to_string();
        }
        s += &top.join(" ");
        return s;
    }
    if bottom.is_empty() {
        // \frac{c x^2}{d} for one plain factor, else \frac{c}{d}(...)
        // (a fraction inside a log would become tiny on top of another fraction)
        let tall = factors.iter().any(|f| matches!(f, F(Fun::Log, _)) && tex(f).contains("\\frac"));
        let plain = !tall && ((top.len() == 1 && !matches!(factors[0], Add(_))) || (!factors.iter().any(|f| matches!(f, Add(_))) && !factors.iter().any(|f| f.has_any_var())));
        if plain {
            let numer = if cn == 1 { top.join(" ") } else { format!("{} {}", cn, top.join(" ")) };
            return format!("{}\\frac{{{}}}{{{}}}", sign, numer, cd);
        }
        return format!("{}\\frac{{{}}}{{{}}} {}", sign, cn, cd, top.join(" "));
    }
    let mut numer = String::new();
    if cn != 1 || top.is_empty() {
        numer += &cn.to_string();
    }
    let is_bottom = |f: &Expr| matches!(f, Pow(_, p) if p.is_negative()) || matches!(f, F(Fun::Exp, u) if matches!(**u, Num(c) if c.is_negative()));
    if cn == 1 && factors.iter().filter(|f| !is_bottom(f)).count() == 1 {
        // a single sum on top needs no parentheses inside \frac
        let only = factors.iter().find(|f| !is_bottom(f)).unwrap();
        numer += &tex(only);
    } else {
        numer += &top.join(" ");
    }
    let mut denom = Vec::new();
    if cd != 1 {
        denom.push(cd.to_string());
    }
    let lone_sum = factors.iter().filter(|f| is_bottom(f)).collect::<Vec<_>>();
    if cd == 1 && lone_sum.len() == 1 {
        if let Pow(b, p) = lone_sum[0] {
            if -*p == Q::one() {
                bottom = vec![tex(b)];
            }
        }
    }
    denom.extend(bottom);
    format!("{}\\frac{{{}}}{{{}}}", sign, numer, denom.join(" "))
}

pub fn tex(e: &Expr) -> String {
    match e {
        Num(v) => tex_q(v),
        Var(c) => tex_var(*c),
        Pi => "\\pi".into(),
        Add(xs) => {
            let mut s = String::new();
            for (i, term) in xs.iter().enumerate() {
                let (c, rest) = split_coeff(term);
                let negative = c.is_negative();
                let body = if rest == one() { tex_q(&c.abs()) } else { tex(&mul(vec![Num(c.abs()), rest])) };
                if i == 0 {
                    if negative {
                        s += "-";
                    }
                } else {
                    s += if negative { " - " } else { " + " };
                }
                s += &body;
            }
            s
        }
        Mul(xs) => tex_mul(xs),
        Pow(b, p) => tex_pow(b, p),
        Apow(a, u) => format!("{}^{{{}}}", tex_q(a), tex(u)),
        F(Fun::Exp, u) => {
            if **u == one() {
                "e".into()
            } else {
                format!("e^{{{}}}", tex(u))
            }
        }
        F(Fun::Abs, u) => format!("\\left|{}\\right|", tex(u)),
        F(Fun::Log, u) => match &**u {
            F(Fun::Abs, w) => format!("\\log\\left|{}\\right|", tex(w)),
            other => format!("\\log{}", tex_fun_arg(other)),
        },
        F(f, u) => format!("{}{}", tex_fun_name(*f), tex_fun_arg(u)),
        Int(f, v, lo, hi) => format!("\\int_{{{}}}^{{{}}} {} \\, d{}", tex(lo), tex(hi), tex_integrand(f), tex_var(*v)),
        Inv { arg, .. } => format!("f^{{-1}}\\left({}\\right)", tex(arg)),
    }
}

/// An integrand with parentheses when it is a sum.
pub fn tex_integrand(f: &Expr) -> String {
    match f {
        Add(_) => format!("\\left({}\\right)", tex(f)),
        _ => tex(f),
    }
}

// ---------- sympy text (for the independent audit) ----------

fn py_q(v: &Q) -> String {
    if v.is_integer() {
        format!("Integer({})", v.numer())
    } else {
        format!("Rational({}, {})", v.numer(), v.denom())
    }
}

pub fn sympy(e: &Expr) -> String {
    let var = |c: char| if c == 'θ' { "theta".to_string() } else { c.to_string() };
    match e {
        Num(v) => py_q(v),
        Var(c) => var(*c),
        Pi => "pi".into(),
        Add(xs) => format!("({})", xs.iter().map(sympy).collect::<Vec<_>>().join(" + ")),
        Mul(xs) => format!("({})", xs.iter().map(sympy).collect::<Vec<_>>().join("*")),
        Pow(b, p) => format!("(({})**{})", sympy(b), py_q(p)),
        Apow(a, u) => format!("(({})**({}))", py_q(a), sympy(u)),
        F(f, u) => {
            let name = match f {
                Fun::Sin => "sin",
                Fun::Cos => "cos",
                Fun::Tan => "tan",
                Fun::Exp => "exp",
                Fun::Log => "log",
                Fun::Abs => "Abs",
            };
            format!("{}({})", name, sympy(u))
        }
        Int(f, v, lo, hi) => format!("Integral({}, ({}, {}, {}))", sympy(f), var(*v), sympy(lo), sympy(hi)),
        Inv { f, v, lo, hi, arg } => {
            format!("InverseOf({}, {}, {}, {}, {})", sympy(f), var(*v), sympy(lo), sympy(hi), sympy(arg))
        }
    }
}

pub fn cmp_f64(a: f64, b: f64) -> Ordering {
    a.partial_cmp(&b).unwrap_or(Ordering::Equal)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn folds_and_prints() {
        let f = add(vec![mul(vec![num(3), powi(x(), 2)]), mul(vec![num(-4), x()]), num(1)]);
        assert_eq!(tex(&f), "3 x^{2} - 4 x + 1".replace("3 x", "3x").replace("4 x", "4x"));
        assert_eq!(tex(&sqrt(num(8))), "2 \\sqrt{2}".replace("2 \\", "2\\"));
        assert!(sin(mul(vec![rat(1, 3), pi()])).same(&mul(vec![rat(1, 2), sqrt(num(3))])));
        assert!(ln(num(12)).same(&add(vec![mul(vec![num(2), ln(num(2))]), ln(num(3))])));
        let v = (x() * exp(x())).deriv('x');
        assert!((v.at('x', 0.5) - 1.5 * 0.5f64.exp()).abs() < 1e-12);
    }
}

fn constant_rank(e: &Expr) -> (u8, i64) {
    let mut has_e = false;
    let mut has_pi = false;
    let mut has_log = false;
    let mut has_root = false;
    let mut degree = 0i64;
    e.walk(&mut |n| match n {
        F(Fun::Exp, u) => {
            has_e = true;
            degree = degree.max((u.eval(&[]) * 100.0) as i64);
        }
        Pi => has_pi = true,
        Pow(b, p) if matches!(**b, Pi) => degree = degree.max(p.to_integer() as i64 * 100),
        F(Fun::Log, _) => has_log = true,
        Pow(_, p) if !p.is_integer() => has_root = true,
        _ => {}
    });
    let rank = if has_e || has_pi {
        0
    } else if has_log {
        1
    } else if has_root {
        2
    } else {
        3
    };
    (rank, -degree)
}

/// A constant written with e and π terms first (highest power first), then
/// logs, then roots, then the rational part.
pub fn tidy(e: &Expr) -> Expr {
    let e = &merge_const_logs(e);
    match e {
        Add(xs) if !e.has_any_var() => {
            let mut v = xs.clone();
            v.sort_by_key(constant_rank);
            // avoid a leading minus sign when a positive term exists
            if split_coeff(&v[0]).0.is_negative() {
                if let Some(i) = v.iter().position(|t| split_coeff(t).0.is_positive()) {
                    let t = v.remove(i);
                    v.insert(0, t);
                }
            }
            Add(v)
        }
        other => other.clone(),
    }
}

fn gcd_i(a: i128, b: i128) -> i128 {
    if b == 0 {
        a.abs()
    } else {
        gcd_i(b, a % b)
    }
}

/// c₁log p₁ + c₂log p₂ + … (logs of rationals) → g·log R with one rational R.
pub fn merge_const_logs(e: &Expr) -> Expr {
    let Add(xs) = e else { return e.clone() };
    let mut logs: Vec<(Q, Q)> = Vec::new(); // (coefficient, argument)
    let mut rest = Vec::new();
    for term in xs {
        let (c, r) = split_coeff(term);
        match &r {
            F(Fun::Log, u) => match **u {
                Num(v) => logs.push((c, v)),
                _ => rest.push(term.clone()),
            },
            _ => rest.push(term.clone()),
        }
    }
    if logs.len() < 2 {
        return e.clone();
    }
    let num_g = logs.iter().fold(0i128, |g, (c, _)| gcd_i(g, *c.numer()));
    let den_l = logs.iter().fold(1i128, |l, (c, _)| l / gcd_i(l, *c.denom()) * c.denom());
    let mut g = q(num_g, den_l);
    if logs[0].0 < Q::zero() && logs.iter().all(|(c, _)| *c < Q::zero()) {
        g = -g;
    }
    let mut arg = Q::one();
    for (c, v) in &logs {
        let k = (c / g).to_integer();
        arg *= rational_pow_int(*v, k);
    }
    if arg < Q::one() && g > Q::zero() && logs.iter().any(|(c, _)| *c > Q::zero()) {
        // keep a positive coefficient: write log of a number above 1 with a minus sign
        g = -g;
        arg = arg.recip();
    }
    let mut out = vec![mul(vec![Num(g), F(Fun::Log, Box::new(Num(arg)))])];
    out.extend(rest);
    let merged = Add(out.clone());
    if out.len() == 1 {
        out.pop().unwrap()
    } else {
        merged
    }
}

/// Σ cᵢ log|uᵢ| → g·log(Π|uᵢ|^{cᵢ/g}); factors with even exponent lose |·|.
pub fn merge_logs(terms: &[(Q, Expr)]) -> Expr {
    let num_g = terms.iter().fold(0i128, |g, (c, _)| gcd_i(g, *c.numer()));
    let den_l = terms.iter().fold(1i128, |l, (c, _)| l / gcd_i(l, *c.denom()) * c.denom());
    let mut g = q(num_g, den_l);
    if terms.iter().all(|(c, _)| *c < Q::zero()) {
        g = -g;
    }
    let exps: Vec<i128> = terms.iter().map(|(c, _)| (c / g).to_integer()).collect();
    let all_odd = exps.iter().all(|k| k % 2 != 0);
    let mut top = Vec::new();
    let mut bottom = Vec::new();
    for ((_, u), k) in terms.iter().zip(&exps) {
        let base = if all_odd || k % 2 == 0 { u.clone() } else { F(Fun::Abs, Box::new(u.clone())) };
        let factor = if k.abs() == 1 { base } else { Pow(Box::new(base), qi(k.abs())) };
        if *k > 0 {
            top.push(factor)
        } else {
            bottom.push(factor)
        }
    }
    let mut factors = top;
    factors.extend(bottom.into_iter().map(|f| Pow(Box::new(f), qi(-1))));
    let mut arg = if factors.len() == 1 && !matches!(factors[0], Pow(_, ref p) if *p < Q::zero()) { factors.pop().unwrap() } else { Mul(factors) };
    if all_odd {
        arg = F(Fun::Abs, Box::new(arg));
    }
    let log = F(Fun::Log, Box::new(arg));
    if g == Q::one() {
        log
    } else {
        Mul(vec![Num(g), log])
    }
}
