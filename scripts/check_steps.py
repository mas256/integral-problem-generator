#!/usr/bin/env python3
"""Check the equalities written in the steps of every generated problem.

The claims of a problem are checked by the finite check and by
scripts/engine_audit.py. The steps are written text. This script reads the
TeX of each step (the subset the engine writes), splits it at "=", and
compares each side with the next one by numbers:

- functions of one variable: the values at several points of their domain;
- definite integrals: numerical quadrature (mpmath);
- indefinite integrals: the difference between two nearby points, so that the
  constant of integration cancels;
- [F]_a^b: F(b) - F(a);
- sides in different variables, after a substitution: the step (or an earlier
  one of the solution) says "$t = g(x)$", and t is given the value g(x).

A pair is left unchecked when a side cannot be read, holds an unknown (I, J,
a, ...), or the two sides use different variables and no step gives the
substitution. A pair fails when the sides differ at every point where both can be computed.

A prime on a bracketed expression, (x \\log x - x)', is its derivative.

Usage: python3 scripts/check_steps.py [--binary target/release/integral-cli] [--show-unchecked N]
       python3 scripts/check_steps.py --self-test
"""
import argparse
import collections
import json
import multiprocessing
import re
import subprocess
import sys

import mpmath as mp

mp.mp.dps = 20
VARS = {"x", "t", "u", "v", "y", "s", "θ"}
UNKNOWN_LETTERS = set("abcdfghijklmnopqrswzABCDEFGHIJKLMNOPQRSTUVWXYZ")


class Unreadable(Exception):
    pass


# ---------------------------------------------------------------- tokens

TOKEN = re.compile(r"\\[A-Za-z]+|\\[,;!: {}|]|DIFF\{[^}]*\}|\d+(?:\.\d+)?|[A-Za-z]|\S")


def prepare(s):
    s = s.replace("\\right.", "")
    # the differential: "\,dx", " d\theta", "dt" right after a brace or a space
    s = re.sub(r"\\,\s*d(x|t|u|v|y|s|\\theta)(?![A-Za-z])", lambda m: f" DIFF{{{m.group(1)}}} ", s)
    s = re.sub(r"(?<=[\s{}()])d(x|t|u|v|y|s|\\theta)(?![A-Za-z])", lambda m: f" DIFF{{{m.group(1)}}} ", s)
    s = re.sub(r"^d(x|t|u|v|y|s|\\theta)(?![A-Za-z])", lambda m: f" DIFF{{{m.group(1)}}} ", s)
    return s


def tokens(s):
    out = []
    for tok in TOKEN.findall(prepare(s)):
        if tok in ("\\,", "\\;", "\\!", "\\:", "\\ ", "\\quad", "\\displaystyle"):
            continue
        out.append(tok)
    return out


# ---------------------------------------------------------------- AST
# ("num", value) ("var", name) ("const", "pi"|"e") ("add", [..]) ("mul", [..])
# ("pow", base, exp) ("neg", a) ("fn", name, arg) ("abs", a)
# ("int", var, lo, hi, body)  lo/hi None for an indefinite integral
# ("bracket", body, lo, hi) ("deriv", body)
FUNCTION_LETTERS = ("f", "g", "h", "v", "F", "G", "I", "J", "S", "L", "V")


