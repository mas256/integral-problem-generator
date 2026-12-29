//! Expressions written as text ("(x^2-1)*exp(x+1/x)/x^2"), for the kinds that
//! are given as data. The result goes through the smart constructors, except
//! for `root(u)`, `root3(u)`, … and `pow(u, p)`: these keep one root or one
//! power over a product or a quotient, as in √((x+1)/(x-1)) or
//! ((x+1)/(x+2))^4. `sub(u, w)` is u with the variable t replaced by w.
use crate::expr::*;

struct Parser<'a> {
    s: &'a [u8],
    i: usize,
}

pub fn ex(text: &str) -> Result<Expr, String> {
    let mut p = Parser { s: text.as_bytes(), i: 0 };
    let e = p.sum()?;
    p.space();
    if p.i < p.s.len() {
        return Err(format!("{text}: {} 文字目から読めません", p.i + 1));
    }
    Ok(e)
}

/// Whether a power over a product or a quotient is kept as written.
fn kept(e: &Expr) -> bool {
    match e {
        Expr::Pow(b, _) => matches!(**b, Expr::Mul(_)),
        Expr::Mul(xs) => xs.iter().any(kept),
        _ => false,
    }
}

/// A product that does not distribute the kept powers.
fn join(factors: Vec<Expr>) -> Expr {
    if !factors.iter().any(kept) {
        return mul(factors);
    }
    let (powers, rest): (Vec<Expr>, Vec<Expr>) = factors
        .into_iter()
        .flat_map(|f| match f {
            Expr::Mul(xs) => xs,
            other => vec![other],
        })
        .partition(kept);
    let mut out = match mul(rest) {
        Expr::Mul(xs) => xs,
        e if e == one() => vec![],
        e => vec![e],
    };
    out.extend(powers);
    if out.len() == 1 {
        out.remove(0)
    } else {
        Expr::Mul(out)
    }
}

fn negated(e: Expr) -> Expr {
    join(vec![num(-1), e])
}

/// The parts of a list separated by commas outside every parenthesis.
pub fn split_args(text: &str) -> Vec<&str> {
    let (mut depth, mut start, mut out) = (0, 0, Vec::new());
    for (i, c) in text.char_indices() {
        match c {
            '(' => depth += 1,
            ')' => depth -= 1,
            ',' if depth == 0 => {
                out.push(text[start..i].trim());
                start = i + 1;
            }
            _ => {}
        }
    }
    out.push(text[start..].trim());
    out
}

