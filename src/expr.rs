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
    fn has_int(&self) -> bool {
        let mut found = false;
        self.walk(&mut |e| found |= matches!(e, Int(..)));
        found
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

/// a or −a, whichever starts with a positive term: |1−x| is written |x−1|.
fn leading_positive(a: Expr) -> Expr {
    let Add(xs) = &a else { return a };
    let degree = |e: &Expr| match split_coeff(e).1 {
        Var(_) => qi(1),
        Pow(b, p) if matches!(*b, Var(_)) => p,
        r if r == one() => Q::zero(),
        _ => qi(-1),
    };
    if xs.iter().any(|e| degree(e) < Q::zero()) {
        return a;
    }
    let mut terms = xs.clone();
    terms.sort_by_key(|e| std::cmp::Reverse(degree(e)));
    if split_coeff(&terms[0]).0.is_negative() {
        return add(terms.into_iter().map(|e| mul(vec![num(-1), e])).collect());
    }
    a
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
            F(Fun::Abs, Box::new(leading_positive(a)))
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

/// A function argument that can be written without parentheses: x, 2x, θ, x/2.
fn simple_arg(u: &Expr) -> bool {
    match u {
        Var(_) | Num(_) | Pi => true,
        Mul(xs) if xs.len() == 2 => matches!((&xs[0], &xs[1]), (Num(v), Var(_)) if v.is_positive()),
        _ => false,
    }
}

/// Whether a formula is higher than one line of text.
fn tall(s: &str) -> bool {
    s.contains("\\frac") || s.contains("\\int")
}

/// Parentheses around a formula; braces when it holds parentheses itself, as
/// textbooks write them.
pub fn bracket(s: &str) -> String {
    let (l, r) = if s.contains("\\{") {
        ("[", "]")
    } else if s.contains('(') {
        ("\\{", "\\}")
    } else {
        ("(", ")")
    };
    if tall(s) {
        format!("\\left{l}{s}\\right{r}")
    } else {
        format!("{l}{s}{r}")
    }
}

fn bars(s: &str) -> String {
    if tall(s) || s.starts_with('-') {
        format!("\\left|{s}\\right|")
    } else {
        format!("|{s}|")
    }
}

/// Hand-written TeX brought to the same style: \left and \right are dropped
/// around content that is not tall, a pair holding parentheses becomes braces,
/// and sin, cos, tan, log of one simple argument lose their parentheses.
pub fn plain_brackets(s: &str) -> String {
    // (text before the pair, its opening delimiter)
    let mut open: Vec<(String, &str)> = Vec::new();
    let mut out = String::new();
    let mut rest = s;
    const DELIMITERS: [&str; 7] = ["\\{", "\\}", "(", ")", "[", "]", "|"];
    let delimiter = |t: &str| DELIMITERS.iter().copied().chain(["."]).find(|d| t.starts_with(d));
    while let Some(c) = rest.chars().next() {
        if let Some((after, d)) = rest.strip_prefix("\\left").and_then(|a| delimiter(a).map(|d| (a, d))) {
            open.push((std::mem::take(&mut out), d));
            rest = &after[d.len()..];
        } else if let Some((after, d)) = rest.strip_prefix("\\right").and_then(|a| delimiter(a).map(|d| (a, d))) {
            rest = &after[d.len()..];
            let Some((before, l)) = open.pop() else {
                out += "\\right";
                out += d;
                continue;
            };
            let inside = std::mem::replace(&mut out, before);
            out += &pair(&out, l, &inside, d, rest);
        } else {
            out.push(c);
            rest = &rest[c.len_utf8()..];
        }
    }
    while let Some((before, l)) = open.pop() {
        out = format!("{before}\\left{l}{out}");
    }
    out
}

/// One pair of `plain_brackets`, between the text `before` and `after` it.
fn pair(before: &str, l: &str, inside: &str, r: &str, after: &str) -> String {
    let high = tall(inside) || inside.contains("\\sum") || inside.contains("\\begin") || inside.contains("\\dfrac");
    let matched = matches!((l, r), ("(", ")") | ("\\{", "\\}") | ("|", "|"));
    if !matched {
        return format!("\\left{l}{inside}\\right{r}");
    }
    let head = before.trim_end();
    let function = ["\\sin", "\\cos", "\\tan", "\\log"].iter().any(|f| {
        let head = match head.strip_suffix('}').and_then(|h| h.rsplit_once("^{")) {
            Some((h, _)) => h,
            None => head,
        };
        head.ends_with(f)
    });
    if l == "(" && function {
        let next = after.trim_start();
        let closed = next.is_empty()
            || ["+", "-", "=", ",", ")", "}", "&", "$", "\\quad", "\\,", "\\right", "\\}"].iter().any(|p| next.starts_with(p));
        let arg = inside.trim();
        let core = arg.strip_prefix('{').and_then(|a| a.strip_suffix('}')).unwrap_or(arg);
        let letter = core.trim_start_matches(|c: char| c.is_ascii_digit());
        let simple = !core.is_empty() && matches!(letter, "" | "x" | "t" | "u" | "v" | "y" | "\\theta" | "\\pi");
        if closed && (simple || lone_fraction(arg) && arg.matches("\\frac").count() == 1) {
            return format!("{}{arg}", if before.ends_with(' ') { "" } else { " " });
        }
    }
    // f(g(x)) keeps its parentheses
    let applied = head.chars().last().is_some_and(|c| c.is_ascii_alphabetic() || c == '\'') && !function;
    let (l, r) = if l == "(" && inside.contains('(') && !inside.contains("\\{") && !applied { ("\\{", "\\}") } else { (l, r) };
    if high || l == "|" && inside.trim_start().starts_with('-') {
        format!("\\left{l}{inside}\\right{r}")
    } else {
        format!("{l}{inside}{r}")
    }
}

/// One square root and nothing else: cos √x.
fn lone_root(s: &str) -> bool {
    let Some(rest) = s.strip_prefix("\\sqrt{") else { return false };
    let mut depth = 1;
    for (i, c) in rest.char_indices() {
        depth += (c == '{') as i32 - (c == '}') as i32;
        if depth == 0 {
            return i + 1 == rest.len();
        }
    }
    false
}

/// One fraction and nothing else.
fn lone_fraction(s: &str) -> bool {
    let Some(rest) = s.strip_prefix("\\frac") else { return false };
    let (mut depth, mut groups) = (0, 0);
    for (i, c) in rest.char_indices() {
        match c {
            '{' => depth += 1,
            '}' => {
                depth -= 1;
                groups += (depth == 0) as i32;
            }
            _ => {}
        }
        if groups == 2 {
            return i + 1 == rest.len();
        }
    }
    false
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
    let s = tex_in(u);
    if simple_arg(u) || lone_fraction(&s) || lone_root(&s) {
        format!(" {s}")
    } else {
        bracket(&s)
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
        Add(_) => bracket(&tex_in(f)),
        _ => tex(f),
    }
}

fn tex_pow(b: &Expr, p: &Q) -> String {
    if p.is_negative() {
        return format!("\\frac{{1}}{{{}}}", tex_pow(b, &-p));
    }
    if p.is_one() {
        return tex(b);
    }
    let base = if needs_paren_as_base(b) { bracket(&tex_in(b)) } else { tex(b) };
    if p.is_integer() {
        let n = p.to_integer();
        return match b {
            F(f @ (Fun::Sin | Fun::Cos | Fun::Tan), u) => {
                format!("{}^{{{}}}{}", tex_fun_name(*f), n, tex_fun_arg(u))
            }
            _ => format!("{base}^{{{n}}}"),
        };
    }
    // above 1 and of a long base, textbooks keep the exponent: (1 + 1/x^3)^{4/3}
    if *p > Q::one() {
        let s = tex(b);
        if tall(&s) || s.contains("\\sqrt") || s.contains("\\log") || matches!(b, Add(xs) if xs.len() >= 3) {
            return format!("{base}^{{{}}}", tex_q(p));
        }
    }
    // x^{m + r/n} = x^m times the n-th root of x^r
    let (n, m) = (*p.denom(), p.floor().to_integer());
    let r = p.numer() - m * n;
    let inside = if r == 1 { tex_in(b) } else { tex_pow(b, &qi(r)) };
    let root = if n == 2 { format!("\\sqrt{{{inside}}}") } else { format!("\\sqrt[{n}]{{{inside}}}") };
    match m {
        0 => root,
        1 => format!("{} {root}", tex_factor(b)),
        _ => format!("{} {root}", tex_pow(b, &qi(m))),
    }
}

/// The place of a factor in a product: roots, π, other constants, powers of
/// the variable, x^x, polynomials in brackets, exponentials, the rest and at
/// the end a constant logarithm.
fn factor_rank(f: &Expr) -> u8 {
    match f {
        _ if !f.has_any_var() => match f {
            Pow(b, _) if matches!(**b, Num(_)) => 0,
            Pi => 1,
            Pow(b, _) if matches!(**b, Pi) => 1,
            Add(_) => 3,
            // "x log 2": log 2 x would read as log 2x
            F(Fun::Log, _) => 9,
            _ => 2,
        },
        Var(_) => 4,
        Pow(b, p) if matches!(**b, Var(_)) && (p.is_positive() || p.is_integer()) => 4,
        // x^x (log x + 1)
        F(Fun::Exp, u) if tex_general_power(u).is_some() => 5,
        // (x^2 + 1) e^x, but e^x (log x + 1/x^2) and e^x tan x
        _ if matches!(base_exp(f).0, Add(_)) && degree(f).is_some() => 6,
        F(Fun::Exp, _) | Apow(..) => 7,
        // sin^2 x log(sin x)
        _ if matches!(base_exp(f).0, F(Fun::Log, u) if !matches!(*u, Var(_))) => 9,
        _ => 8,
    }
}

/// A rational, a square root of one, or a product of these.
fn surd(e: &Expr) -> bool {
    match e {
        Num(_) => true,
        Pow(b, p) => matches!(**b, Num(_)) && !p.is_integer(),
        Mul(xs) => xs.iter().all(surd),
        _ => false,
    }
}

/// Whether `top` is u - c and `below` is c + u for a positive number c: the
/// denominator is then written u + c beside it.
fn conjugate(top: &Expr, below: &[Expr]) -> bool {
    let Add(terms) = top else { return false };
    terms.len() == 2
        && below.iter().any(|c| matches!(c, Num(c) if c.is_positive() && terms.contains(&Num(-c))))
        && below.iter().any(|u| u.has_any_var() && terms.contains(u))
}

fn tex_mul(xs: &[Expr]) -> String {
    let (mut c, rest) = split_coeff(&Mul(xs.to_vec()));
    let mut sign = "";
    if c.is_negative() {
        sign = "-";
        c = -c;
    }
    let mut factors: Vec<Expr> = match rest {
        Mul(ys) => ys,
        one_factor if one_factor == one() => vec![],
        other => vec![other],
    };
    // a sum of negative terms gives its sign to the whole product: -x/(x + 1)
    for f in factors.iter_mut() {
        let (base, p) = base_exp(f);
        if p.is_integer() && all_negative(&base) {
            let turned = negated(&base);
            *f = if p.is_one() { turned } else { Pow(Box::new(turned), p) };
            if p.to_integer() % 2 != 0 {
                sign = if sign.is_empty() { "-" } else { "" };
            }
        }
    }
    // -(2 cos x - 3 sin x) is written (3 sin x - 2 cos x)
    if sign == "-" {
        if let Some(f) = factors.iter_mut().find(|f| matches!(f, Add(t) if t.len() == 2 && negative(&t[0]) != negative(&t[1]))) {
            *f = negated(f);
            sign = "";
        }
    }
    // (x^2/2 + 1/2) e^x is written (x^2 + 1) e^x / 2
    for f in factors.iter_mut() {
        let (base, p) = base_exp(f);
        let Add(terms) = &base else { continue };
        // only numbers are gathered: x - 1/(2x) stays as it is
        let divided = |t: &Expr| match split_coeff(t).1 {
            Mul(fs) => fs.iter().any(|f| matches!(f, Pow(_, p) if p.is_negative())),
            one => matches!(one, Pow(_, p) if p.is_negative()),
        };
        if p != Q::one() && p != -Q::one() || base.has_int() || terms.iter().any(divided) {
            continue;
        }
        let common = terms.iter().fold(1, |l, t| {
            let d = *split_coeff(t).0.denom();
            l / gcd_i(l, d) * d
        });
        if common > 1 {
            let whole = Add(terms.iter().map(|t| mul(vec![num(common), t.clone()])).collect());
            *f = if p.is_one() {
                c /= qi(common);
                whole
            } else {
                c *= qi(common);
                Pow(Box::new(whole), p)
            };
        }
    }
    // -1/(sin x - cos x) is written 1/(cos x - sin x)
    if sign == "-" {
        let difference = |f: &&mut Expr| {
            matches!(&**f, Pow(b, p) if p.is_negative() && matches!(&**b, Add(t) if t.len() == 2
                && negative(&t[0]) != negative(&t[1]) && t.iter().all(|t| degree(t).is_none())))
        };
        if let Some(f) = factors.iter_mut().find(difference) {
            let (base, p) = base_exp(f);
            *f = Pow(Box::new(negated(&base)), p);
            sign = "";
        }
    }
    factors.sort_by_key(factor_rank);
    let below = |f: &Expr| matches!(f, Pow(_, p) if p.is_negative()) || matches!(f, F(Fun::Exp, u) if matches!(**u, Num(c) if c.is_negative()));
    let (bottom, top): (Vec<Expr>, Vec<Expr>) = factors.into_iter().filter(|f| f.is_num().is_none()).partition(below);
    let (cn, cd) = (*c.numer(), *c.denom());
    // "2 x (x + 1)": the coefficient 1 is written only when nothing follows
    let product = |c: i128, fs: &[Expr]| -> String {
        if c == 1 && fs.len() == 1 {
            return tex_in(&fs[0]);
        }
        let body = fs.iter().map(tex_factor).collect::<Vec<_>>().join(" ");
        if c != 1 || fs.is_empty() {
            format!("{c}{body}")
        } else {
            body
        }
    };
    // (1 + √5)/2: a rational times a sum of surds is one fraction
    if let ([Add(terms)], true, true) = (&top[..], bottom.is_empty(), cd != 1) {
        if terms.iter().all(surd) {
            let sum = tex_in(&top[0]);
            let numerator = if cn == 1 { sum } else { format!("{cn}{}", bracket(&sum)) };
            return format!("{sign}\\frac{{{numerator}}}{{{cd}}}");
        }
    }
    if bottom.is_empty() && cd == 1 {
        let body = if cn == 1 && top.len() == 1 { tex_factor(&top[0]) } else { product(cn, &top) };
        return format!("{sign}{body}");
    }
    if bottom.is_empty() {
        // what belongs on the fraction: a root, π or a power of e; or a single power of the variable
        let on = match top.first() {
            Some(f) if factor_rank(f) <= 1 || matches!(f, F(Fun::Exp, _)) && !f.has_any_var() => 1,
            Some(Var(_)) if top.len() == 1 => 1,
            Some(Pow(b, p)) if top.len() == 1 && matches!(**b, Var(_)) && p.is_integer() => 1,
            _ => 0,
        };
        let tail = top[on..].iter().map(tex_factor).collect::<Vec<_>>().join(" ");
        return format!("{sign}\\frac{{{}}}{{{cd}}}{}{tail}", product(cn, &top[..on]), if tail.is_empty() { "" } else { " " });
    }
    let bottom: Vec<Expr> = bottom
        .into_iter()
        .map(|f| match f {
            Pow(b, p) => if -p == Q::one() { *b } else { Pow(b, -p) },
            F(Fun::Exp, u) => fun(Fun::Exp, -*u),
            other => other,
        })
        .collect();
    // a fraction inside a function stays off the numerator, where it would be
    // tiny, unless the denominator has one too: cos(x + π/6)/sin(x + π/6)
    let function = |f: &Expr| matches!(f, F(..)) || matches!(f, Add(terms) if terms.iter().any(|t| matches!(split_coeff(t).1, F(..))));
    let deep = bottom.iter().any(|f| function(f) && tex(f).contains("\\frac"));
    let high = |f: &Expr| !deep && function(f) && tex(f).contains("\\frac");
    let (after, on): (Vec<Expr>, Vec<Expr>) = top.into_iter().partition(high);
    let tail = after.iter().map(|f| format!(" {}", tex_factor(f))).collect::<String>();
    let denominator = match (&on[..], &bottom[..]) {
        ([top], [Add(below)]) if cd == 1 && below.len() == 2 && conjugate(top, below) => {
            let at = below.iter().position(|t| t.has_any_var()).unwrap_or(0);
            format!("{} + {}", tex(&below[at]), tex(&below[1 - at]))
        }
        _ => product(cd, &bottom),
    };
    format!("{sign}\\frac{{{}}}{{{denominator}}}{tail}", product(cn, &on))
}

/// u for e^{u} = b^{v} when u = v log b: x^x, x^{log x}, (1+1/x)^x.
fn tex_general_power(u: &Expr) -> Option<String> {
    let (b, v) = match u {
        Pow(l, p) if *p == qi(2) => match &**l {
            F(Fun::Log, b) => ((**b).clone(), (**l).clone()),
            _ => return None,
        },
        Mul(fs) => {
            let i = fs.iter().position(|f| matches!(f, F(Fun::Log, _)))?;
            let F(Fun::Log, b) = &fs[i] else { unreachable!() };
            let mut rest = fs.clone();
            rest.remove(i);
            ((**b).clone(), mul(rest))
        }
        _ => return None,
    };
    if !v.has_any_var() || matches!(b, F(Fun::Abs, _)) {
        return None;
    }
    let base = if needs_paren_as_base(&b) { bracket(&tex_in(&b)) } else { tex(&b) };
    Some(format!("{base}^{{{}}}", tex(&v)))
}

/// Whether the term is written with a minus sign: that of its coefficient and
/// of the sums in it whose terms are all negative.
fn negative(term: &Expr) -> bool {
    let (c, rest) = split_coeff(term);
    let factors = match &rest {
        Mul(fs) => fs.as_slice(),
        one => std::slice::from_ref(one),
    };
    factors.iter().fold(c.is_negative(), |sign, f| {
        let (base, p) = base_exp(f);
        sign ^ (p.is_integer() && p.to_integer() % 2 != 0 && all_negative(&base))
    })
}

fn all_negative(e: &Expr) -> bool {
    matches!(e, Add(terms) if terms.iter().all(negative))
}

fn negated(e: &Expr) -> Expr {
    match e {
        Add(terms) => Add(terms.iter().map(|t| mul(vec![num(-1), t.clone()])).collect()),
        other => mul(vec![num(-1), other.clone()]),
    }
}

/// The degree of a polynomial in the letters; None for anything else.
fn degree(e: &Expr) -> Option<i128> {
    match e {
        Num(_) | Pi => Some(0),
        Var(_) => Some(1),
        _ if !e.has_any_var() => Some(0),
        Add(xs) => xs.iter().try_fold(0, |d, x| Some(d.max(degree(x)?))),
        Mul(xs) => xs.iter().try_fold(0, |d, x| Some(d + degree(x)?)),
        Pow(b, p) if p.is_integer() && p.is_positive() => Some(degree(b)? * p.to_integer()),
        _ => None,
    }
}

fn exponential(e: &Expr) -> bool {
    match e {
        F(Fun::Exp, u) | Apow(_, u) => u.has_any_var(),
        Mul(xs) => xs.iter().any(exponential),
        Pow(b, _) => exponential(b),
        _ => false,
    }
}

/// Some(true) for c cos^n u, Some(false) for c sin^n u.
fn pure_trig(term: &Expr) -> Option<bool> {
    let rest = split_coeff(term).1;
    match base_exp(&rest).0 {
        F(Fun::Sin, _) => Some(false),
        F(Fun::Cos, _) => Some(true),
        _ => None,
    }
}

/// Puts the terms picked by `pick` in the order of `key`, in the places they hold.
fn sort_places<K: Ord>(v: &mut [Expr], pick: impl Fn(&Expr) -> bool, key: impl Fn(&Expr) -> K) {
    let places: Vec<usize> = (0..v.len()).filter(|i| pick(&v[*i])).collect();
    let mut picked: Vec<Expr> = places.iter().map(|i| v[*i].clone()).collect();
    picked.sort_by_key(|t| key(t));
    for (i, t) in places.into_iter().zip(picked) {
        v[i] = t;
    }
}

/// -cos x + 2/3 cos^3 x - 1/5 cos^5 x: three or more powers of one function,
/// with the exponents rising or falling.
fn series_of_powers(v: &[Expr]) -> bool {
    let powers: Option<Vec<(Expr, Q)>> = v
        .iter()
        .map(|t| {
            let (base, p) = base_exp(&split_coeff(t).1);
            matches!(base, F(..)).then_some((base, p))
        })
        .collect();
    let Some(powers) = powers else { return false };
    powers.len() >= 3
        && powers.iter().all(|(b, _)| *b == powers[0].0)
        && (powers.windows(2).all(|w| w[0].1 < w[1].1) || powers.windows(2).all(|w| w[0].1 > w[1].1))
}

/// -x^2 cos 2x/2 + x sin 2x/2 + cos 2x/4: polynomial times sine or cosine, the
/// higher power first.
fn falling_times_trig(v: &[Expr]) -> bool {
    let power = |t: &Expr| {
        let rest = split_coeff(t).1;
        let factors = match rest {
            Mul(fs) => fs,
            one => vec![one],
        };
        let (mut k, mut trig) = (0, 0);
        for f in &factors {
            match f {
                F(Fun::Sin | Fun::Cos, _) => trig += 1,
                Var(_) => k += 1,
                Pow(b, p) if matches!(**b, Var(_)) && p.is_integer() && p.is_positive() => k += p.to_integer(),
                _ => return None,
            }
        }
        (trig == 1).then_some(k)
    };
    let Some(powers) = v.iter().map(power).collect::<Option<Vec<i128>>>() else { return false };
    powers.windows(2).all(|w| w[0] >= w[1]) && powers.first() > powers.last()
}

/// tan^4 x - tan^2 x - 2, tan^2 x + 2: a constant and powers of one function,
/// falling, when the highest power is at least 2 and is added. 1 + tan^2 x
/// stays.
fn falling_powers(v: &[Expr]) -> Option<Vec<Expr>> {
    let (constant, mut powers): (Vec<&Expr>, Vec<(Expr, Q, &Expr)>) = (
        v.iter().filter(|t| t.is_num().is_some()).collect(),
        v.iter()
            .filter(|t| t.is_num().is_none())
            .map(|t| {
                let (base, p) = base_exp(&split_coeff(t).1);
                (base, p, t)
            })
            .collect(),
    );
    let [constant] = constant[..] else { return None };
    powers.sort_by_key(|(_, p, _)| std::cmp::Reverse(*p));
    let (base, top, first) = powers.first()?;
    let one_function = matches!(base, F(..)) && powers.iter().all(|(b, p, _)| b == base && p.is_integer() && p.is_positive());
    if !one_function || *top < qi(2) || negative(first) || (powers.len() == 1 && *constant == one()) {
        return None;
    }
    Some(powers.into_iter().map(|(_, _, t)| t.clone()).chain([constant.clone()]).collect())
}

/// The order in which the terms of a sum are written. The builder's order is
/// kept except: polynomial terms go by falling degree; a positive constant
/// leads 1 + cos x and 1 + log x; sin stands before cos; a sum does not begin
/// with a minus sign when a positive term can lead. `enclosed` tells that the
/// sum stands under a root, in brackets or on a fraction.
fn written_order(xs: &[Expr], enclosed: bool) -> Vec<Expr> {
    let mut v = xs.to_vec();
    if v.iter().any(Expr::has_int) {
        return v;
    }
    if let Some(falling) = falling_powers(&v) {
        return falling;
    }
    if v.iter().any(|t| t.has_any_var()) {
        if v.iter().any(|t| exponential(t) || degree(t).is_some_and(|d| d > 0)) {
            // a subtracted sum stays where it was written: x - (x^2 + x)
            let movable = |t: &Expr| degree(t).is_some() && !(negative(t) && matches!(base_exp(&split_coeff(t).1).0, Add(_)));
            sort_places(&mut v, movable, |t| std::cmp::Reverse(degree(t)));
        } else {
            v.sort_by_key(|t| t.has_any_var() || negative(t));
        }
    }
    if v.iter().all(|t| pure_trig(t).is_none() || !negative(t)) {
        sort_places(&mut v, |t| pure_trig(t).is_some(), pure_trig);
    }
    if !enclosed && negative(&v[0]) && (series_of_powers(&v) || falling_times_trig(&v)) {
        return v;
    }
    if negative(&v[0]) {
        // -x^2 + 2x + 3 is written from the constant, 3 + 2x - x^2; -x^2 + 3x
        // standing alone keeps falling degrees, but is 3x - x^2 under a root
        // or in brackets
        let polynomial = v.iter().all(|t| degree(t).is_some());
        if polynomial && v.last().is_some_and(|t| !t.has_any_var() && !negative(t)) {
            v.reverse();
        } else if let Some(i) = v.iter().position(|t| !negative(t)).filter(|_| enclosed || !polynomial) {
            let first = v.remove(i);
            v.insert(0, first);
        }
    }
    v
}

fn tex_sum(xs: &[Expr], enclosed: bool) -> String {
    let mut s = String::new();
    for (i, term) in written_order(xs, enclosed).iter().enumerate() {
        let (c, rest) = split_coeff(term);
        let negative = negative(term);
        let body = if rest == one() {
            tex_q(&c.abs())
        } else if c.is_negative() && c.abs().is_one() && matches!(rest, Add(_)) {
            bracket(&tex_in(&if all_negative(&rest) { negated(&rest) } else { rest }))
        } else {
            let body = tex(&mul(vec![Num(c.abs()), rest]));
            body.strip_prefix('-').map(str::to_string).unwrap_or(body)
        };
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

/// `tex` of a formula that something encloses.
pub fn tex_in(e: &Expr) -> String {
    match e {
        Add(xs) => tex_sum(xs, true),
        _ => tex(e),
    }
}

pub fn tex(e: &Expr) -> String {
    match e {
        Num(v) => tex_q(v),
        Var(c) => tex_var(*c),
        Pi => "\\pi".into(),
        Add(xs) => tex_sum(xs, false),
        Mul(xs) => tex_mul(xs),
        Pow(b, p) => tex_pow(b, p),
        Apow(a, u) => format!("{}^{{{}}}", tex_q(a), tex(u)),
        F(Fun::Exp, u) => {
            if **u == one() {
                "e".into()
            } else {
                tex_general_power(u).unwrap_or_else(|| format!("e^{{{}}}", tex(u)))
            }
        }
        F(Fun::Abs, u) => bars(&tex(u)),
        F(Fun::Log, u) => match &**u {
            F(Fun::Abs, w) => format!("\\log{}", bars(&tex(w))),
            other => format!("\\log{}", tex_fun_arg(other)),
        },
        F(f, u) => format!("{}{}", tex_fun_name(*f), tex_fun_arg(u)),
        Int(f, v, lo, hi) => format!("\\int_{{{}}}^{{{}}} {} \\, d{}", tex(lo), tex(hi), tex_integrand(f), tex_var(*v)),
        Inv { arg, .. } => format!("f^{{-1}}{}", bracket(&tex(arg))),
    }
}

/// An integrand with parentheses when it is a sum.
pub fn tex_integrand(f: &Expr) -> String {
    match f {
        _ if all_negative(f) => format!("-{}", tex_integrand(&negated(f))),
        Add(_) => bracket(&tex_in(f)),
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
    fn writes_as_textbooks_do() {
        let l = |u: Expr| ln(u);
        let x2 = || powi(x(), 2);
        let s = add(vec![x2(), num(1)]);
        for (e, want) in [
            (rat(1, 2) * l(s.clone()), "\\frac{1}{2} \\log(x^{2} + 1)"),
            (rat(1, 2) * x2(), "\\frac{x^{2}}{2}"),
            (rat(3, 4) * x(), "\\frac{3x}{4}"),
            (rat(2, 3) * pow(x(), q(3, 2)), "\\frac{2}{3} x \\sqrt{x}"),
            (rat(1, 4) * pi(), "\\frac{\\pi}{4}"),
            (rat(1, 9) * sqrt(num(3)) * pi(), "\\frac{\\sqrt{3}}{9} \\pi"),
            (rat(1, 2) * pi() * l(num(2)), "\\frac{\\pi}{2} \\log 2"),
            (rat(1, 2) * sin(num(2) * x()), "\\frac{1}{2} \\sin 2x"),
            (tan(rat(1, 2) * x()), "\\tan \\frac{x}{2}"),
            (ln_abs(num(1) - x()), "\\log|x - 1|"),
            (ln_abs((x() + num(1)) / (x() + num(2))), "\\log\\left|\\frac{x + 1}{x + 2}\\right|"),
            (l(s.clone() / x2()), "\\log \\frac{x^{2} + 1}{x^{2}}"),
            (rat(1, 2) * add(vec![x() * sqrt(s.clone()), l(x() + sqrt(s.clone()))]), "\\frac{1}{2} \\{x \\sqrt{x^{2} + 1} + \\log(x + \\sqrt{x^{2} + 1})\\}"),
            (pow(s.clone(), q(2, 3)), "\\sqrt[3]{(x^{2} + 1)^{2}}"),
            (pow(s.clone(), q(4, 3)), "(x^{2} + 1) \\sqrt[3]{x^{2} + 1}"),
            (x() * l(x()) / (x() + num(1)), "\\frac{x \\log x}{x + 1}"),
            (num(2) * (x() + num(1)) / x(), "\\frac{2(x + 1)}{x}"),
            (-(x() / s.clone()), "-\\frac{x}{x^{2} + 1}"),
            (exp(powi(l(x()), 2)), "x^{\\log x}"),
            (exp(l(x()) / x()), "x^{\\frac{1}{x}}"),
            (exp(x() * l(num(1) + recip(x()))), "\\left(1 + \\frac{1}{x}\\right)^{x}"),
            (powi(l(x()), 2), "(\\log x)^{2}"),
            // the order of terms
            (cos(x()) + num(1), "1 + \\cos x"),
            (num(1) - sin(x()), "1 - \\sin x"),
            (sqrt(s.clone()) + num(1), "1 + \\sqrt{x^{2} + 1}"),
            (l(x()) + num(1), "1 + \\log x"),
            (num(1) - tan(x()), "1 - \\tan x"),
            (num(1) + x2(), "x^{2} + 1"),
            (num(1) + x(), "x + 1"),
            (exp(x()) + num(1), "e^{x} + 1"),
            (-sin(x()) + cos(x()), "\\cos x - \\sin x"),
            (cos(x()) + sin(x()), "\\sin x + \\cos x"),
            (-x2() + num(4), "4 - x^{2}"),
            (-x2() + num(2) * x() + num(3), "3 + 2x - x^{2}"),
            (-x2() + num(3) * x(), "-x^{2} + 3x"),
            (sqrt(-x2() + num(3) * x()), "\\sqrt{3x - x^{2}}"),
            (x() + x2() + num(1), "x^{2} + x + 1"),
            (num(-1) + sqrt(num(2)), "\\sqrt{2} - 1"),
            (rat(1, 2) * x2() * l(x()) - rat(1, 4) * x2(), "\\frac{1}{2} x^{2} \\log x - \\frac{x^{2}}{4}"),
            // powers with a fraction in the exponent
            (pow(num(1) + recip(powi(x(), 3)), q(4, 3)), "\\left(1 + \\frac{1}{x^{3}}\\right)^{\\frac{4}{3}}"),
            (
                pow(num(2) * powi(x(), 6) + num(3) * powi(x(), 4) + num(6) * x2(), q(3, 2)),
                "(2x^{6} + 3x^{4} + 6x^{2})^{\\frac{3}{2}}",
            ),
            (pow(x() + num(1), q(3, 2)), "(x + 1) \\sqrt{x + 1}"),
            (l(num(2)) * x(), "x \\log 2"),
            (x() - (x2() + x()), "x - (x^{2} + x)"),
            (cos(sqrt(x())), "\\cos \\sqrt{x}"),
            // no bracket begins with a minus sign
            (
                mul(vec![rat(1, 2), exp(-x()), add(vec![-x() * sin(x()), -x() * cos(x()), -cos(x())])]),
                "-\\frac{1}{2} e^{-x} (x \\sin x + x \\cos x + \\cos x)",
            ),
            (x2() + mul(vec![x(), add(vec![-x(), num(-1)])]), "x^{2} - x (x + 1)"),
            // the common denominator of a bracket stands in front
            (
                -(rat(1, 2) * x2() + rat(1, 2)) * exp(-x2()),
                "-\\frac{1}{2} (x^{2} + 1) e^{-x^{2}}",
            ),
            (
                (rat(1, 2) * x2() - rat(3, 2) * x() + rat(3, 4)) * exp(num(2) * x()),
                "\\frac{1}{4} (2x^{2} - 6x + 3) e^{2x}",
            ),
            (exp(x()) * (x() - rat(1, 2) * recip(x())), "e^{x} \\left(x - \\frac{1}{2x}\\right)"),
            // -1 over a difference turns the difference round
            (-recip(sin(x()) - cos(x())), "\\frac{1}{\\cos x - \\sin x}"),
            // powers of one function, and the higher power times trig first
            (
                add(vec![-cos(x()), rat(2, 3) * powi(cos(x()), 3), rat(-1, 5) * powi(cos(x()), 5)]),
                "-\\cos x + \\frac{2}{3} \\cos^{3} x - \\frac{1}{5} \\cos^{5} x",
            ),
            (
                add(vec![rat(-1, 2) * x2() * cos(x()), x() * sin(x()), cos(x())]),
                "-\\frac{1}{2} x^{2} \\cos x + x \\sin x + \\cos x",
            ),
            // surds over one denominator
            (rat(1, 2) * add(vec![num(1), sqrt(num(5))]), "\\frac{1 + \\sqrt{5}}{2}"),
            (rat(1, 2) * add(vec![sqrt(num(3)), sqrt(num(7))]), "\\frac{\\sqrt{3} + \\sqrt{7}}{2}"),
            // where the exponential stands
            (exp(x()) * add(vec![x2(), num(1)]) * powi(x() + num(1), -2), "\\frac{(x^{2} + 1) e^{x}}{(x + 1)^{2}}"),
            (exp(x()) * add(vec![x(), num(-1)]) / (x() + num(1)), "\\frac{(x - 1) e^{x}}{x + 1}"),
            (add(vec![l(x()), recip(x2())]) * exp(x()), "e^{x} \\left(\\log x + \\frac{1}{x^{2}}\\right)"),
            (tan(x()) * exp(x()), "e^{x} \\tan x"),
            (add(vec![x(), -recip(cos(x()))]) * exp(sin(x())), "e^{\\sin x} \\left(x - \\frac{1}{\\cos x}\\right)"),
            (add(vec![l(x()), num(1)]) * exp(x() * l(x())), "x^{x} (1 + \\log x)"),
            (
                (sqrt(x() + num(1)) - num(1)) / (sqrt(x() + num(1)) + num(1)),
                "\\frac{\\sqrt{x + 1} - 1}{\\sqrt{x + 1} + 1}",
            ),
            (-exp(x()) * add(vec![x(), num(-1)]), "(1 - x) e^{x}"),
            (
                -exp(x()) * add(vec![num(2) * cos(x()), num(-3) * sin(x())]),
                "e^{x} (3\\sin x - 2\\cos x)",
            ),
            // the sign stands before the fraction
            (mul(vec![add(vec![-x(), num(-1)]), recip(x() + num(2))]), "-\\frac{x + 1}{x + 2}"),
        ] {
            assert_eq!(tex(&e), want);
        }
    }

    #[test]
    fn tidies_hand_written_brackets() {
        for (from, want) in [
            ("\\cos\\left({2x}\\right) + 1", "\\cos {2x} + 1"),
            ("\\cos\\left(x\\right)^{2}", "\\cos(x)^{2}"),
            ("\\sin\\left(x + 1\\right)", "\\sin(x + 1)"),
            ("2\\left(x + 1\\right)", "2(x + 1)"),
            ("\\left|x\\right| + \\left\\{x\\right\\}", "|x| + \\{x\\}"),
            ("\\left((x+1)x\\right)", "\\{(x+1)x\\}"),
            ("\\left(\\frac{1}{x}\\right)^{2}", "\\left(\\frac{1}{x}\\right)^{2}"),
            ("\\left[x\\right]_{0}^{1}", "\\left[x\\right]_{0}^{1}"),
            ("f\\left(g(x)\\right)", "f(g(x))"),
        ] {
            assert_eq!(plain_brackets(from), want);
        }
    }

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