class Parser:
    def __init__(self, toks):
        self.t = toks
        self.i = 0
        self.diff = []  # stack of integral contexts: [variable of the differential, depth]
        self.depth = 0  # how many groups ({...}, (...), |...|, \left...\right) are open
        self.bars = []  # the depth inside each open |...|

    def peek(self, k=0):
        return self.t[self.i + k] if self.i + k < len(self.t) else None

    def take(self, want=None):
        tok = self.peek()
        if tok is None or (want is not None and tok != want):
            raise Unreadable(f"expected {want}, got {tok}")
        self.i += 1
        return tok

    def done(self):
        return self.i >= len(self.t)

    # expr := [sign] term (sign term)*
    def expr(self, stop=()):
        terms = []
        sign = 1
        if self.peek() in ("+", "-"):
            sign = -1 if self.take() == "-" else 1
        terms.append(self.term(stop) if sign == 1 else ("neg", self.term(stop)))
        while self.peek() in ("+", "-") and not self.closing_integral():
            sign = self.take()
            t = self.term(stop)
            terms.append(t if sign == "+" else ("neg", t))
        return terms[0] if len(terms) == 1 else ("add", terms)

    def closing_integral(self):
        # the integrand ends after its differential, at the depth the integral began
        return bool(self.diff) and self.diff[-1][0] is not None and self.diff[-1][1] == self.depth

    def term(self, stop=()):
        factors = [self.factor()]
        while True:
            tok = self.peek()
            if tok is None or tok in ("+", "-", "}", ")", "\\}", "\\right", "=", ",", "&", "]") or tok in stop:
                break
            if tok == "|" and self.bars and self.bars[-1] == self.depth:
                break
            if self.closing_integral():
                break
            if tok in ("\\cdot", "\\times"):
                self.take()
                continue
            factors.append(self.factor())
        return factors[0] if len(factors) == 1 else ("mul", factors)

    def factor(self):
        base = self.atom()
        while self.peek() in ("^", "'"):
            if self.take() == "^":
                base = ("pow", base, self.script())
            else:
                base = ("deriv", base)
        return base

    def script(self):
        """A superscript or subscript: a braced group or one token."""
        if self.peek() == "{":
            return self.group()
        tok = self.take()
        if re.fullmatch(r"\d", tok):
            return ("num", mp.mpf(tok))
        if tok == "\\pi":
            return ("const", "pi")
        if tok == "\\infty":
            raise Unreadable("infinity")
        if re.fullmatch(r"[A-Za-z]", tok):
            return self.letter(tok)
        raise Unreadable(f"script {tok}")

    def letter(self, tok):
        if tok == "e":
            return ("const", "e")
        if tok in VARS:
            return ("var", tok)
        return ("var", tok)  # an unknown; evaluation refuses it

    def group(self, opener="{", closer="}"):
        self.take(opener)
        return self.inside(closer)

    def inside(self, closer):
        """An expression up to the closing delimiter, the opening one already taken."""
        self.depth += 1
        e = self.expr()
        self.depth -= 1
        self.take(closer)
        return e

    def simple_arg(self):
        """The argument of \\sin, \\log, ... written without brackets: 2x, \\theta, \\frac{\\pi}{6}."""
        tok = self.peek()
        if tok == "{":
            return self.group()
        if tok in ("\\left", "(", "\\{", "[", "|"):
            return self.atom()
        if tok in ("\\frac", "\\sqrt", "\\sin", "\\cos", "\\tan", "\\log"):
            return self.atom()
        parts = []
        while True:
            tok = self.peek()
            if tok is None:
                break
            if re.fullmatch(r"\d+(?:\.\d+)?", tok):
                if parts and parts[-1][0] != "num":
                    break
                parts.append(("num", mp.mpf(self.take())))
            elif tok == "e" and parts and self.peek(1) == "^":
                break  # tan x e^{x} is (tan x) e^{x}
            elif tok in ("\\pi", "\\theta") or (re.fullmatch(r"[A-Za-z]", tok) and tok != "d"):
                parts.append(self.atom())
            else:
                break
            if self.peek() == "^":
                self.take()
                parts[-1] = ("pow", parts[-1], self.script())
        if not parts:
            raise Unreadable(f"argument {tok}")
        return parts[0] if len(parts) == 1 else ("mul", parts)

    def atom(self):
        tok = self.take()
        if re.fullmatch(r"\d+(?:\.\d+)?", tok):
            return ("num", mp.mpf(tok))
        if tok.startswith("DIFF{"):
            if not self.diff or self.diff[-1][0] is not None:
                raise Unreadable("stray differential")
            self.diff[-1][0] = tok[5:-1].replace("\\theta", "θ")
            return ("num", mp.mpf(1))
        if tok == "\\pi":
            return ("const", "pi")
        if tok == "\\theta":
            return ("var", "θ")
        if re.fullmatch(r"[A-Za-z]", tok):
            after = self.peek(1) if self.peek() == "\\left" else self.peek()
            if tok in FUNCTION_LETTERS and after in ("(", "\\{", "'"):
                raise Unreadable("function notation")
            return self.letter(tok)
        if tok in ("{", "(", "\\{"):
            return self.inside({"{": "}", "(": ")", "\\{": "\\}"}[tok])
        if tok == "[":
            e = self.inside("]")
            if self.peek() == "_":
                lo, hi = self.bounds()
                return ("bracket", e, lo, hi)
            return e
        if tok == "|":
            self.bars.append(self.depth + 1)
            e = self.inside("|")
            self.bars.pop()
            return ("abs", e)
        if tok == "\\frac":
            num = self.group()
            den = self.group()
            return ("mul", [num, ("pow", den, ("num", mp.mpf(-1)))])
        if tok == "\\sqrt":
            index = mp.mpf(2)
            if self.peek() == "[":
                self.take()
                index = mp.mpf(self.take())
                self.take("]")
            return ("pow", self.script(), ("num", 1 / index))
        if tok in ("\\sin", "\\cos", "\\tan", "\\log"):
            power = logbase = None
            if tok == "\\log" and self.peek() == "_":
                self.take()
                logbase = self.script()
            if self.peek() == "^":
                self.take()
                power = self.script()
            arg = self.simple_arg()
            node = ("fn", tok[1:], arg)
            if logbase is not None:
                node = ("mul", [node, ("pow", ("fn", "log", logbase), ("num", mp.mpf(-1)))])
            return ("pow", node, power) if power is not None else node
        if tok == "\\left":
            opener = self.take()
            closer = {"(": ")", "|": "|", "\\{": "\\}", "[": "]"}.get(opener)
            if closer is None:
                raise Unreadable(f"left {opener}")
            self.depth += 1
            e = self.expr()
            self.depth -= 1
            self.take("\\right")
            self.take(closer)
            if opener == "|":
                return ("abs", e)
            if opener == "[" and self.peek() == "_":
                lo, hi = self.bounds()
                return ("bracket", e, lo, hi)
            return e
        if tok == "\\int":
            lo = hi = None
            if self.peek() == "_":
                lo, hi = self.bounds()
            self.diff.append([None, self.depth])
            body = self.expr()
            var = self.diff.pop()[0]
            if var is None:
                raise Unreadable("integral without a differential")
            return ("int", var, lo, hi, body)
        raise Unreadable(f"token {tok}")

    def bounds(self):
        self.take("_")
        lo = self.script()
        self.take("^")
        hi = self.script()
        return lo, hi