impl Parser<'_> {
    fn space(&mut self) {
        while self.i < self.s.len() && self.s[self.i] == b' ' {
            self.i += 1;
        }
    }
    fn peek(&mut self) -> Option<u8> {
        self.space();
        self.s.get(self.i).copied()
    }
    fn eat(&mut self, c: u8) -> bool {
        let found = self.peek() == Some(c);
        self.i += found as usize;
        found
    }
    fn sum(&mut self) -> Result<Expr, String> {
        let mut terms = vec![self.product()?];
        loop {
            if self.eat(b'+') {
                terms.push(self.product()?);
            } else if self.eat(b'-') {
                terms.push(negated(self.product()?));
            } else {
                return Ok(if terms.len() == 1 { terms.remove(0) } else { add(terms) });
            }
        }
    }
    fn product(&mut self) -> Result<Expr, String> {
        let mut factors = vec![self.signed()?];
        loop {
            if self.eat(b'*') {
                factors.push(self.signed()?);
            } else if self.eat(b'/') {
                factors.push(recip(self.signed()?));
            } else {
                return Ok(if factors.len() == 1 { factors.remove(0) } else { join(factors) });
            }
        }
    }
    fn signed(&mut self) -> Result<Expr, String> {
        if self.eat(b'-') {
            return Ok(negated(self.signed()?));
        }
        let base = self.atom()?;
        if !self.eat(b'^') {
            return Ok(base);
        }
        let exponent = self.signed()?;
        match (&base, exponent.is_num()) {
            (_, Some(n)) => Ok(pow(base, n)),
            (Expr::Num(a), None) => Ok(Expr::Apow(*a, Box::new(exponent))),
            _ => Err(format!("{} 文字目の指数が数ではありません", self.i)),
        }
    }
    fn atom(&mut self) -> Result<Expr, String> {
        let Some(c) = self.peek() else { return Err("式が途中で終わっています".into()) };
        if c == b'(' {
            self.i += 1;
            let e = self.sum()?;
            return if self.eat(b')') { Ok(e) } else { Err(format!("{} 文字目に ) がありません", self.i + 1)) };
        }
        let from = self.i;
        let digit = c.is_ascii_digit();
        while self.s.get(self.i).is_some_and(|c| if digit { c.is_ascii_digit() } else { c.is_ascii_alphanumeric() }) {
            self.i += 1;
        }
        let word = std::str::from_utf8(&self.s[from..self.i]).unwrap();
        if word.is_empty() {
            return Err(format!("{} 文字目を読めません", from + 1));
        }
        if digit {
            return word.parse().map(num).map_err(|_| format!("数 {word} を読めません"));
        }
        if !self.eat(b'(') {
            return match word {
                "pi" => Ok(pi()),
                "e" => Ok(e()),
                "theta" => Ok(var('θ')),
                w if w.len() == 1 => Ok(var(w.chars().next().unwrap())),
                w => Err(format!("{w} は関数ではありません")),
            };
        }
        let u = self.sum()?;
        if word == "pow" || word == "sub" {
            if !self.eat(b',') {
                return Err(format!("{word}( には引数が2つ要ります"));
            }
            let second = self.sum()?;
            if !self.eat(b')') {
                return Err(format!("{word}( に対応する ) がありません"));
            }
            return match (word, second.is_num()) {
                ("sub", _) => Ok(u.subs('t', &second)),
                (_, Some(p)) => Ok(Expr::Pow(Box::new(u), p)),
                _ => Err("pow の指数が数ではありません".into()),
            };
        }
        if !self.eat(b')') {
            return Err(format!("{word}( に対応する ) がありません"));
        }
        Ok(match word {
            "sin" => sin(u),
            "cos" => cos(u),
            "tan" => tan(u),
            "exp" => exp(u),
            "log" => ln(u),
            "abs" => abs(u),
            "sqrt" => sqrt(u),
            "expand" => expand(&u),
            "primitive" => primitive(&u)?,
            "root" => Expr::Pow(Box::new(u), q(1, 2)),
            w if w.starts_with("root") => {
                let n: i128 = w[4..].parse().map_err(|_| format!("{w} は関数ではありません"))?;
                Expr::Pow(Box::new(u), q(1, n))
            }
            w => return Err(format!("{w} は関数ではありません")),
        })
    }
}

/// The primitive of a sum of powers of t, term by term.
fn primitive(f: &Expr) -> Result<Expr, String> {
    let f = expand(f);
    let terms = if let Expr::Add(terms) = &f { terms.clone() } else { vec![f] };
    let term = |e: &Expr| {
        let (c, body) = split_coeff(e);
        let n = match &body {
            Expr::Num(v) if *v == qi(1) => qi(0),
            Expr::Var('t') => qi(1),
            Expr::Pow(b, n) if matches!(**b, Expr::Var('t')) => *n,
            _ => return Err(format!("{} は t の累乗の和ではありません", tex(e))),
        };
        let up = n + qi(1);
        if up == qi(0) {
            return Err("1/t の原始関数は書けません".to_string());
        }
        Ok(nq(c / up) * pow(t(), up))
    };
    Ok(add(terms.iter().map(term).collect::<Result<Vec<_>, _>>()?))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_what_a_textbook_writes() {
        let t = |s: &str| tex(&ex(s).unwrap());
        assert_eq!(t("1/(x*(x^3+1))"), "\\frac{1}{x (x^{3} + 1)}");
        assert_eq!(t("-x^2+3*x"), "-x^{2} + 3x");
        assert_eq!(t("(x^2+1)^(3/2)"), "(x^{2} + 1) \\sqrt{x^{2} + 1}");
        assert_eq!(t("root((x+1)/(x-1))"), "\\sqrt{\\frac{x + 1}{x - 1}}");
        assert_eq!(t("exp(x*log(x))"), "x^{x}");
        assert_eq!(t("pow((x+1)/(x+2),4)"), "\\left(\\frac{x + 1}{x + 2}\\right)^{4}");
        assert_eq!(t("-pow((x+1)/(x+2),4)/8"), "-\\frac{1}{8} \\left(\\frac{x + 1}{x + 2}\\right)^{4}");
        assert_eq!(t("sub(1/sqrt(t),tan(x))"), "\\frac{1}{\\sqrt{\\tan x}}");
        assert!(ex("pow(x,x)").is_err() && ex("sub(x)").is_err());
        assert!(ex("x^").is_err() && ex("(x").is_err() && ex("foo(x)").is_err() && ex("x y").is_err());
    }
}