def parse(s):
    p = Parser(tokens(s))
    if p.done():
        raise Unreadable("empty")
    e = p.expr()
    if not p.done():
        raise Unreadable(f"left over {p.peek()}")
    return e


# ---------------------------------------------------------------- evaluation


class Unknown(Exception):
    pass


def free_vars(e, bound=()):
    kind = e[0]
    if kind == "var":
        return set() if e[1] in bound else {e[1]}
    if kind in ("num", "const"):
        return set()
    if kind in ("add", "mul"):
        return set().union(*(free_vars(a, bound) for a in e[1]))
    if kind == "pow":
        return free_vars(e[1], bound) | free_vars(e[2], bound)
    if kind in ("neg", "abs", "deriv"):
        return free_vars(e[1], bound)
    if kind == "fn":
        return free_vars(e[2], bound)
    if kind == "int":
        _, var, lo, hi, body = e
        inner = free_vars(body, bound + (var,))
        if lo is None:
            return inner | {var}  # an indefinite integral is a function of its variable
        return inner | free_vars(lo, bound) | free_vars(hi, bound)
    if kind == "bracket":
        _, body, lo, hi = e
        fv = free_vars(body, bound)
        v = [x for x in fv if x in VARS]
        return (fv - set(v[:1])) | free_vars(lo, bound) | free_vars(hi, bound)
    raise Unknown(kind)


def breakpoints(a, b, rough_body):
    """Split points for quadrature. Kinks of |...| and √ in these problems sit at
    multiples of π/12 or of 1/4, so those points are added inside [a, b]."""
    if not rough_body:
        return [a, (a + b) / 2, b]
    lo, hi = min(a, b), max(a, b)
    pts = {lo, hi}
    pts.update(lo + (hi - lo) * k / 24 for k in range(1, 24))
    for step in (mp.pi / 12, mp.mpf(1) / 4):
        k = mp.ceil(lo / step)
        while k * step < hi and len(pts) < 400:
            pts.add(k * step)
            k += 1
    pts = sorted(pts)
    return pts if a <= b else pts[::-1]


def rough(e):
    """Whether e has |...| or a power that may not be whole, where quadrature needs care."""
    if e[0] == "abs":
        return True
    if e[0] == "pow" and not (e[2][0] in ("num", "neg") and (e[2][0] == "neg" or e[2][1] == int(e[2][1]))):
        return True
    for a in e[1:]:
        if isinstance(a, tuple) and rough(a):
            return True
        if isinstance(a, list) and any(rough(b) for b in a):
            return True
    return False


def curve_integral(e):
    """∫ y dx: y stands for the curve, a function of x, so it has no value here."""
    if e[0] == "int" and e[1] != "y" and "y" in free_vars(e[4], (e[1],)):
        return True
    for a in e[1:]:
        if isinstance(a, tuple) and curve_integral(a):
            return True
        if isinstance(a, list) and any(curve_integral(b) for b in a):
            return True
    return False


def has_indefinite(e):
    if e[0] == "int" and e[2] is None:
        return True
    for a in e[1:]:
        if isinstance(a, tuple) and has_indefinite(a):
            return True
        if isinstance(a, list) and any(has_indefinite(b) for b in a):
            return True
    return False


def real(z):
    if isinstance(z, mp.mpc):
        if abs(z.imag) > mp.mpf("1e-20") * max(1, abs(z.real)):
            raise ArithmeticError("complex")
        z = z.real
    if not mp.isfinite(z):
        raise ArithmeticError("not finite")
    return z


def ev(e, env, base):
    kind = e[0]
    if kind == "num":
        return e[1]
    if kind == "const":
        return mp.pi if e[1] == "pi" else mp.e
    if kind == "var":
        if e[1] not in env:
            raise Unknown(e[1])
        return env[e[1]]
    if kind == "add":
        return real(mp.fsum(ev(a, env, base) for a in e[1]))
    if kind == "mul":
        out = mp.mpf(1)
        for a in e[1]:
            out *= ev(a, env, base)
        return real(out)
    if kind == "neg":
        return -ev(e[1], env, base)
    if kind == "pow":
        b, x = ev(e[1], env, base), ev(e[2], env, base)
        if b == 0 and x < 0:
            raise ArithmeticError("division by zero")
        if b < 0 and x != int(x):
            raise ArithmeticError("root of a negative")
        return real(mp.power(b, x))
    if kind == "abs":
        return abs(ev(e[1], env, base))
    if kind == "deriv":
        fv = [v for v in free_vars(e[1]) if v in VARS]
        if len(fv) != 1 or fv[0] not in env:
            raise Unknown("derivative")
        v = fv[0]
        ev(e[1], env, base)
        return real(mp.diff(lambda s: ev(e[1], {**env, v: s}, base), env[v]))
    if kind == "fn":
        a = ev(e[2], env, base)
        if e[1] == "log":
            if a <= 0:
                raise ArithmeticError("log of a non-positive")
            return mp.log(a)
        if e[1] == "tan" and abs(mp.cos(a)) < mp.mpf("1e-12"):
            raise ArithmeticError("tan pole")
        return real(getattr(mp, e[1])(a))
    if kind == "int":
        _, var, lo, hi, body = e
        if lo is None:
            # ∫ body d(var) from the base point: the constant cancels in differences
            if var not in env or var not in base:
                raise Unknown("indefinite")
            a, b = base[var], env[var]
        else:
            a, b = ev(lo, env, base), ev(hi, env, base)
        f = lambda s: ev(body, {**env, var: s}, base)
        f((a + b) / 2)
        # a kink (|...|, √) inside the interval spoils the accuracy: split it finely
        # (an indefinite integral runs between two points close to each other)
        val = mp.quad(f, breakpoints(a, b, lo is not None and rough(body))) if a != b else mp.mpf(0)
        return real(val)
    if kind == "bracket":
        _, body, lo, hi = e
        fv = [v for v in free_vars(body) if v in VARS and v not in env]
        if len(fv) > 1:
            raise Unknown("bracket variable")
        if not fv:
            return mp.mpf(0)
        v = fv[0]
        return ev(body, {**env, v: ev(hi, env, base)}, base) - ev(body, {**env, v: ev(lo, env, base)}, base)
    raise Unknown(kind)


POINTS = [mp.mpf(p) for p in ("0.37", "0.83", "1.41", "2.29", "-0.61", "-1.73", "3.07", "0.13", "-2.47", "4.6")]


DEFINITION = re.compile(r"\$(t|u|v|s|x|\\theta)\s*=([^$=]+)[$=]")


def definitions(text):
    """The substitutions a step names: {variable: expression in another one}."""
    out = {}
    for name, value in DEFINITION.findall(text):
        name = name.replace("\\theta", "θ")
        try:
            e = parse(value)
            others = free_vars(e)
        except (Unreadable, Unknown):
            continue
        if len(others) == 1 and others <= VARS - {name}:
            out[name] = e
    return out


def environment(names, defs, base, p):
    """The values of the variables when `base` is p, by the substitutions."""
    if base == "θ" and abs(p) > 1.5:
        raise ArithmeticError("outside -π/2 < θ < π/2")
    env = {base: p}
    while not names <= set(env):
        new = {v: ev(e, env, {}) for v, e in defs.items() if v not in env and free_vars(e) <= set(env)}
        if not new:
            return None
        env.update(new)
    return env


def with_derivatives(e, defs):
    """u' is the derivative in x where the step says u = g(x)."""
    if e[0] == "deriv" and e[1][0] == "var" and e[1][1] in defs:
        return ("deriv", defs[e[1][1]])
    return tuple(with_derivatives(a, defs) if isinstance(a, tuple) else
                 [with_derivatives(b, defs) for b in a] if isinstance(a, list) else a for a in e)


def compare(lhs, rhs, defs=None, constant=False):
    """'pass', 'fail' or 'skip' (with a reason). `constant`: the
    sides may differ by a constant (both are written with + C)."""
    if defs:
        lhs, rhs = with_derivatives(lhs, defs), with_derivatives(rhs, defs)
    if curve_integral(lhs) or curve_integral(rhs):
        return "skip", "y as a function of x"
    fl, fr = free_vars(lhs), free_vars(rhs)
    if any(v not in VARS for v in fl | fr):
        return "skip", "unknown symbol"
    if (lhs[0] == "var" and not fr) or (rhs[0] == "var" and not fl):
        return "skip", "value of a variable"
    indefinite = constant or has_indefinite(lhs) or has_indefinite(rhs)
    vs = sorted(fl | fr)
    known = lambda p: {vs[0]: p} if vs else {}
    if len(vs) > 1:
        for v in sorted(set(vs) | {w for e in (defs or {}).values() for w in free_vars(e)}):
            try:
                if any(environment(set(vs), defs or {}, v, p) for p in POINTS[:1]):
                    known = lambda p, v=v: environment(set(vs), defs, v, p)
                    break
            except (ArithmeticError, ValueError, ZeroDivisionError):
                continue
        else:
            return "skip", "different variables" if fl and fr and fl != fr else "several variables"
    agree = differ = 0
    for p in POINTS:
        # q stays near p: across a pole the constant of integration changes
        for q in ([None] if not indefinite else [p + mp.mpf("0.0625"), p - mp.mpf("0.09")]):
            try:
                env = known(p)
                if indefinite:
                    env2 = known(q)
                    base = env
                    # value at q minus value at p (the integral from p is 0 at p)
                    l = ev(lhs, env2, base) - ev(lhs, env, base)
                    r = ev(rhs, env2, base) - ev(rhs, env, base)
                else:
                    l, r = ev(lhs, env, {}), ev(rhs, env, {})
            except (ArithmeticError, ValueError, ZeroDivisionError):
                continue
            if abs(l - r) <= mp.mpf("1e-10") * max(1, abs(l), abs(r)):
                agree += 1
            else:
                differ += 1
        if not vs:
            break
    if agree + differ == 0:
        return "skip", "no point to evaluate"
    if differ == 0:
        return "pass", ""
    if agree == 0:
        return "fail", ""
    return "skip", "agree at some points only"


# ---------------------------------------------------------------- chains

PLUS_C = re.compile(r"\+\s*C\s*$")
SEPARATORS = re.compile(r"\\quad\\text\{[^}]*\}\\quad|,\s*\\quad|\\iff|\\to|\\quad|\\text\{[^}]*\}")


def top_level_split(s, sep="="):
    parts, depth, cur = [], 0, ""
    for ch in s:
        if ch in "{([":
            depth += 1
        elif ch in "})]":
            depth -= 1
        if ch == sep and depth == 0:
            parts.append(cur)
            cur = ""
        else:
            cur += ch
    parts.append(cur)
    return parts


def chains(math):
    if "\\iff" in math:
        # "f(x) = g(x) \iff x = 1, 2": an equation to solve, not an identity
        yield None
        return
    for chunk in SEPARATORS.split(math):
        if re.search(r"\\(?:le|ge|ne|approx|sum|lim|prod|cdots|begin|pm)(?![A-Za-z])|<|>", chunk):
            yield None
            continue
        yield [s.strip() for s in top_level_split(chunk) if s.strip()]


def check_math(math, defs=None):
    """Yield (result, reason, lhs_text, rhs_text) for each pair of neighbouring sides."""
    for chain in chains(math):
        if chain is None:
            yield "skip", "not an equality", math, ""
            continue
        parsed = []
        for s in chain:
            try:
                parsed.append((s, parse(PLUS_C.sub("", s))))
            except (Unreadable, Unknown) as err:
                parsed.append((s, None))
                yield "skip", f"unreadable ({err})", s, ""
        usable = [(s, e) for s, e in parsed if e is not None]
        for (a, ea), (b, eb) in zip(usable, usable[1:]):
            try:
                result, reason = compare(ea, eb, defs, bool(PLUS_C.search(a) and PLUS_C.search(b)))
            except Unknown as err:
                result, reason = "skip", f"unknown ({err})"
            yield result, reason, a, b


def check_list(item):
    math, defs = item
    return list(check_math(math, defs))


# false equalities of the shapes the engine writes: each must be found
FALSE = [
    r"\frac{1}{2} \log(x^{2} + 1) = \log(x^{2} + 1)",
    r"\frac{1}{2} \{x \sqrt{x^{2} + 1} + \log(x + \sqrt{x^{2} + 1})\} = x \sqrt{x^{2} + 1}",
    r"\log|x - 1| = \log(x + 1)",
    r"\log\left|\frac{x + 1}{x + 2}\right| = \log \frac{x + 2}{x + 1}",
    r"\log \frac{x^{2} + 1}{x^{2}} = \log(x^{2} + 1) - \log|x|",
    r"\sqrt[3]{(x^{2} + 1)^{2}} = (x^{2} + 1)^{\frac{3}{2}}",
    r"\sin 2x = 2 \sin x",
    r"\tan \frac{x}{2} = \frac{\tan x}{2}",
    r"\sin^{3} x = \sin x^{3}",
    r"x^{x} = x^{2}",
    r"x^{\log x} = (\log x)^{x}",
    r"\left(1 + \frac{1}{x^{3}}\right)^{\frac{4}{3}} = 1 + \frac{1}{x^{4}}",
    r"(x \log x - x)' = x \log x",
    r"(e^{2x})' = e^{2x}",
    r"\int x e^{x}\,dx = x e^{x} + e^{x} + C",
    r"\int_0^{1} \frac{dx}{x + 1} = \log 3",
    r"\int_{0}^{\pi} |\cos x| \, dx = 0",
    r"\left[x^{2}\right]_{0}^{2} = 2",
    r"|x| + |x - 1| = 2 |x - 1|",
    r"[x\{1 + \log x\}]_{1}^{e} = e",
    r"\tan x e^{x} = \tan(x e^{x})",
]
TRUE = [
    r"\tan x e^{x} = e^{x} \tan x",
    r"(x \log x - x)' = \log x",
    r"\int \frac{2x}{x^{2} + 1}\,dx = \log(x^{2} + 1) + C",
    r"\int_{-1}^{1} |x| \, dx = 1",
    r"|x (|x| + 1)| = |x| \{|x| + 1\}",
    r"\sqrt[3]{x^{2}} \sqrt[3]{x} = x",
    r"(x^{x})' = x^{x} (\log x + 1)",
    r"\int_0^{\frac{\pi}{2}} \sin^{2} x \cos x\,dx = \left[\frac{\sin^{3} x}{3}\right]_{0}^{\frac{\pi}{2}} = \frac{1}{3}",
]


# (text of the step, an equality after the substitution it names)
FALSE_SUBSTITUTION = [
    (r"$t=\sqrt{x + 1}$ とおくと", r"\int x \sqrt{x + 1} \, dx = \int t^{2} (t^{2} - 1) \, dt"),
    (r"$x=\tan \theta$ とおくと", r"\int \frac{1}{(x^{2} + 1)^{2}} \, dx = \int \cos \theta \, d\theta"),
    (r"$t=\tan x$ とおくと", r"\int \frac{1}{\cos^{2} x} \, dx = 2t + C"),
    (r"$u=\log(x + 1)$ とおくと", r"u' = \frac{1}{x}"),
]
TRUE_SUBSTITUTION = [
    (r"$t=\sqrt{x + 1}$ とおくと", r"\int x \sqrt{x + 1} \, dx = \int 2t^{2} (t^{2} - 1) \, dt"),
    (r"$u=\log(x + 1)$ とおくと", r"u' = \frac{1}{x + 1}"),
    (r"$t=x + 1$ とおくと", r"t^{2} + C = x^{2} + 2x + C"),
    (r"$x=2\sin \theta$（$-\frac{\pi}{2}<\theta<\frac{\pi}{2}$）とおくと", r"\int \sqrt{4 - x^{2}} \, dx = \int 4\cos^{2} \theta \, d\theta"),
    (r"$x=\tan \theta$、$t=\sin\theta=\frac{x}{\sqrt{x^{2} + 1}}$ とおくと", r"\frac{t}{1 - t^{2}} = x \sqrt{x^{2} + 1}"),
]


def self_test():
    bad = 0
    for want, items in (("fail", FALSE_SUBSTITUTION), ("pass", TRUE_SUBSTITUTION)):
        for text, math in items:
            got = [r for r, *_ in check_math(math, definitions(text))]
            if got != [want]:
                print(f"self-test: want {want}, got {got}: {text} {math}")
                bad += 1
    for want, items in (("fail", FALSE), ("pass", TRUE)):
        for math in items:
            got = [(r, why) for r, why, _, _ in check_math(math)]
            if not got or any(r != want for r, _ in got):
                print(f"self-test: want {want}, got {got}: {math}")
                bad += 1
    print(f"self-test: {len(FALSE) + len(FALSE_SUBSTITUTION)} false and {len(TRUE) + len(TRUE_SUBSTITUTION)} true equalities, {bad} wrong")
    sys.exit(1 if bad else 0)


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--binary", default="target/release/integral-cli")
    ap.add_argument("--show-unchecked", type=int, default=0)
    ap.add_argument("--only", default="")
    ap.add_argument("--self-test", action="store_true")
    args = ap.parse_args()
    if args.self_test:
        self_test()
    out = subprocess.run([args.binary, "claims"], capture_output=True, text=True, check=True).stdout
    rows = [json.loads(line) for line in out.splitlines() if line.strip()]
    counts = collections.Counter()
    reasons = collections.Counter()
    fails = collections.defaultdict(list)
    unchecked = []
    seen = set()
    tasks = []
    for row in rows:
        name = row["family"] + "/" + row["variant"]
        if not name.startswith(args.only):
            continue
        routes = [("step", row.get("steps") or [])]
        routes += [(f"alt {j + 1}", alt) for j, alt in enumerate(row.get("alternatives") or [])]
        for where, steps in routes:
            defs = {}  # the substitutions named so far in this solution
            for s in steps:
                defs = {**defs, **definitions(s.get("text") or "")}
                math = s.get("math")
                if not math or (name, math, repr(defs)) in seen:
                    continue
                seen.add((name, math, repr(defs)))
                tasks.append((name, row["params"], where, (math, defs)))
    with multiprocessing.Pool() as pool:
        checked = pool.map(check_list, [t[3] for t in tasks], chunksize=20)
    for (name, params, where, _), results in zip(tasks, checked):
        for result, reason, a, b in results:
            counts[result] += 1
            if result == "fail":
                fails[name].append((params, where, a, b))
            elif result == "skip":
                reasons[reason.split(" (")[0]] += 1
                unchecked.append((name, reason, a, b))
    for name, items in sorted(fails.items()):
        params, where, a, b = items[0]
        print(f"FAIL {name} ({len(items)}): {params} {where}\n    {a}\n  ≠ {b}")
    for name, reason, a, b in unchecked[: args.show_unchecked]:
        print(f"unchecked {name}: {reason}: {a[:120]} | {b[:120]}")
    print(f"pairs compared: {counts['pass'] + counts['fail']} (passed {counts['pass']}), unchecked: {counts['skip']}")
    for reason, n in reasons.most_common():
        print(f"  unchecked, {reason}: {n}")
    print(f"FAILURES {counts['fail']}")
    sys.exit(1 if counts["fail"] else 0)


if __name__ == "__main__":
    main()
