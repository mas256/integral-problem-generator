#!/usr/bin/env python3
"""Write and check Lean 4 (mathlib) proofs of the claims made by the generator.

P1: for every antiderivative claim, `HasDerivAt F (f x) x` at every x of the domain.
P2, P3: for every definite integral, `∫ x in a..b, f x = value`, by an
    antiderivative (found by sympy, checked by Lean), by splitting the interval
    at the zeros of an absolute value, or by a substitution that swaps the end
    points (King property).

The proof terms follow the structure of F.  The last equality (derivative as
computed = integrand) is a polynomial identity in atoms (x, sin x, eˣ, √u,
u⁻¹, …) modulo relations such as sin² + cos² = 1 and u·u⁻¹ = 1.  Python finds
the coefficients; Lean's `linear_combination` verifies them, so a mistake here
can only make a proof fail.
"""
from __future__ import annotations

import argparse
import collections
import concurrent.futures
import hashlib
import json
import math
import multiprocessing
import os
import re
import signal
import subprocess
import sys
from fractions import Fraction as Fr
from pathlib import Path

import sympy as sp

ROOT = Path(__file__).resolve().parent.parent
LEAN = Path(os.environ.get("INTEGRAL_LEAN_DIR", ROOT / "lean"))
COVERED = ("anti", "def", "val")      # the types of claims that have proofs
ALLOWED_AXIOMS = {"propext", "Classical.choice", "Quot.sound"}


def fix_hash_seed():
    """The order in which sympy handles terms depends on Python's hash seed, and with it
    the order of the lines of a proof: start again with a fixed seed, so that a claim
    always gets the same source."""
    if os.environ.get("PYTHONHASHSEED") != "0":
        sys.stdout.flush()
        os.execve(sys.executable, [sys.executable, *sys.argv], {**os.environ, "PYTHONHASHSEED": "0"})


class Unsupported(Exception):
    pass


# Set only for a second attempt at a claim that has no proof otherwise (build), so that
# the proofs of the other claims do not change.  SPLIT: radicals are factored into the
# radicals of their factors, and root relations are applied before inverses are removed.
# XPOS: the claim holds only for x > 0 (all its points are positive).
# EXPSUM: exp(a + b) is written as exp a * exp b.
SPLIT, XPOS, EXPSUM = [False], [False], [False]
# Set for the claims whose first proof Lean rejected (prove_all): more types are written out
# in it, and some conditions on an interval are proved in another way.
ALT = [False]


# ---------- expressions: the text printed by the engine, without simplifying ----------

class E:
    """kind: num var pi add mul pow apow fun cbrt root (n-th root, n > 3); args: tuple"""
    __slots__ = ("kind", "args")

    def __init__(self, kind, *args):
        self.kind, self.args = kind, args

    def __add__(self, o): return E("add", self, o)
    def __mul__(self, o): return E("mul", self, o)

    def __pow__(self, o):
        if o.kind == "num":
            v = o.args[0]
            if v.denominator == 3: return E("cbrt", self) if v == Fr(1, 3) else E("pow", E("cbrt", self), Fr(v.numerator))
            if v.denominator > 3:
                r = E("root", self, v.denominator)
                return r if v == Fr(1, v.denominator) else E("pow", r, Fr(v.numerator))
            return E("pow", self, o.args[0])
        if self.kind == "num":
            return E("apow", self.args[0], o)
        raise Unsupported("power with a variable exponent")

    def key(self): return (self.kind,) + tuple(a.key() if isinstance(a, E) else a for a in self.args)
    def __eq__(self, o): return isinstance(o, E) and self.key() == o.key()
    def __hash__(self): return hash(self.key())


def num(v): return E("num", Fr(v))


class _Fun:
    def __init__(self, name): self.name = name
    def __call__(self, u): return E("fun", self.name, u)


def _unsupported(*_):
    raise Unsupported("integral")


NAMES = {
    "Integer": num, "Rational": lambda a, b: num(Fr(a, b)), "pi": E("pi"),
    **{n: _Fun(n) for n in ("sin", "cos", "tan", "exp", "log", "Abs")},
    "Integral": _unsupported,
}


def parse(text, var):
    # only text printed by our own engine
    return eval(text, {"__builtins__": {}}, {**NAMES, var: E("var", var)})  # noqa: S307


def has_var(e):
    return e.kind == "var" or any(has_var(a) for a in e.args if isinstance(a, E))


def lean_num(v):
    v = Fr(v)
    return f"({v.numerator}:ℝ)" if v.denominator == 1 else f"({v.numerator}/{v.denominator}:ℝ)"


FUN = {"sin": "Real.sin", "cos": "Real.cos", "tan": "Real.tan", "exp": "Real.exp", "log": "Real.log", "arctan": "Real.arctan", "arcsin": "Real.arcsin"}


def lean(e):
    k, a = e.kind, e.args
    if k == "num": return lean_num(a[0])
    if k == "var": return "x"
    if k == "pi": return "Real.pi"
    if k == "add": return f"({lean(a[0])} + {lean(a[1])})"
    if k == "mul": return f"({lean(a[0])} * {lean(a[1])})"
    if k == "neg": return f"(-{lean(a[0])})"
    if k == "apow": return f"({lean_num(a[0])} ^ {lean(a[1])})"
    if k == "cbrt": return f"({lean(a[0])} ^ (3⁻¹:ℝ))"
    if k == "root": return f"({lean(a[0])} ^ ({a[1]}⁻¹:ℝ))"
    if k == "fun":
        return f"|{lean(a[1])}|" if a[0] == "Abs" else f"{FUN[a[0]]} ({lean(a[1])})"
    if k == "pow":
        b, p = a
        s = lean(b)
        if p.denominator == 2:
            s = f"√({s})"
        elif p.denominator != 1:
            raise Unsupported("root of order above 2")
        n = p.numerator
        if n < 0:
            s = f"({s})⁻¹"
        return f"({s} ^ {abs(n)})" if abs(n) != 1 else f"({s})"
    raise Unsupported(k)


def positive(e):
    """Structurally positive, so that `positivity` proves it."""
    k, a = e.kind, e.args
    if k == "num": return a[0] > 0
    if k in ("pi", "apow"): return True
    if k == "fun": return a[0] == "exp"
    if k == "add": return (positive(a[0]) and nonneg(a[1])) or (nonneg(a[0]) and positive(a[1]))
    if k == "mul": return positive(a[0]) and positive(a[1])
    if k == "pow": return positive(a[0])
    if k in ("cbrt", "root"): return positive(a[0])
    return False


def nonneg(e):
    k, a = e.kind, e.args
    if positive(e) or (k == "num" and a[0] >= 0): return True
    if k == "fun": return a[0] == "Abs"
    if k == "add" or k == "mul": return nonneg(a[0]) and nonneg(a[1])
    if k == "pow": return nonneg(a[0]) or a[1].denominator == 2 or (a[1].denominator == 1 and a[1].numerator % 2 == 0)
    return False


# ---------- one proof ----------

class Proof:
    def __init__(self):
        self.hyps = {}      # E -> (name, "pos" | "ne")
        self.order = []

    # domain ---------------------------------------------------------------
    def need(self, e, how):
        if not has_var(e) or positive(e):
            return
        old = self.hyps.get(e)
        if old is None:
            self.hyps[e] = [f"h{len(self.hyps)}", how]
            self.order.append(e)
        elif how == "pos":
            old[1] = "pos"

    def domain(self, e):
        k, a = e.kind, e.args
        if k == "pow":
            if a[1].denominator != 1: self.need(a[0], "pos")
            elif a[1] < 0 and a[0].kind not in ("cbrt", "root"): self.need(a[0], "ne")
        if k in ("cbrt", "root"): self.need(a[0], "pos")
        if k == "fun" and a[0] == "log":
            u = a[1]
            if u.kind == "fun" and u.args[0] == "Abs": self.need(u.args[1], "ne")
            elif not self.pos_term(u): self.need(u, "pos")
        if k == "fun" and a[0] == "Abs": self.need(a[1], "ne")
        if k == "fun" and a[0] == "tan":
            self.need(E("fun", "cos", a[1]), "ne")
        for b in a:
            if isinstance(b, E): self.domain(b)

    def pos_term(self, e, collect=True):
        """0 < e for products of even powers and |u|^n; the factors are required to be nonzero."""
        k, a = e.kind, e.args
        if k == "mul":
            l, r = self.pos_term(a[0]), self.pos_term(a[1])
            return f"(mul_pos {l} {r})" if l and r else None
        if k == "fun" and a[0] == "Abs":
            self.need(a[1], "ne")
            return f"(abs_pos.2 {self.ne(a[1])})"
        if k == "pow" and a[1].denominator == 1:
            n = abs(a[1].numerator)
            if n % 2 == 0:
                self.need(a[0], "ne")
                t = f"(Even.pow_pos (by decide : Even {n}) {self.ne(a[0])})"
            else:
                t = self.pos_term(a[0])
                if not t: return None
                if n > 1: t = f"(pow_pos {t} {n})"
            if a[1] < 0:
                # the inverse is written (u⁻¹)^n
                t = f"(by have h := {t}; simpa using inv_pos.2 h)"
            return t
        return None

    def pos(self, e):
        h = self.hyps.get(e)
        if h and h[1] == "pos": return h[0]
        t = self.pos_term(e) if has_var(e) and not positive(e) else None
        if t: return t
        if positive(e) or not has_var(e): return f"(by positivity : (0:ℝ) < {lean(e)})" if ALT[0] or getattr(self, "ascribe", False) else "(by positivity)"
        raise Unsupported("positivity of " + lean(e))

    def ne(self, e):
        if e.kind in ("cbrt", "root"): return f"(Real.rpow_pos_of_pos {self.pos(e.args[0])} _).ne'"
        h = self.hyps.get(e)
        if h: return h[0] + ".ne'" if h[1] == "pos" else h[0]
        if has_var(e) and not positive(e):
            t = self.pos_term(e)
            if t: return t + ".ne'"
        if e.kind == "pow" and e.args[1] == Fr(1, 2):
            return f"(Real.sqrt_pos.2 {self.pos(e.args[0])}).ne'"
        if e.kind == "fun" and e.args[0] == "log" and e.args[1].kind == "num":
            return "(Real.log_pos (by norm_num)).ne'"
        if positive(e): return "(by positivity)"
        if not has_var(e): return "(by norm_num)"
        raise Unsupported("nonzero " + lean(e))

    # derivative: (expression, proof term) -----------------------------------
    def diff(self, e):
        k, a = e.kind, e.args
        if not has_var(e): return num(0), f"(d_const ({lean(e)}))"
        if k == "var": return num(1), "d_id"
        if k == "add":
            (d1, p1), (d2, p2) = self.diff(a[0]), self.diff(a[1])
            return d1 + d2, f"(d_add {p1} {p2})"
        if k == "mul":
            (d1, p1), (d2, p2) = self.diff(a[0]), self.diff(a[1])
            return d1 * a[1] + a[0] * d2, f"(d_mul {p1} {p2})"
        if k == "cbrt":
            d, p = self.diff(a[0])
            return d * E("pow", e, Fr(-2)) * num(Fr(1, 3)), f"(d_cbrt {p} {self.pos(a[0])})"
        if k == "root":
            d, p = self.diff(a[0])
            n = a[1]
            return d * E("pow", e, Fr(1 - n)) * num(Fr(1, n)), f"(d_root{n} {p} {self.pos(a[0])})"
        if k == "apow":
            d, p = self.diff(a[1])
            return e * E("fun", "log", num(a[0])) * d, f"(d_rpow {lean_num(a[0])} (by norm_num) {p})"
        if k == "fun":
            name, u = a
            if name == "log" and u.kind == "fun" and u.args[0] == "Abs":
                w = u.args[1]
                d, p = self.diff(w)
                return d * E("pow", w, Fr(-1)), f"(d_logabs {p} {self.ne(w)})"
            d, p = self.diff(u)
            if name == "Abs": return e * E("pow", u, Fr(-1)) * d, f"(d_abs {p} {self.ne(u)})"
            if name == "log": return d * E("pow", u, Fr(-1)), f"(d_log {p} {self.ne(u)})"
            if name == "exp": return e * d, f"(d_exp {p})"
            if name == "sin": return E("fun", "cos", u) * d, f"(d_sin {p})"
            if name == "cos": return E("neg", E("fun", "sin", u)) * d, f"(d_cos {p})"
            if name == "tan":
                c = E("fun", "cos", u)
                return E("pow", c, Fr(-2)) * d, f"(d_tan {p} {self.ne(c)})"
            if name == "arctan": return E("pow", num(1) + E("pow", u, Fr(2)), Fr(-1)) * d, f"(d_arctan {p})"
            raise Unsupported("derivative of " + name)
        if k == "pow":
            b, q = a
            base = b
            d, p = self.diff(b)
            if q.denominator == 2:
                base = E("pow", b, Fr(1, 2))
                d, p = d * E("pow", base, Fr(-1)) * num(Fr(1, 2)), f"(d_sqrt {p} {self.pos(b)})"
            n = q.numerator
            if n < 0:
                inv = E("pow", base, Fr(-1))
                d, p = E("neg", d) * E("pow", base, Fr(-2)), f"(d_inv {p} {self.ne(base)})"
                base = inv
            n = abs(n)
            if n > 1:
                if q.denominator == 2 and q.numerator > 0: lower = E("ipow", b, n - 1)
                else: lower = E("ipow0", base, n - 1)
                d, p = num(n) * lower * d, f"(d_pow {p} {n - 1} {lean_num(n)} (by norm_num))"
            return d, p
        raise Unsupported(k)


def lean2(e):
    """lean(), and the shapes that only derivatives have (u^1, √u^(even), u⁻¹^n)."""
    k, a = e.kind, e.args
    if k == "ipow0": return f"({lean(a[0])} ^ {a[1]})"
    if k == "ipow": return f"(√({lean(a[0])}) ^ {a[1]})"
    if k in ("add", "mul"): return f"({lean2(a[0])} {'+' if k == 'add' else '*'} {lean2(a[1])})"
    if k == "neg": return f"(-{lean2(a[0])})"
    if k == "pow" and a[0].kind == "pow" and a[0].args[1] == Fr(1, 2) and a[1] < 0:
        s = f"(√({lean(a[0].args[0])}))⁻¹"
        return f"({s} ^ {-a[1].numerator})" if a[1] != -1 else f"({s})"
    return lean(e)


# ---------- the last equality ----------

TAC = "by linarith [Real.pi_pos]"
TRIG_NAMES = "Real.sin_neg, Real.cos_neg, Real.sin_add, Real.cos_add, Real.sin_pi_div_two, Real.cos_pi_div_two, Real.sin_pi_div_three, Real.cos_pi_div_three, Real.sin_pi_div_four, Real.cos_pi_div_four, Real.sin_pi_div_six, Real.cos_pi_div_six, Real.sin_zero, Real.cos_zero, sin_pi_div_12, cos_pi_div_12"


def trig_value(alg, k, name):
    """sin or cos of kπ/12, and the angle written as a sum of standard angles"""
    v = alg.surd((sp.sin if name == "sin" else sp.cos)(sp.Rational(k, 12) * sp.pi).rewrite(sp.sqrt).expand(func=True))
    q, rem = divmod(abs(k), 6)
    parts = ["Real.pi / 2"] * q + {0: [], 1: ["Real.pi / 12"], 2: ["Real.pi / 6"], 3: ["Real.pi / 4"], 4: ["Real.pi / 3"], 5: ["Real.pi / 6", "Real.pi / 4"]}[rem]
    total = " + ".join(parts) or "0"
    if k >= 48:
        # expanding many right angles doubles the terms each time: whole turns are removed first
        turns, rest = divmod(k, 24)
        total = f"{trig_value(alg, rest, name)[1]} + (({turns}:ℕ):ℝ) * (2 * Real.pi)"
    return v, f"-({total})" if k < 0 else total


def trig_simp(k):
    return (["simp only [Real.sin_add_nat_mul_two_pi, Real.cos_add_nat_mul_two_pi]"] if k >= 48 else []) + [f"simp only [{TRIG_NAMES}]"]



DONE = "first | done | ring1 | (ring_nf; done)"


def pi_shift(p):
    """kπ + mx"""
    v = sp.Symbol("PI"), sp.Symbol("X")
    return p.free_symbols == set(v) and p.is_polynomial(*v) and sp.Poly(p, *v).total_degree() == 1


class Algebra:
    """Turns expressions into polynomials in atoms and finds linear_combination coefficients.

    raw(e) has one symbol for every function value as it is written; `equals`
    holds proved equations  raw symbol = polynomial in canonical symbols.
    """

    def __init__(self, proof):
        self.pr = proof
        self.atoms, self.text = {}, {}      # Lean text <-> symbol
        self.inv = []       # (raw base, inverse symbol, proof, Lean text of base)
        self.roots = []     # (symbol, raw base, proof of √u ^ 2 = u)
        self.cubes = []     # (symbol, raw base, proof of (∛u) ^ 3 = u)
        self.nroots = []    # (symbol, raw base, proof of (ⁿ√u) ^ n = u, n)
        self.trig = {}      # argument -> (sin symbol, cos symbol)
        self.angles = []    # (argument, its raw polynomial), for SPLIT
        self.equals = {}    # raw symbol -> (canonical polynomial, lemma name)
        self.canonical = {}  # (kind, argument polynomial) -> symbol, raw argument
        self.lines_, self.count, self.prefix = [], 0, "e"
        self.base = {}

    def atom(self, text):
        if text not in self.atoms:
            s = sp.Symbol(f"a{len(self.atoms)}")
            self.atoms[text], self.text[s] = s, text
        return self.atoms[text]

    def lemma(self, statement, body):
        self.count += 1
        name = f"{self.prefix}{self.count}"
        self.lines_.append(f"have {name} : {statement} := by")
        self.lines_ += ["  " + b for b in body]
        return name

    def equal(self, sym, target, body):
        """records the lemma  text of sym = target"""
        name = self.lemma(f"{self.text[sym]} = {self.show(target)}", body)
        self.equals[sym] = (sp.expand(target), name)
        return sym

    def canon(self, p):
        p = sp.expand(p)
        for s in p.free_symbols & set(self.equals): p = p.subs(s, self.equals[s][0])
        return sp.expand(p)

    def split(self, p):
        """p = canon(p) + Σ Q·(symbol − value); returns the pairs (Q, lemma)"""
        p, out = sp.expand(p), []
        for s in sorted(p.free_symbols & set(self.equals), key=str):
            v, name = self.equals[s]
            q = sp.expand(p.subs(s, v))
            out.append((sp.expand(sp.cancel((p - q) / (s - v))), name))
            p = q
        return p, out

    # sin(nB), cos(nB), exp(nB) are written with one base argument B
    def prepare(self, exprs):
        args = {"trig": {}, "exp": {}}

        def walk(e):
            if EXPSUM[0] and e.kind == "fun" and e.args[0] == "exp" and e.args[1].kind == "add":
                for term in e.args[1].args: walk(E("fun", "exp", term))
                return
            if e.kind == "fun" and e.args[0] in ("sin", "cos", "tan", "exp"):
                args["exp" if e.args[0] == "exp" else "trig"][e.args[1]] = True
            for b in e.args:
                if isinstance(b, E): walk(b)
        for e in exprs: walk(e)
        for kind, table in args.items():
            groups = []
            for e in table:
                p = sp.expand(self.plain(e))
                if p == 0 or (kind == "trig" and pi_shift(p)): continue
                for g in groups:
                    r = sp.cancel(p / g[0][1])
                    if r.is_Rational:
                        g.append((e, p, Fr(int(r.p), int(r.q))))
                        break
                else:
                    groups.append([(e, p, Fr(1))])
            for g in groups:
                if len(g) == 1: continue
                unit = Fr(math.gcd(*[abs(r.numerator) for *_, r in g]), math.lcm(*[r.denominator for *_, r in g]))
                b, sign = min(((e, r / unit) for e, _, r in g if abs(r) == unit), key=lambda t: len(lean(t[0])), default=(None, 1))
                unit *= sign
                btext = lean(b) if b else f"({lean_num(unit)} * {lean(g[0][0])})"
                for e, _, r in g:
                    if lean(e) != btext: self.base[(kind, e)] = (btext, int(r / unit))

    def plain(self, e):
        k, a = e.kind, e.args
        if k == "num": return sp.Rational(a[0].numerator, a[0].denominator)
        if k == "var": return sp.Symbol("X")
        if k == "pi": return sp.Symbol("PI")
        if k == "add": return self.plain(a[0]) + self.plain(a[1])
        if k == "mul": return self.plain(a[0]) * self.plain(a[1])
        if k == "neg": return -self.plain(a[0])
        if k == "pow" and a[1].denominator == 1: return self.plain(a[0]) ** a[1].numerator
        return sp.Symbol("T_" + re.sub(r"\W", "_", lean(e)))

    def shifted(self, arg, which):
        """sin or cos of  kπ/12 + (multiple of x)  by the addition theorem"""
        t = lean(arg)
        sym = self.atom(f"Real.{which} ({t})")
        if sym in self.equals: return sym
        p = sp.expand(self.plain(arg))
        k, m = p.coeff(sp.Symbol("PI"), 1) * 12, p.coeff(sp.Symbol("X"), 1)
        sub = m < 0
        m = abs(m)
        y = E("var", "x") if m == 1 else num(Fr(int(m.p), int(m.q))) * E("var", "x")
        s, c = self.sincos(y, "sin"), self.sincos(y, "cos")
        names = []
        vals = []
        for f in ("sin", "cos"):
            key = ("angle", int(k), f)
            if key not in self.canonical:
                v, total = trig_value(self, int(k), f)
                self.canonical[key] = (v, self.lemma(f"Real.{f} ({total}) = {self.show(v)}", [*trig_simp(int(k)), DONE]), total)
            vals.append(self.canonical[key][0]); names.append(self.canonical[key][1]); total = self.canonical[key][2]
        sk, ck = vals
        if sub: s_ = -s
        else: s_ = s
        v = sk * c + ck * s_ if which == "sin" else ck * c - sk * s_
        return self.equal(sym, self.canon(v), [f"rw [show ({t} : ℝ) = ({total}) {'-' if sub else '+'} {lean(y)} by ring, Real.{which}_{'sub' if sub else 'add'}, {', '.join(names)}]", self.certificate(v, self.canon(v))])

    def sincos(self, arg, which):
        t = lean(arg)
        if has_var(arg) and not isinstance(self, Const):
            p = sp.expand(self.plain(arg))
            if pi_shift(p) and (12 * p.coeff(sp.Symbol("PI"), 1)).is_Integer: return self.shifted(arg, which)
        b, m = self.base.get(("trig", arg), (t, 1))
        if SPLIT[0] and b == t and t not in self.trig and has_var(arg):
            value = self.canon(self.raw(arg))
            for other, raw0 in self.angles:
                if value != -self.canon(raw0): continue
                s0, c0 = self.trig[other]
                sym = self.atom(f"Real.{which} ({t})")
                if sym in self.equals: return sym
                return self.equal(sym, -s0 if which == "sin" else c0, [f"rw [show ({t} : ℝ) = -({other}) by first | (simp only [inv_inv]; ring1) | ({self.certificate(self.raw(arg), -raw0)}), Real.{which}_neg]", DONE])
            self.angles.append((t, self.raw(arg)))
        if b not in self.trig: self.trig[b] = (self.atom(f"Real.sin ({b})"), self.atom(f"Real.cos ({b})"))
        s, c = self.trig[b]
        if b == t: return s if which == "sin" else c
        sym = self.atom(f"Real.{which} ({t})")
        if sym in self.equals: return sym
        S, C = sp.Integer(0), sp.Integer(1)
        for _ in range(abs(m)): S, C = sp.expand(S * c + C * s), sp.expand(C * c - S * s)
        v = (S if m > 0 else -S) if which == "sin" else C
        total = " + ".join([b] * abs(m))
        total = f"-({total})" if m < 0 else total
        how = "first | ring1 | (simp only [inv_inv]; ring1)" if SPLIT[0] else "ring"
        return self.equal(sym, v, [f"refine (congrArg Real.{which} (show ({t} : ℝ) = {total} by {how})).trans ?_",
                                   "try simp only [Real.sin_neg, Real.cos_neg, Real.sin_add, Real.cos_add]", DONE])

    def same(self, kind, text, arg, body=()):
        """a function value; equal arguments written differently give one canonical symbol"""
        new = text not in self.atoms
        s = self.atom(text)
        if not new: return s, False
        raw = self.raw(arg)
        key = (kind, self.canon(raw))
        if key not in self.canonical:
            self.canonical[key] = (s, raw)
            return s, True
        first, raw1 = self.canonical[key]
        self.equal(s, first, [*body, "all_goals congr 1", f"all_goals first | done | ({self.certificate(raw, raw1)})"])
        return s, False

    def raw(self, e):
        k, a = e.kind, e.args
        if k == "num": return sp.Rational(a[0].numerator, a[0].denominator)
        if k == "var": return self.atom("x")
        if k == "pi": return self.atom("Real.pi")
        if k == "add": return self.raw(a[0]) + self.raw(a[1])
        if k == "mul": return self.raw(a[0]) * self.raw(a[1])
        if k == "neg": return -self.raw(a[0])
        if k == "ipow0": return self.raw(a[0]) ** a[1]
        if k == "ipow": return self.root(a[0]) ** a[1]
        if k == "apow": return self.same("apow", lean(e), a[1])[0]
        if k == "cbrt":
            if (a[0], 3) in getattr(self.pr, "powers", {}): return self.nroot(a[0], 3)
            s, new = self.same("cbrt", lean(e), a[0])
            if new: self.cubes.append((s, self.raw(a[0]), f"cube_cbrt _ {self.pr.pos(a[0])}"))
            return s
        if k == "root": return self.nroot(a[0], a[1])
        if k == "pow":
            b, q = a
            node = E("pow", b, Fr(1, 2)) if q.denominator == 2 else b
            n = q.numerator
            if n > 0 or node.kind == "num": return (self.root(b) if q.denominator == 2 else self.raw(b)) ** n
            return self.inverse(node) ** (-n)
        if k == "fun":
            name, u = a
            if name in ("sin", "cos"): return self.sincos(u, name)
            if name == "tan":
                t = self.atom(f"Real.tan ({lean(u)})")
                if t not in self.equals:
                    v = self.canon(self.sincos(u, "sin") * self.inverse(E("fun", "cos", u)))
                    self.equal(t, v, ["rw [Real.tan_eq_sin_div_cos, div_eq_mul_inv]",
                                      f"first | done | ({self.certificate(self.sincos(u, 'sin') * self.inverse(E('fun', 'cos', u)), v)})"])
                return t
            if name == "exp" and EXPSUM[0] and u.kind == "add" and has_var(u):
                s = self.atom(lean(e))
                if s in self.equals: return s
                both = self.raw(E("fun", "exp", u.args[0])) * self.raw(E("fun", "exp", u.args[1]))
                v = self.canon(both)
                return self.equal(s, v, ["rw [Real.exp_add]", f"first | done | ({self.certificate(both, v)})"])
            if name == "exp" and ("exp", u) in self.base: return self.exp_multiple(u)
            if name == "exp" and SPLIT[0] and has_var(u) and lean(e) not in self.atoms:
                arg = self.canon(self.raw(u))
                if ("exp", arg) not in self.canonical and ("exp", sp.expand(-arg)) in self.canonical:
                    other, raw0 = self.canonical["exp", sp.expand(-arg)]
                    b = self.text[other][len("Real.exp ("):-1]
                    i = self.exp_inverse(b, other)
                    return self.equal(self.atom(lean(e)), i, [f"rw [show ({lean(u)} : ℝ) = -({b}) by {self.certificate(self.raw(u), -raw0)}, Real.exp_neg]"])
            if name == "log" and u.kind == "fun" and u.args[0] == "Abs":
                return self.same("log", lean(e), u.args[1], ["simp only [Real.log_abs]"])[0]
            if name == "log" and u in getattr(self.pr, "logs", {}) and lean(e) not in self.atoms:
                terms = self.pr.logs[u]
                powers = [(E("pow", b, Fr(m)), b, m) for b, m in terms]
                w = product([p for p, _, _ in powers])
                value = sum(m * self.raw(E("fun", "log", b)) for b, m in terms)
                rws = [f"show {lean(u)} = {lean(w)} by {self.certificate(self.raw(u), self.raw(w))}"]
                nonzero = [f"(pow_ne_zero {abs(m)} {self.pr.ne(E('pow', b, Fr(1 if m > 0 else -1)))} : {lean(p)} ≠ 0)" if abs(m) > 1 else f"({self.pr.ne(p)} : {lean(p)} ≠ 0)" for p, b, m in powers]
                # the product is nested to the left: the last factor is split off first
                rws += [f"Real.log_mul (mul_ne_zero_all) {nonzero[i]}" for i in range(len(powers) - 1, 0, -1)]
                for i, r in enumerate(rws[1:]):
                    k = len(powers) - 1 - i
                    left = nonzero[0]
                    for j in range(1, k): left = f"(mul_ne_zero {left} {nonzero[j]})"
                    rws[i + 1] = r.replace("(mul_ne_zero_all)", left)
                return self.equal(self.atom(lean(e)), self.canon(value), [f"rw [{', '.join(rws)}]", "try simp only [Real.log_pow, Real.log_inv]", f"first | done | ({self.certificate(value, self.canon(value))}) | (push_cast; ring)"])
            if name == "log": return self.same("log", lean(e), u, ["try simp only [Real.log_abs]"])[0]
            if name == "Abs" and has_var(u) and isinstance(self.pr, Interval):
                s = self.atom(lean(e))
                if s not in self.equals:
                    n = self.pr.ne(u)
                    pos = n.endswith(".ne'")
                    self.equal(s, self.canon(self.raw(u) if pos else -self.raw(u)),
                               [f"rw [abs_of_{'pos' if pos else 'neg'} {n[:-4] if pos else n[:-3]}]", f"first | done | ({self.certificate(self.raw(u) if pos else -self.raw(u), self.canon(self.raw(u) if pos else -self.raw(u)))})"])
                return s
            return self.same(name, lean(e), u)[0]
        raise Unsupported(k)

    def exp_multiple(self, u):
        b, m = self.base[("exp", u)]
        t, n = lean(u), abs(m)
        s = self.atom(f"Real.exp ({t})")
        if s in self.equals: return s
        x = self.atom(f"Real.exp ({b})")
        if m > 0: v, arg, lem = x ** n, f"(({n}:ℕ):ℝ) * {b}", "exp_mul_nat"
        else: v, arg, lem = self.exp_inverse(b, x) ** n, f"-((({n}:ℕ):ℝ) * {b})", "exp_neg_mul_nat"
        return self.equal(s, v, [f"refine (congrArg Real.exp (show ({t} : ℝ) = {arg} by push_cast; ring)).trans ?_", f"rw [{lem}]", DONE])

    def exp_inverse(self, b, x):
        i = self.atom(f"(Real.exp ({b}))⁻¹")
        if not any(j == i for _, j, *_ in self.inv):
            self.inv.append((x, i, f"mul_inv_cancel₀ (Real.exp_pos ({b})).ne'", f"Real.exp ({b})"))
        return i

    def root(self, b):
        text = f"√({lean(b)})"
        if text not in self.atoms:
            w = getattr(self.pr, "squares", {}).get(b)
            if w is not None:
                s = self.atom(text)
                v = self.canon(self.raw(w))
                if w.kind == "mul" and w.args[0].kind == "fun" and w.args[0].args[0] == "exp":
                    V = w.args[1].args[0]      # √U = eˣ·√V
                    square = f"rw [mul_pow, Real.sq_sqrt (by positivity : (0:ℝ) ≤ {lean(V)})]; {self.certificate(self.raw(b), self.raw(w.args[0]) ** 2 * self.raw(V))}"
                    return self.equal(s, v, [f"rw [show {lean(b)} = {lean(w)} ^ 2 by {square}]",
                                             f"rw [Real.sqrt_sq (by positivity)]", f"first | done | ({self.certificate(self.raw(w), v)})"])
                return self.equal(s, v, [f"rw [show {lean(b)} = {lean(w)} ^ 2 by {self.certificate(self.raw(b), self.raw(w) ** 2)}]",
                                         f"rw [Real.sqrt_sq {self.pr.pos(w)}.le]", f"first | done | ({self.certificate(self.raw(w), v)})"])
            u = self.canon(self.raw(b))
            for s0, raw0, _ in self.roots:
                k = sp.cancel(u / self.canon(raw0))
                if k.is_Rational and k > 0 and k != 1 and sp.sqrt(k).is_Rational:
                    k = sp.sqrt(k)
                    return self.equal(self.atom(text), k * s0, [f"rw [sqrt_scale (q := {self.show(k)}) (r := {self.text[s0][2:-1]}) (by norm_num) (by {self.certificate(self.raw(b), k ** 2 * raw0)})]", DONE])
            for i, (s0, raw0, pr0) in enumerate(self.roots):
                for s1, raw1, _ in self.roots[i + 1:]:
                    if has_var(b) and u != 0 and sp.expand(u - self.canon(raw0) * self.canon(raw1)) == 0:
                        a0, a1 = self.text[s0], self.text[s1]
                        return self.equal(self.atom(text), s0 * s1, [f"exact sqrt_mul_val (a := {a0[2:-1]}) (b := {a1[2:-1]}) {pr0[len('Real.sq_sqrt '):]} (by {self.certificate(self.raw(b), raw0 * raw1)})"])
        s, new = self.same("sqrt", text, b)
        if new:
            try: fact = f"Real.sq_sqrt ({self.pr.pos(b)} : (0:ℝ) < {lean(b)}).le"
            except Unsupported:
                fact = zero_at_end(self.pr, b)
                if not fact: raise
            self.roots.append((s, self.raw(b), fact))
        return s

    def nroot(self, b, n):
        text = lean(E("cbrt", b) if n == 3 else E("root", b, n))
        if text not in self.atoms:
            w = getattr(self.pr, "powers", {}).get((b, n))
            if w is not None:
                s = self.atom(text)
                v = self.canon(self.raw(w))
                return self.equal(s, v, [f"rw [root_val{n} (b := {lean(b)}) (w := {lean(w)}) {self.pr.pos(w)}.le (by {self.certificate(self.raw(b), self.raw(w) ** n)})]",
                                         f"first | done | ({self.certificate(self.raw(w), v)})"])
        s, new = self.same(f"root{n}", text, b)
        if new: self.nroots.append((s, self.raw(b), f"root_pow{n} ({lean(b)}) {self.pr.pos(b)}", n))
        return s

    def inverse(self, node):
        text = lean(node)
        s, new = self.same("inv", f"({text})⁻¹", node)
        if new: self.inv.append((self.raw(node), s, f"mul_inv_cancel₀ ({self.pr.ne(node)} : {text} ≠ 0)", text))
        return s

    def poly(self, e): return self.canon(self.raw(e))

    def sqrt_atom(self, p):
        t = f"√({lean_num(p)})"
        new = t not in self.atoms
        s = self.atom(t)
        if isinstance(self, Const): self.val[s] = math.sqrt(p)
        if new: self.roots.append((s, sp.Integer(p), f"Real.sq_sqrt (by norm_num : (0:ℝ) ≤ {lean_num(p)})"))
        return s

    def surd(self, s):
        """sympy number with square roots of rationals → polynomial in √p"""
        out = sp.Integer(0)
        for term in sp.Add.make_args(sp.expand(sp.radsimp(sp.expand(s)))):
            v = sp.Integer(1)
            for f in sp.Mul.make_args(term):
                if f.is_Rational: v *= f
                elif f.is_Pow and f.exp == sp.Rational(1, 2) and f.base.is_Rational:
                    c = sp.Rational(1, f.base.q)
                    for p, k in sp.factorint(int(f.base.p * f.base.q)).items():
                        c *= sp.Integer(p) ** (k // 2) * (self.sqrt_atom(p) if k % 2 else 1)
                    v *= c
                else: raise Unsupported("constant " + str(f))
            out += v
        return sp.expand(out)

    def show(self, p):
        p = sp.expand(p)
        if p == 0: return "(0:ℝ)"
        syms = sorted(p.free_symbols, key=lambda s: int(s.name[1:]))
        if not syms: return lean_num(Fr(int(p.p), int(p.q)))
        out = []
        for mono, c in sp.Poly(p, *syms).terms():
            fs = [lean_num(Fr(int(c.p), int(c.q)))] if c != 1 or not any(mono) else []
            fs += [self.wrap(s) if n == 1 else f"{self.wrap(s)} ^ {n}" for s, n in zip(syms, mono) if n]
            out.append(" * ".join(fs))
        return "(" + " + ".join(out) + ")"

    def wrap(self, s):
        t = self.text[s]
        return t if re.fullmatch(r"\w+", t) else f"({t})"

    def elimination_order(self):
        """the inverses, longest base first, and always before the inverses that
        their own base contains (tan x = sin x · (cos x)⁻¹), which would come back"""
        left, out = sorted(self.inv, key=lambda t: -len(t[3])), []
        while left:
            inside = [self.canon(t[0]).free_symbols for t in left]
            k = next((k for k, t in enumerate(left) if not any(t[1] in s for j, s in enumerate(inside) if j != k)), 0)
            out.append(left.pop(k))
        return out

    def eliminate(self, front, p, relation):
        for u0, i, proof, _ in self.elimination_order():
            if p == 0: break
            n = sp.degree(p, i) if p.has(i) else 0
            if n == 0: continue
            u = self.canon(u0)
            coef = {m[0]: c for m, c in sp.Poly(p, i).terms()}
            rest, nxt = sp.Integer(0), sp.Integer(0)
            for k, a in coef.items():
                nxt += a * u ** (n - k)
                rest += a * i ** k * sum((u * i) ** m for m in range(n - k))
            nxt, rest = sp.expand(nxt), sp.expand(rest)
            if rest != 0: relation(-front, rest, proof, u0, -i)
            front, p = front * i ** n, nxt
        return front, p

    def certificate(self, left, right):
        """linear_combination proving left = right (raw polynomials)"""
        p, eqs = self.split(left - right)
        parts = [(sp.Integer(1), q, n) for q, n in eqs]

        def relation(front, q, proof, raw, sign):
            """front·q·(relation with the canonical base), from the relation with the raw base"""
            parts.append((front, q, proof))
            for q2, n in self.split(raw)[1]: parts.append((front, sp.expand(sign * q * q2), n))

        front = sp.Integer(1)
        if SPLIT[0]:
            # the roots first: their radicands may contain inverses
            radicals = [(s, u, pr, n) for s, u, pr, n in [*self.nroots, *((s, u, pr, 3) for s, u, pr in self.cubes), *((s, u, pr, 2) for s, u, pr in self.roots)]]
            for _ in range(3):
                for s, u, pr, n in radicals:
                    if p == 0 or not p.has(s) or sp.degree(p, s) < n: continue
                    q, r = sp.div(p, s ** n - self.canon(u), s)
                    relation(front, sp.expand(q), pr, u, sp.Integer(1))
                    p = sp.expand(r)
                front, p = self.eliminate(front, p, relation)
        front, p = self.eliminate(front, p, relation)
        if p != 0:
            gens, rels, proofs = [], [], []
            for s, u, pr in sorted(self.roots, key=lambda t: -len(self.text[t[0]])):
                gens.append(s); rels.append(s ** 2 - self.canon(u)); proofs.append((pr, u))
            for s, u, pr in self.cubes:
                gens.insert(0, s); rels.insert(0, s ** 3 - self.canon(u)); proofs.insert(0, (pr, u))
            for s, u, pr, n in self.nroots:
                gens.insert(0, s); rels.insert(0, s ** n - self.canon(u)); proofs.insert(0, (pr, u))
            for t, (s, c) in self.trig.items():
                gens += [c, s]; rels.append(c ** 2 + s ** 2 - 1); proofs.append((f"Real.cos_sq_add_sin_sq ({t})", sp.Integer(0)))
            if not rels: raise Unsupported("the two sides do not agree")
            gens += sorted(p.free_symbols.union(*[r.free_symbols for r in rels]) - set(gens), key=str)
            qs, r = sp.reduced(p, rels, *gens, order="lex")
            if sp.expand(r) != 0: raise Unsupported("the two sides do not agree")
            for q, (pr, u) in zip(qs, proofs):
                if q != 0: relation(front, sp.expand(q), pr, u, sp.Integer(1))
        parts = [t for t in parts if t[1] != 0]
        if not parts: return "ring"
        return "linear_combination " + " + ".join(f"{self.show(f)} * {self.show(q)} * ({pr})" for f, q, pr in parts)


def zero_at_end(pr, b):
    """√b ^ 2 = b on a closed interval where b vanishes at an end point"""
    if not getattr(pr, "closed", False): return None
    if lean(b) == "Real.sin (x)" and pr.a >= 0 and pr.b < 3.15:
        return "Real.sq_sqrt (Real.sin_nonneg_of_nonneg_of_le_pi (by linarith [hx.1]) (by linarith [hx.2]))"
    if "Real.cos (x)" in lean(b) and b.kind == "add": return f"Real.sq_sqrt (by linarith [Real.neg_one_le_cos x] : (0:ℝ) ≤ {lean(b)})"
    return None


def equality(pr, left, right, prepare=None):
    """Tactic lines proving lean2(left) = lean(right)."""
    if SPLIT[0] and isinstance(pr, Interval):
        # roots that appear only here, such as √(tan (π/2 - x))
        pts = [pr.a + (pr.b - pr.a) * t for t in (0.11, 0.29, 0.47, 0.68, 0.91)]
        more = split_radicals([left, right], pts)
        pr.powers = {**more, **getattr(pr, "powers", {})}
        pr.logs = split_logs([left, right], pts)
        pr.squares = {**{U: w for (U, n), w in more.items() if n == 2}, **getattr(pr, "squares", {})}
    alg = Algebra(pr)
    alg.prepare([left, right, *getattr(pr, "powers", {}).values()])
    if prepare: prepare(alg)
    l, r = alg.raw(left), alg.raw(right)
    cert = alg.certificate(l, r)
    return alg.lines_ + [cert]


def exp_multiples(exprs):
    """√U = eˣ·√V for two roots in the claim (the denominators of √V were cleared)"""
    roots, x, found = [], E("var", "x"), {}
    for e in exprs:
        for t in walk_all(e):
            if t.kind == "pow" and t.args[1].denominator == 2 and has_var(t) and "Real.exp" in lean(t) and t.args[0] not in roots: roots.append(t.args[0])
    for U in roots:
        for V in roots:
            if U == V or not positive(V): continue
            if all(abs(numeric(U, p) - math.exp(2 * p) * numeric(V, p)) < 1e-9 * abs(numeric(U, p)) for p in (-0.7, 0.2, 0.9)):
                found[U] = E("fun", "exp", x) * E("pow", V, Fr(1, 2))
    return found


CBRT = [
    "have cube_cbrt : ∀ b : ℝ, 0 < b → (b ^ (3⁻¹:ℝ)) ^ 3 = b := fun b h => by",
    "  rw [← Real.rpow_natCast, ← Real.rpow_mul h.le]; norm_num",
    "have d_cbrt : ∀ {u : ℝ → ℝ} {u' y : ℝ}, HasDerivAt u u' y → 0 < u y →",
    "    HasDerivAt (fun y => (u y) ^ (3⁻¹:ℝ)) (u' * ((u y) ^ (3⁻¹:ℝ))⁻¹ ^ 2 * (1/3:ℝ)) y := by",
    "  intro u u' y h hp",
    "  refine (h.rpow_const (p := (3⁻¹:ℝ)) (Or.inl hp.ne')).congr_deriv ?_",
    "  have e : (u y) ^ ((3⁻¹:ℝ) - 1) = ((u y) ^ (3⁻¹:ℝ))⁻¹ ^ 2 := by",
    "    rw [← Real.rpow_neg hp.le, ← Real.rpow_natCast, ← Real.rpow_mul hp.le]; norm_num",
    "  rw [e]; ring",
]


def prove_anti(name, c):
    F, f = parse(c["F"], c["v"]), parse(c["f"], c["v"])
    pr = Split() if SPLIT[0] else Proof()
    if XPOS[0]:
        if not (c.get("points") and min(c["points"]) > 0): raise Unsupported("points on both sides of 0")
        bare = Split()
        bare.domain(F); bare.domain(f)
        if not needs_positive_x(bare, F, f): raise Unsupported("x > 0 is not needed")
        pr.need(E("var", "x"), "pos")
    pr.domain(F); pr.domain(f)
    pr.squares = exp_multiples([F, f])
    if SPLIT[0]:
        pts = [p for p in (-19.99 + 0.0137 * i for i in range(2920)) if pr.holds(p)]
        pts = pts[::max(1, len(pts) // 40)]
        split = split_radicals([F, f], pts) if pts else {}
        pr.powers = split
        pr.logs = split_logs([F, f], pts) if pts else {}
        pr.squares = {**pr.squares, **{U: w for (U, n), w in split.items() if n == 2}}
    # the powers of a root of x + √(x² + m) are read before Lean knows the radicand
    pr.ascribe = SPLIT[0] or bool(re.search(r"\^ \((?:[4-9]|\d\d+)⁻¹:ℝ\)", lean(F) + lean(f))) or "((x + (√(((x ^ 2)" in lean(F) and "√((x + " in lean(F) or "3⁻¹" in lean(F) \
        or bool(re.search(r"Real\.log \(\(x \+ \(√\(\(\(x \^ 2\) \+ \(\d+:ℝ\)\)\)\)\)\) \^ 2", lean(F)))
    hyps = "".join(f" ({pr.hyps[e][0]} : {'0 < ' + lean(e) if pr.hyps[e][1] == 'pos' else lean(e) + ' ≠ 0'})" for e in pr.order)
    d, term = pr.diff(F)
    tactics = equality(pr, d, f)
    lemmas = [*(CBRT if "3⁻¹" in lean(F) else []), *getattr(pr, "derived", [])]
    return "\n".join([
        f"theorem {name} (x : ℝ){hyps} :",
        f"    HasDerivAt (fun x : ℝ => {lean(F)}) ({lean(f)}) x := by",
        *("  " + t for t in lemmas),
        f"  have h : HasDerivAt (fun x : ℝ => {lean(F)}) ({lean2(d)}) x := {term}",
        "  refine h.congr_deriv ?_",
        *("  " + t for t in tactics)])


# ---------- definite integrals (P2) ----------

X = sp.Symbol("x", real=True)
UNITS = {2: (1, 1), 3: (2, 1), 5: (2, 1), 6: (5, 2), 7: (8, 3), 10: (3, 1), 13: (18, 5)}


def to_sympy(e):
    k, a = e.kind, e.args
    if k == "num": return sp.Rational(a[0].numerator, a[0].denominator)
    if k == "var": return X
    if k == "pi": return sp.pi
    if k == "add": return to_sympy(a[0]) + to_sympy(a[1])
    if k == "mul": return to_sympy(a[0]) * to_sympy(a[1])
    if k == "neg": return -to_sympy(a[0])
    if k == "cbrt": return to_sympy(a[0]) ** sp.Rational(1, 3)
    if k == "root": return to_sympy(a[0]) ** sp.Rational(1, a[1])
    if k == "pow": return to_sympy(a[0]) ** sp.Rational(a[1].numerator, a[1].denominator)
    if k == "apow": return sp.Rational(a[0].numerator, a[0].denominator) ** to_sympy(a[1])
    if k == "fun":
        return {"sin": sp.sin, "cos": sp.cos, "tan": sp.tan, "exp": sp.exp, "log": sp.log, "Abs": sp.Abs,
                "arctan": sp.atan, "arcsin": sp.asin}[a[0]](to_sympy(a[1]))
    raise Unsupported(k)


def from_sympy(s):
    if s.is_Rational: return num(Fr(int(s.p), int(s.q)))
    if s == sp.pi: return E("pi")
    if s == X: return E("var", "x")
    if s == sp.E: return E("fun", "exp", num(1))
    if s.is_Add or s.is_Mul:
        args = [from_sympy(a) for a in s.args]
        out = args[0]
        for a in args[1:]: out = E("add" if s.is_Add else "mul", out, a)
        return out
    if s.is_Pow and s.base.is_Rational and s.base > 0 and s.exp.has(X):
        return E("apow", Fr(int(s.base.p), int(s.base.q)), from_sympy(s.exp))
    if s.is_Pow and s.exp.is_Rational and s.exp.q <= 2:
        return E("pow", from_sympy(s.base), Fr(int(s.exp.p), int(s.exp.q)))
    if s.is_Pow and s.exp.is_Rational and s.exp.q > 3:
        return from_sympy(s.base) ** num(Fr(int(s.exp.p), int(s.exp.q)))
    if s.is_Function and len(s.args) == 1:
        u = s.args[0]
        if s.func == sp.asinh: return E("fun", "log", from_sympy(u + sp.sqrt(u ** 2 + 1)))
        if s.func == sp.log: return E("fun", "log", E("fun", "Abs", from_sympy(u)))
        n = {sp.sin: "sin", sp.cos: "cos", sp.tan: "tan", sp.exp: "exp", sp.atan: "arctan", sp.asin: "arcsin", sp.Abs: "Abs"}.get(s.func)
        if n: return E("fun", n, from_sympy(u))
    raise Unsupported(f"antiderivative with {type(s).__name__}")


def numeric(e, x=0.0):
    k, a = e.kind, e.args
    if k == "num": return float(a[0])
    if k == "var": return x
    if k == "pi": return math.pi
    if k == "add": return numeric(a[0], x) + numeric(a[1], x)
    if k == "mul": return numeric(a[0], x) * numeric(a[1], x)
    if k == "neg": return -numeric(a[0], x)
    if k == "cbrt": return numeric(a[0], x) ** (1 / 3)
    if k == "root": return numeric(a[0], x) ** (1 / a[1])
    if k == "pow": return numeric(a[0], x) ** float(a[1])
    if k == "apow": return float(a[0]) ** numeric(a[1], x)
    f = {"sin": math.sin, "cos": math.cos, "tan": math.tan, "exp": math.exp, "log": math.log, "Abs": abs,
         "arctan": math.atan, "arcsin": lambda t: math.asin(max(-1.0, min(1.0, t)))}
    return f[a[0]](numeric(a[1], x))


def radicals(e):
    """the pairs (radicand, order) of the roots in e"""
    for t in walk_all(e):
        if t.kind == "pow" and t.args[1].denominator == 2: yield t.args[0], 2
        if t.kind == "cbrt": yield t.args[0], 3
        if t.kind == "root": yield t.args[0], t.args[1]


def root_of(b, n, m):
    """the m-th power of the n-th root of b"""
    if n == 2: return E("pow", b, Fr(m, 2))
    r = E("cbrt", b) if n == 3 else E("root", b, n)
    return r if m == 1 else E("pow", r, Fr(m))


def sample(e, pts):
    try:
        vals = [numeric(e, p) for p in pts]
        return None if any(isinstance(v, complex) for v in vals) else vals
    except (ValueError, ZeroDivisionError, OverflowError): return None


def split_radical(U, n, others, pts):
    """w with ⁿ√U = w, where w is a product of powers of roots of simpler radicands
    (or, for a square root of a square, the square root itself)"""
    vals = sample(U, pts)
    if not has_var(U) or not vals or min(vals) <= 0: return None
    if n == 2 and any(True for _ in radicals(U)):
        # √(x + 2√(x-1)) = √(x-1) + 1 and the like
        roots = [E("pow", b, Fr(1, 2)) for b in others if b != U]
        forms = [f for r in roots for f in (r + num(1), r + num(-1), num(1) + num(-1) * r)]
        forms += [f for r in roots for t in roots if r != t for f in (r + t, r + num(-1) * t)]
        for w in forms:
            v = sample(w, pts)
            if not v or min(v) <= 0: continue
            q = [a / b ** 2 for a, b in zip(vals, v)]
            if max(q) - min(q) > 1e-9 * q[0]: continue
            k = sp.sqrt(sp.nsimplify(q[0], rational=True, tolerance=1e-10))
            if abs(float(k) ** 2 - q[0]) < 1e-9 * q[0]: return w if k == 1 else from_sympy(k) * w
        return None
    s = to_sympy(U)
    if s.has(sp.log, sp.Abs, sp.atan, sp.asin): return None
    s = s.replace(sp.tan, lambda t: sp.sin(t) / sp.cos(t)).replace(sp.cot, lambda t: sp.cos(t) / sp.sin(t))
    # e^(kx) as the powers of one symbol
    back = {}
    exps = s.atoms(sp.exp)
    ratios = [t.args[0] / X for t in exps]
    if exps and all(r.is_Rational for r in ratios):
        unit = sp.Rational(math.gcd(*[abs(r.p) for r in ratios]), math.lcm(*[r.q for r in ratios])) / n  # so that e^(unit·x) has whole powers
        T = sp.Symbol("T", positive=True)
        s = s.subs({t: T ** int(r / unit) for t, r in zip(exps, ratios)}, simultaneous=True)
        back = {T: sp.exp(unit * X)}
    top, bottom = sp.fraction(sp.cancel(sp.together(s)))
    constant, factors_ = sp.Integer(1), []
    for part, sign in ((top, 1), (bottom, -1)):
        c, fs = sp.factor_list(part)
        constant *= c ** sign
        factors_ += [(f, m * sign) for f, m in fs]
    outer, inner = [], []
    for f, m in factors_:
        p = from_sympy(f.subs(back))
        v = sample(p, pts)
        q = int(m / n)
        r = m - q * n
        if v and max(v) < 0:
            p, v = from_sympy(sp.expand(-f.subs(back))), [-x for x in v]
            if m % 2: constant = -constant
        # an even power outside the root may have either sign
        if not v or (min(v) <= 0 and (r or q % 2 or 0 in v)): return None
        if q: outer.append(E("pow", p, Fr(q)))
        if r: inner.append((p, r))
    if not constant.is_Rational or constant <= 0: return None
    top, exact = sp.integer_nthroot(int(constant.p), n)
    bottom, exact2 = sp.integer_nthroot(int(constant.q), n)
    if exact and exact2:
        if top != bottom: outer.append(num(Fr(int(top), int(bottom))))
    else: inner.append((num(Fr(int(constant.p), int(constant.q))), 1))
    if not outer and len(inner) == 1 and inner[0][1] == 1: return None
    parts_ = [root_of(p, n, r) for p, r in inner] + outer
    return product(parts_) if parts_ else None


def split_radicals(exprs, pts):
    found = [t for e in exprs for t in radicals(e)]
    squared = [b for b, n in found if n == 2]
    out = {}
    for U, n in found:
        if (U, n) not in out:
            w = split_radical(U, n, squared, pts)
            if w is not None: out[U, n] = w
    return out


def split_logs(exprs, pts):
    """U -> (terms, w) with U = w and log U = Σ m·log P: the factors of the argument of a logarithm"""
    found = {}
    for e in exprs:
        for t in walk_all(e):
            if not (t.kind == "fun" and t.args[0] == "log" and has_var(t)): continue
            U = t.args[1]
            vals = sample(U, pts)
            if not vals or min(vals) <= 0 or (U.kind == "fun" and U.args[0] == "Abs"): continue
            s = to_sympy(U)
            if s.has(sp.log, sp.Abs, sp.exp, sp.atan, sp.asin, sp.sin, sp.cos, sp.tan): continue
            top, bottom = sp.fraction(sp.cancel(sp.together(s)))
            terms = []
            for part, sign in ((top, 1), (bottom, -1)):
                c, fs = sp.factor_list(part)
                if c != 1: break
                terms += [(from_sympy(f), m * sign) for f, m in fs]
            else:
                if len(terms) > 1 or (terms and terms[0][1] != 1):
                    if all((v := sample(p, pts)) and min(v) > 0 for p, _ in terms): found[U] = terms
    return found


class Split(Proof):
    """Positivity of the factors of a radicand, proved from the conditions of the claim."""

    def __init__(self):
        super().__init__()
        self.derived, self.powers = [], {}

    def holds(self, x):
        """the hypotheses of the theorem at x"""
        try:
            for e in self.order:
                v = numeric(e, x)
                if isinstance(v, complex) or (v <= 1e-12 if self.hyps[e][1] == "pos" else abs(v) <= 1e-12): return False
        except (ValueError, ZeroDivisionError, OverflowError): return False
        return True

    def always(self, e):
        """is e > 0 at every x of a grid where the hypotheses hold?"""
        if not has_var(e): return numeric(e) > 0
        for i in range(2920):
            x = -19.99 + 0.0137 * i
            if not self.holds(x): continue
            v = sample(e, [x])
            if not v or v[0] <= 0: return False
        return True

    def pos(self, e):
        h = self.hyps.get(e)
        if h and h[1] == "pos": return h[0]
        if not has_var(e) or positive(e): return super().pos(e)
        k, a = e.kind, e.args
        if k in ("mul", "add") and all(self.always(t) for t in a):
            return f"({k}_pos {self.pos(a[0])} {self.pos(a[1])})"
        if k == "add":
            # √a - √b > 0
            for u, v in (a, a[::-1]):
                if u.kind == "pow" and u.args[1] == Fr(1, 2) and v.kind == "mul" and v.args[0] == num(-1) and v.args[1].kind == "pow" and v.args[1].args[1] == Fr(1, 2):
                    big, small = u.args[0], v.args[1].args[0]
                    if self.always(big + num(-1) * small):
                        return f"(by have := Real.sqrt_lt_sqrt ({self.pos(small)}).le (show {lean(small)} < {lean(big)} by linarith); linarith : (0:ℝ) < {lean(e)})"
        if k in ("cbrt", "root"): return f"(Real.rpow_pos_of_pos {self.pos(a[0])} ({3 if k == 'cbrt' else a[1]}⁻¹:ℝ))"
        if k == "pow":
            b, q = a
            t = self.pos_term(e) if q.denominator == 1 and q.numerator % 2 == 0 else None
            if t: return t
            if q.denominator == 2: t = f"(Real.sqrt_pos.2 {self.pos(b)})"
            else: t = self.pos(b)
            if q < 0: t = f"(inv_pos.2 {t})"
            if abs(q.numerator) > 1: t = f"(pow_pos {t} {abs(q.numerator)})"
            return t
        # such as a factor of a radicand: it has to follow from the hypotheses
        if not self.always(e): raise Unsupported("positivity of " + lean(e))
        name = f"q{len(self.derived)}"
        x = E("var", "x")
        hints = [self.hyps[u][0] for u in self.order if self.hyps[u][1] == "pos"]
        before = []
        # x⁻¹ in a condition: the condition multiplied by powers of x
        nonzero = self.hyps.get(x)
        if nonzero and any("(x)⁻¹" in lean(u) for u in self.order):
            ne = nonzero[0] + ("" if nonzero[1] == "ne" else ".ne'")
            for i, u in enumerate(self.order):
                if self.hyps[u][1] != "pos" or "(x)⁻¹" not in lean(u): continue
                for m in (1, 2):
                    before += [f"  have c{i}_{m} := mul_pos {self.hyps[u][0]} (pow_pos (mul_self_pos.2 {ne}) {m})",
                               f"  have d{i}_{m} : (x * x⁻¹) ^ {2 * m} = 1 := by rw [mul_inv_cancel₀ {ne}, one_pow]"]
                    before += [f"  have f{i}_{m} := c{i}_{m}", f"  try field_simp at f{i}_{m}", f"  try ring_nf at f{i}_{m}"]
                    hints += [f"c{i}_{m}", f"d{i}_{m}", f"(id f{i}_{m})"]
        positives = [h_ for h_ in hints if h_[0] not in "df("]
        signs = [f"mul_nonneg (neg_nonneg.2 hc) {h_}.le" for h_ in positives]
        if self.hyps.get(x, (None, None))[1] == "pos":
            signs += [f"mul_nonneg (pow_pos {self.hyps[x][0]} {i}).le (neg_nonneg.2 hc)" for i in (1, 2, 3)]
        squares = ["sq_nonneg x", "sq_nonneg (x - 1)", "sq_nonneg (x + 1)"]
        products = [f"mul_pos {a_} {b_}" for i, a_ in enumerate(positives) for b_ in positives[i:]][:6]
        self.derived += [f"have {name} : 0 < {lean(e)} := by", *before, "  first", "  | positivity", "  | linarith",
                         f"  | nlinarith [{', '.join([*hints, *products, *squares])}]",
                         f"  | nlinarith [{', '.join([*positives, *products, *squares])}]",
                         f"  | (by_contra hc; push_neg at hc; nlinarith [{', '.join([*hints, *signs, *squares])}])",
                         f"  | (by_contra hc; push_neg at hc; nlinarith [{', '.join([*positives, *signs, *squares])}])"]
        self.hyps[e] = [name, "pos"]
        return name

    def ne(self, e):
        if e.kind in ("cbrt", "root"): return self.pos(e) + ".ne'"
        try: return super().ne(e)
        except Unsupported: return self.pos(e) + ".ne'"


def needs_positive_x(pr, F, f):
    """is F' = f false for some x < 0 that satisfies the hypotheses?"""
    for i in range(1, 400):
        x = -0.0517 * i
        if not pr.holds(x): continue
        v = sample(F, [x - 1e-6, x + 1e-6]), sample(f, [x])
        if v[0] and v[1] and abs((v[0][1] - v[0][0]) / 2e-6 - v[1][0]) > 1e-3 * (1e-3 + abs(v[1][0])): return True
    return False


def subst(e, c):
    if e.kind == "var": return c
    return E(e.kind, *(subst(a, c) if isinstance(a, E) else a for a in e.args))


class _Timeout:
    def __init__(self, seconds): self.seconds = seconds

    def __enter__(self):
        def stop(*_): raise Unsupported("sympy ran out of time")
        signal.signal(signal.SIGALRM, stop)
        signal.alarm(self.seconds)

    def __exit__(self, *_): signal.alarm(0)


def wave_square(s):
    """∫(Σ a·sin kx)² dx (or cos), by the product formulas"""
    if not (s.is_Pow and s.exp == 2 and s.base.is_Add): return None
    terms = []
    for t in s.base.args:
        a, w = t.as_independent(X)
        if w.func not in (sp.sin, sp.cos) or not (w.args[0] / X).is_number: return None
        terms.append((a, w.func, w.args[0] / X))
    if len({f for _, f, _ in terms}) != 1: return None
    sign = -1 if terms[0][1] == sp.sin else 1
    total = sp.Integer(0)
    for a, _, m in terms:
        for b, _, n in terms:
            total += a * b / 2 * (X if m == n else sp.sin((m - n) * X) / (m - n)) + sign * a * b / 2 * sp.sin((m + n) * X) / (m + n)
    return total


def substitutions(s):
    """t = sin x ∓ cos x, t = tan x, and x² cos x/(1 + sin x)², tried when the first attempt fails"""
    t, S, C = sp.symbols("t S C")
    # t = cos 2x: s = sin x cos x · R(sin² x, cos² x)
    h = sp.cancel(s.subs({sp.sin(X): S, sp.cos(X): C}) / (S * C))
    if not h.has(X) and h.has(S, C):
        u, v = sp.symbols("u v", positive=True)
        h = h.subs({S: sp.sqrt(u), C: sp.sqrt(v)}).subs({u: (1 - t) / 2, v: (1 + t) / 2})
        h = sp.cancel(sp.together(h))
        if h.is_rational_function(t):
            with _Timeout(20): F = sp.integrate(-h / 4, t)
            if not F.has(sp.Integral, sp.I): yield F.subs(t, sp.cos(2 * X))
    g = s.replace(sp.sin, lambda a: S if a == X else (2 * S * C if a == 2 * X else sp.sin(a))).replace(sp.cos, lambda a: C if a == X else (C ** 2 - S ** 2 if a == 2 * X else sp.cos(a)))
    if not g.has(X) and g.has(S):
        for sign in (-1, 1):
            u, du = S + sign * C, C - sign * S
            # sin 2x = ±(1 - t²) where t = sin x ± cos x
            rest = sp.cancel(s.subs(sp.sin(2 * X), sign * (t ** 2 - 1)) / (sp.cos(X) - sign * sp.sin(X)))
            if not rest.has(X):
                with _Timeout(20): F = sp.integrate(rest, t)
                if not F.has(sp.Integral, sp.I): yield F.subs(t, sp.sin(X) + sign * sp.cos(X))
        rest = sp.cancel((g * C ** 2).subs(S, t * C))
        if not rest.has(C):
            with _Timeout(20): F = sp.integrate(rest, t)
            if not F.has(sp.Integral, sp.I): yield F.subs(t, sp.tan(X))
    c = sp.Wild("c", exclude=[X])
    m = s.match(c * X ** 2 * sp.cos(X) / (1 + sp.sin(X)) ** 2)
    if m: yield m[c] * (-X ** 2 / (1 + sp.sin(X)) + 2 * (-X * sp.cos(X) / (1 + sp.sin(X)) + sp.log(1 + sp.sin(X))))


def quotient_derivatives(s):
    """(2x-π)·V' for V = sin x/(d ± cos² x), and multiples of the derivative of sinⁿx/(sinⁿx+cosⁿx)"""
    S, C = sp.sin(X), sp.cos(X)

    def multiple(V):
        ds = sp.diff(V, X)
        try: r = [complex((s / ds).subs(X, sp.Float(p))) for p in (0.31, 0.83, 1.27)]
        except (TypeError, ZeroDivisionError): return None
        if max(abs(t - r[0]) for t in r) > 1e-9: return None
        k = sp.nsimplify((r[0] / sp.pi).evalf().as_real_imag()[0], rational=True, tolerance=1e-10) * sp.pi
        return k if s.has(sp.pi) else sp.nsimplify(r[0].real, rational=True, tolerance=1e-10)

    if s.has(C) and not s.has(sp.exp, sp.log):
        for n in (3, 4):
            k = multiple(S ** n / (S ** n + C ** n))
            if k is not None: yield k * S ** n / (S ** n + C ** n)
        for d in (1, 3, 4, 9):
            V = S / (d + (1 if d in (1, 3) else -1) * C ** 2)
            r = sp.sqrt(d)
            W = -sp.atan(C / r) / r if d in (1, 3) else -(sp.log(r + C) - sp.log(r - C)) / (2 * r)
            F = (2 * X - sp.pi) * V - 2 * W
            k = multiple(F)
            if k is not None: yield k * (2 * X - sp.pi) * V - 2 * k * W


def insight(s):
    """antiderivatives of the integrands in families/insight.rs that sympy does not find"""
    yield from quotient_derivatives(s)
    F = wave_square(s)
    if F is not None: yield F
    if SPLIT[0]: yield from substitutions(s)
    k = sp.simplify(s * (1 + sp.cos(X) ** 2) / sp.sin(X)) if s.has(sp.pi ** 3) else X
    if k.is_number: yield -k * sp.atan(sp.cos(X))
    x2 = X ** 2 + 1
    L = sp.log(X + 1)
    if s.has(L) and s.has(1 / x2 ** 2):
        a = sp.expand(s).coeff(L)
        k = sp.cancel(a * x2 ** 2 / (X ** 2 + 2 * X - 1))
        rest = sp.simplify(sp.expand(s).coeff(L, 0) * x2 ** 2)
        if k.is_number and k != 0 and rest.is_polynomial(X):
            yield k * (sp.atan(X) - (X + 1) * L / x2) + sp.integrate(sp.expand(rest).coeff(X, 0) / x2, X) - rest.expand().coeff(X, 1) / (2 * x2)
    if s.has(sp.sqrt(sp.sin(X))):
        h = sp.sin(X / 2), sp.cos(X / 2)
        k = sp.simplify(s / ((h[0] + h[1]) * sp.sqrt(sp.sin(X))))
        if k.is_number: yield k * ((h[0] - h[1]) * sp.sqrt(sp.sin(X)) + sp.asin(h[0] - h[1]))
    roots = [t for t in s.atoms(sp.Pow) if t.exp in (sp.Rational(1, 2), sp.Rational(-1, 2)) and t.base.is_polynomial(X) and t.has(X)]
    if len(roots) == 2 and all(sp.degree(t.base, X) == 1 for t in roots) and {t.exp for t in roots} == {sp.Rational(1, 2), sp.Rational(-1, 2)}:
        u, w = (next(t.base for t in roots if t.exp == e) for e in (sp.Rational(1, 2), sp.Rational(-1, 2)))
        k = sp.simplify(s * sp.sqrt(w) / sp.sqrt(u))
        if k.is_number and u.coeff(X) == 1 and w.coeff(X) == -1:
            yield k * ((u + w) * sp.atan(sp.sqrt(u) / sp.sqrt(w)) - sp.sqrt(u) * sp.sqrt(w))
    if len(roots) == 1 and roots[0].exp == sp.Rational(1, 2):
        # x^(mn)·√(x^(m-2) - x^(2m-2)) with w = x^m
        p = sp.Poly(roots[0].base, X)
        mono = sorted(p.monoms())
        m = mono[0][0] + 2
        k = sp.cancel(s / roots[0])
        if len(mono) == 2 and mono[1][0] == 2 * m - 2 and p.coeff_monomial(X ** (m - 2)) == 1 and p.coeff_monomial(X ** (2 * m - 2)) == -1 and k.is_polynomial(X):
            n = sp.Rational(sp.degree(k, X), m)
            if n.is_Integer and n > 0 and sp.cancel(k / X ** (m * n)).is_number:
                w, c = sp.Symbol("w"), sp.symbols(f"c0:{n + 2}")
                P = sum(c[i] * w ** i for i in range(n + 1))
                sol = sp.solve(sp.Poly(sp.diff(P, w) * (w - w ** 2) + P * (1 - 2 * w) / 2 + c[n + 1] - w ** (n - 1) * (w - w ** 2), w).coeffs(), c, dict=True)[0]
                yield sp.cancel(k / X ** (m * n)) / m * (P.subs(sol).subs(w, X ** m) * X * roots[0] + sol[c[n + 1]] * sp.asin(2 * X ** m - 1))
    # (x·h)' for the sum of the integrals of f and its inverse
    for h in [*s.atoms(sp.exp), *(t for t in s.atoms(sp.Pow) if t.has(X) and (t.base.is_number or t.exp == sp.Rational(1, 2)))]:
        if s.is_Add and sp.simplify(sp.diff(X * h, X) - s) == 0: yield X * h


def candidates(s):
    """antiderivatives to try, simplest source first"""
    yield from insight(s)
    k, c = sp.Wild("k", exclude=[X]), sp.Wild("c", exclude=[X])
    ratio = sp.simplify(s / (sp.exp(X) * sp.log(sp.exp(2 * X) + 1))) if s.has(sp.log) and s.has(sp.exp) else X
    if ratio.is_number: yield ratio * (sp.exp(X) * sp.log(sp.exp(2 * X) + 1) - 2 * sp.exp(X) + 2 * sp.atan(sp.exp(X)))
    m = s.match(c / (1 - sp.sin(X)))
    if m: yield m[c] * sp.cos(X) / (1 - sp.sin(X))
    m = s.match(c * X / (1 + sp.sin(X)))
    if m: yield m[c] * (-X * sp.cos(X) / (1 + sp.sin(X)) + sp.log(1 + sp.sin(X)))
    if s.is_rational_function(X) and not s.is_polynomial(X):
        q = sp.cancel((1 + X ** 2) / s)
        if q.is_polynomial(X) and sp.degree(q, X) == 4:
            _, c3, c2, c1, c0 = (q / sp.LC(q, X)).as_poly(X).all_coeffs()
            if (c3, c1, c0) == (0, 0, 1) and c2 > -2 and c2 != 2:
                w = sp.sqrt(c2 + 2)
                yield sp.atan((X - 1 / X) / w) / w / sp.LC(q, X)
    A, B = sp.Wild("A", exclude=[X]), sp.Wild("B", exclude=[X])
    m = (1 / s).match(A * sp.cos(X) ** 2 + B * sp.sin(X) ** 2)
    if m and m[A].is_positive and m[B].is_positive: yield sp.atan(sp.sqrt(m[B] / m[A]) * sp.tan(X)) / sp.sqrt(m[A] * m[B])
    ratio = sp.cancel(s * (1 + X ** 4) / (1 + X ** 2))
    if ratio.is_number: yield ratio * sp.sqrt(2) / 2 * (sp.atan(sp.sqrt(2) * X - 1) + sp.atan(sp.sqrt(2) * X + 1))
    m = s.match(c * X * sp.sin(X) / (1 + sp.sin(X)))
    if m: yield m[c] * (X ** 2 / 2 + X * sp.cos(X) / (1 + sp.sin(X)) - sp.log(1 + sp.sin(X)))
    m = s.match(c / (1 + sp.sin(X)))
    if m: yield -m[c] * sp.cos(X) / (1 + sp.sin(X))
    m = s.match(c / (X * sp.sqrt(X ** 2 - k)))
    if m and m[k].is_positive: yield m[c] / sp.sqrt(m[k]) * sp.atan(sp.sqrt(X ** 2 - m[k]) / sp.sqrt(m[k]))
    for g in (s, sp.expand(s), sp.expand_trig(sp.expand(s))):
        try:
            with _Timeout(40): F = sp.integrate(g, X)
        except (Unsupported, TypeError, ValueError, NotImplementedError): continue
        F = F.replace(sp.floor, lambda *_: sp.Integer(0))
        F = F.replace(lambda t: t.is_Pow and t.is_number and t.exp.is_Rational and t.exp.q == 2, lambda t: sp.radsimp(sp.sqrtdenest(t)))
        if F.has(sp.Piecewise): F = sp.piecewise_fold(F).args[-1][0] if sp.piecewise_fold(F).is_Piecewise else F
        if not F.has(sp.Integral, sp.Piecewise, sp.I, sp.RootSum): yield F
    # forms that sympy returns only with complex numbers or not at all
    m = s.match(c * X ** 2 * sp.sqrt(k - X ** 2))
    if m: yield m[c] * (X * (2 * X ** 2 - m[k]) * sp.sqrt(m[k] - X ** 2) / 8 + m[k] ** 2 * sp.asin(X / sp.sqrt(m[k])) / 8)
    m = s.match(c / (sp.exp(X) + sp.exp(-X)))
    if m: yield m[c] * sp.atan(sp.exp(X))


def antiderivative(f, lo, hi):
    """An elementary antiderivative that is smooth on the interval; Lean checks it."""
    s = to_sympy(f)
    a, b = sorted((lo, hi))
    pts = [a + (b - a) * t for t in (0.13, 0.37, 0.61, 0.83)]
    last = "no elementary antiderivative found"
    for F in candidates(s):
        F = sp.expand_mul(F) if not F.has(sp.tan) else F
        try:
            if sp.count_ops(F) > 120:
                last = "the antiderivative is too long"
                continue
            e = from_sympy(F)
            h = 1e-5 * max(1.0, b - a)
            if any(abs((numeric(e, p + h) - numeric(e, p - h)) / (2 * h) - numeric(f, p)) > 1e-4 * (1 + abs(numeric(f, p))) for p in pts):
                last = "the antiderivative is not valid on the interval"
                continue
            if max(abs(numeric(e, a)), abs(numeric(e, b))) > 1e8: raise ValueError
            return signed(e, (a + b) / 2, keep_log=True)
        except (ValueError, ZeroDivisionError, OverflowError, TypeError):
            last = "the antiderivative is not defined on the interval"
        except Unsupported as exc: last = str(exc)
    raise Unsupported(last)


def quadratic(e):
    """coefficients of a quadratic polynomial in x with rational coefficients"""
    try: p = sp.Poly(sp.expand(to_sympy(e)), X)
    except (sp.PolynomialError, Unsupported): return None
    if p.degree() != 2 or any(c.has(sp.pi, sp.exp, sp.log) for c in p.all_coeffs()): return None
    return p.all_coeffs()


class Interval(Proof):
    """Conditions are proved for all x of the interval, open or closed."""

    def __init__(self, lo, hi, a, b, facts):
        super().__init__()
        self.lo, self.hi, self.a, self.b, self.facts = lo, hi, a, b, facts   # texts, floats
        self.closed = False
        self.used = set()
        self.squares = {}      # U -> W with U = W² and W > 0

    def use(self, e):
        name, how, on_closed = self.hyps[e]
        self.used.add(name)
        if self.closed and not on_closed: raise Unsupported("a condition fails at an end point: " + lean(e))
        at = "hx" if self.closed or not on_closed else "(Set.Ioo_subset_Icc_self hx)"
        return f"({name} x {at})", how

    def need(self, e, how):
        if not has_var(e) or positive(e) or e in self.hyps: return
        n = 60
        vals = [numeric(e, self.a + (self.b - self.a) * i / n) for i in range(n + 1)]
        inner = vals[1:-1]
        if min(inner) > 0: sign = "pos"
        elif max(inner) < 0 and how == "ne": sign = "neg"
        else: raise Unsupported("condition fails on the interval: " + lean(e))
        ends = min(abs(vals[0]), abs(vals[-1])) > 1e-9
        self.hyps[e] = [f"H{len(self.hyps)}", sign, ends]
        self.order.append(e)

    def sign(self, e):
        """1 or -1 when e has a constant sign inside the interval, else 0"""
        v = [numeric(e, self.a + (self.b - self.a) * i / 60) for i in range(1, 60)]
        return 1 if min(v) > 0 else -1 if max(v) < 0 else 0

    def nonneg(self, e):
        """a proof of 0 ≤ e from the shape of e, or None"""
        if positive(e) or (e.kind == "pow" and e.args[1].denominator == 1 and e.args[1] % 2 == 0): return f"(by positivity : (0:ℝ) ≤ {lean(e)})"
        if e.kind == "mul":
            a, b = map(self.nonneg, e.args)
            return f"(mul_nonneg {a} {b})" if a and b else None
        if e.kind == "pow" and e.args[1] < 0 and self.sign(e.args[0]) > 0: return f"{self.pos(e)}.le"
        try: linear = sp.Poly(to_sympy(e), X).degree() <= 1
        except (sp.PolynomialError, Unsupported): linear = False
        if linear and min(numeric(e, self.a), numeric(e, self.b)) > -1e-12: return f"(by linarith [hx.1, hx.2] : (0:ℝ) ≤ {lean(e)})"
        return None

    def pos(self, e):
        if e.kind == "fun" and e.args[0] == "Abs" and has_var(e): return f"(abs_pos.2 {self.ne(e.args[1])})"
        if not has_var(e): return f"(by cnum : (0:ℝ) < {lean(e)})"
        if positive(e): return f"(by positivity : (0:ℝ) < {lean(e)})"
        if e.kind == "mul":
            s = [self.sign(t) for t in e.args]
            if s == [1, 1]: return f"(mul_pos {self.pos(e.args[0])} {self.pos(e.args[1])})"
            if s == [-1, -1]: return f"(mul_pos_of_neg_of_neg {self.neg(e.args[0])} {self.neg(e.args[1])})"
        if e.kind == "pow" and e.args[1] == -1 and self.sign(e.args[0]) > 0: return f"(inv_pos.2 {self.pos(e.args[0])})"
        if e.kind == "add" and "⁻¹" in lean(e):
            for i in sorted((0, 1), key=lambda i: has_var(e.args[i])):
                if self.sign(e.args[i]) > 0:
                    b = self.nonneg(e.args[1 - i])
                    if b and i == 0: return f"(add_pos_of_pos_of_nonneg {self.pos(e.args[0])} {b})"
                    if b: return f"(add_pos_of_nonneg_of_pos {b} {self.pos(e.args[1])})"
        if e.kind == "pow" and e.args[1] == Fr(1, 2): return f"(Real.sqrt_pos.2 {self.pos(e.args[0])})"
        if e.kind == "pow" and e.args[1] == Fr(-1, 2): return f"(inv_pos.2 (Real.sqrt_pos.2 {self.pos(e.args[0])}))"
        if e not in self.hyps: self.need(e, "pos")
        t, how = self.use(e)
        if how != "pos": raise Unsupported("positivity of " + lean(e))
        return t

    def neg(self, e):
        if not has_var(e): return f"(by cnum : {lean(e)} < 0)"
        if e.kind == "mul":
            s = [self.sign(t) for t in e.args]
            if s == [1, -1]: return f"(mul_neg_of_pos_of_neg {self.pos(e.args[0])} {self.neg(e.args[1])})"
            if s == [-1, 1]: return f"(mul_neg_of_neg_of_pos {self.neg(e.args[0])} {self.pos(e.args[1])})"
        if e not in self.hyps: self.need(e, "ne")
        t, how = self.use(e)
        if how != "neg": raise Unsupported("sign of " + lean(e))
        return t

    def ne(self, e):
        if e.kind == "pow" and e.args[1] == Fr(1, 2): return f"(Real.sqrt_pos.2 {self.pos(e.args[0])}).ne'"
        if e.kind == "fun" and e.args[0] == "Abs" and has_var(e): return f"(abs_ne_zero.2 {self.ne(e.args[1])})"
        if positive(e): return f"(by positivity : {lean(e)} ≠ 0)"
        if not has_var(e): return "(ne_of_gt (by cnum))" if numeric(e) > 0 else "(ne_of_lt (by cnum))"
        s = self.sign(e)
        if not s: raise Unsupported("condition fails on the interval: " + lean(e))
        return self.pos(e) + ".ne'" if s > 0 else self.neg(e) + ".ne"

    def cont(self, e):
        k, a = e.kind, e.args
        if not has_var(e): return "continuousOn_const"
        if k == "var": return "continuous_id'.continuousOn"
        if k in ("add", "mul"): return f"(c_{k} {self.cont(a[0])} {self.cont(a[1])})"
        if k == "apow": return f"(c_rpow {lean_num(a[0])} (by norm_num) {self.cont(a[1])})"
        if k in ("cbrt", "root"):
            n = 3 if k == "cbrt" else a[1]
            return f"(ContinuousOn.rpow_const {self.cont(a[0])} (fun x _ => Or.inr (by norm_num : (0:ℝ) ≤ {n}⁻¹)))"
        if k == "pow":
            b, q = a
            t, node = self.cont(b), b
            if q.denominator == 2: t, node = f"(c_sqrt {t})", E("pow", b, Fr(1, 2))
            if q < 0: t = f"(c_inv {t} (fun x hx => {self.ne(node)}))"
            n = abs(q.numerator)
            return t if n == 1 else f"(c_pow {t} {n})"
        if k == "fun":
            name, u = a
            if name == "log" and u.kind == "fun" and u.args[0] == "Abs":
                return f"(c_logabs {self.cont(u.args[1])} (fun x hx => {self.ne(u.args[1])}))"
            t = self.cont(u)
            if name == "log": return f"(c_log {t} (fun x hx => {self.ne(u)}))"
            if name == "tan": return f"(c_tan {t} (fun x hx => {self.ne(E('fun', 'cos', u))}))"
            return f"(c_{name.lower()} {t})"
        raise Unsupported(k)

    def diff(self, e):
        if e.kind == "fun" and e.args[0] == "arcsin" and has_var(e):
            u = e.args[1]
            inner = num(1) + num(-1) * E("pow", u, Fr(2))
            self.need(inner, "pos")
            d, p = Proof.diff(self, u)
            return E("pow", inner, Fr(-1, 2)) * d, f"(d_arcsin' {p} {self.pos(inner)})"
        return Proof.diff(self, e)

    def lines(self):
        """The proofs of the conditions."""
        out = []
        for e in self.order:
            name, sign, closed = self.hyps[e]
            if name not in self.used: continue
            set_ = "Icc" if closed else "Ioo"
            goal = f"0 < {lean(e)}" if sign == "pos" else f"{lean(e)} < 0"
            out.append(f"have {name} : ∀ x ∈ Set.{set_} ({self.lo}) ({self.hi}), {goal} := by")
            out.append("  rintro x ⟨h1, h2⟩")
            hints = ["h1", "h2"]
            first = []
            if self.a >= 0:
                strict = self.a > 0 or not closed
                out.append(f"  have x0 : 0 {'<' if strict else '≤'} x := by {'linarith' if self.a == 0 else 'first | linarith | exact lt_of_lt_of_le (by cnum) h1 | exact lt_trans (by cnum) h1'}")
                hints.append("x0")
            q = quadratic(e)
            if q:
                a_, b_, c_ = q
                if a_ > 0: first.append(f"sq_nonneg (x + {lean(from_sympy(sp.nsimplify(b_ / (2 * a_))))})")
                first += [f"Real.sq_sqrt (show (0:ℝ) ≤ {n} by norm_num)" for n in (2, 3, 5) if any(c.has(sp.sqrt(n)) for c in q)]
                first.append("mul_nonneg (sub_nonneg.2 h1) (sub_nonneg.2 h2)" if closed else "mul_pos (sub_pos.2 h1) (sub_pos.2 h2)")
            for i, (kind, u) in enumerate(self.parts(e)):
                t, vals = lean(u), [numeric(u, self.a + (self.b - self.a) * j / 60) for j in range(61)]
                if not closed: vals = vals[1:-1]
                if kind == "exp":
                    hints.append(f"Real.exp_pos ({t})")
                    up = numeric(u, self.b) > numeric(u, self.a)
                    for end, (q, h) in enumerate((("lo", "h1"), ("hi", "h2"))):
                        c = self.facts["loE" if q == "lo" else "hiE"]
                        val = E("fun", "exp", subst(u, c))
                        left, right = (lean(subst(u, c)), t) if (q == "lo") == up else (t, lean(subst(u, c)))
                        try: name2 = self.facts["value"](val)
                        except Unsupported: continue
                        rel = "≤" if closed else "<"
                        lem = "Real.exp_le_exp" if closed else "Real.exp_lt_exp"
                        out.append(f"  have m{i}{end} : Real.exp ({left}) {rel} Real.exp ({right}) := {lem}.2 (by linarith)")
                        if name2: out.append(f"  rw [{name2}] at m{i}{end}")
                        hints.append(f"m{i}{end}")
                elif kind == "sqrt":
                    hints.append(f"Real.sqrt_nonneg ({t})")
                    if u.kind and min(numeric(u, self.a + (self.b - self.a) * j / 60) for j in range(61)) > -1e-12:
                        why = f"{self.direct(u)}.le" if ALT[0] and (u.kind == "fun" and u.args[0] == "log") and min(numeric(u, self.a), numeric(u, self.b)) > 0 else "(by first | positivity | nlinarith [h1, h2])"
                        out.append(f"  have r{i} : √({t}) ^ 2 = {t} := Real.sq_sqrt {why}")
                        hints.append(f"r{i}")
                else:
                    lo, hi = min(vals), max(vals)
                    eps = 1e-9
                    # values at the end points, where sin, cos or tan is monotone
                    for f, m0, m1 in (("sin", -0.5, 0.5), ("cos", 0, 1), ("tan", -0.5, 0.5)):
                        if f != "tan" and kind == "tan" or f == "tan" and kind != "tan": continue
                        if lo < m0 * math.pi - eps or hi > m1 * math.pi + eps: continue
                        for end, h_ in (("loE", "h1"), ("hiE", "h2")):
                            w = subst(u, self.facts[end])
                            if f == "tan" and abs(numeric(w)) > math.pi / 2 - eps: continue
                            try: nm = self.facts["value"](E("fun", f, w))
                            except Unsupported: continue
                            W = lean(w)
                            le = numeric(w) < (lo + hi) / 2
                            p_, q_ = (W, t) if le else (t, W)
                            if f == "sin": pr = f"Real.sin_le_sin_of_le_of_le_pi_div_two (x := {p_}) (y := {q_}) ({TAC}) ({TAC}) ({TAC})"
                            elif f == "cos": pr = f"Real.cos_le_cos_of_nonneg_of_le_pi (x := {p_}) (y := {q_}) ({TAC}) ({TAC}) ({TAC})"
                            else: pr = f"Real.strictMonoOn_tan.monotoneOn (a := {p_}) (b := {q_}) ⟨{TAC}, {TAC}⟩ ⟨{TAC}, {TAC}⟩ ({TAC})"
                            nm2 = f"v{i}{f}{end}"
                            out.append(f"  have {nm2} := {pr}")
                            if nm: out.append(f"  rw [{nm}] at {nm2}")
                            hints.append(nm2)
                    tac = "by linarith [Real.pi_pos]"
                    if lo >= -eps and hi <= math.pi + eps:
                        strict = lo > eps and hi < math.pi - eps
                        out.append(f"  have s{i} : 0 {'<' if strict else '≤'} Real.sin ({t}) := " + (f"Real.sin_pos_of_pos_of_lt_pi ({tac}) ({tac})" if strict else f"Real.sin_nonneg_of_nonneg_of_le_pi ({tac}) ({tac})"))
                        hints.append(f"s{i}")
                    if lo >= -math.pi / 2 - eps and hi <= math.pi / 2 + eps:
                        strict = lo > -math.pi / 2 + eps and hi < math.pi / 2 - eps
                        out.append(f"  have c{i} : 0 {'<' if strict else '≤'} Real.cos ({t}) := " + (f"Real.cos_pos_of_mem_Ioo ⟨{tac}, {tac}⟩" if strict else f"Real.cos_nonneg_of_mem_Icc ⟨{tac}, {tac}⟩"))
                        hints.append(f"c{i}")
                        if strict and lo >= -eps and kind == "tan":
                            out.append(f"  have t{i} : 0 ≤ Real.tan ({t}) := Real.tan_nonneg_of_nonneg_of_le_pi_div_two ({tac}) ({tac})")
                            hints.append(f"t{i}")
                    if lo >= math.pi - eps and hi <= 2 * math.pi + eps:
                        out.append(f"  have s{i} : Real.sin ({t}) {'<' if lo > math.pi + eps and hi < 2 * math.pi - eps else '≤'} 0 := by")
                        lem = "Real.sin_pos_of_pos_of_lt_pi" if lo > math.pi + eps and hi < 2 * math.pi - eps else "Real.sin_nonneg_of_nonneg_of_le_pi"
                        out.append(f"    have h := {lem} (x := {t} - Real.pi) ({tac}) ({tac}); rw [Real.sin_sub_pi] at h; linarith")
                        hints.append(f"s{i}")
                    if lo >= -math.pi - eps and hi <= eps:
                        st = lo > -math.pi + eps and hi < -eps
                        out.append(f"  have s{i} : Real.sin ({t}) {'<' if st else '≤'} 0 := {'Real.sin_neg_of_neg_of_neg_pi_lt' if st else 'Real.sin_nonpos_of_nonnpos_of_neg_pi_le'} ({tac}) ({tac})")
                        hints.append(f"s{i}")
                    if lo >= math.pi / 2 - eps and hi <= 3 * math.pi / 2 + eps:
                        st = lo > math.pi / 2 + eps and hi < 3 * math.pi / 2 - eps
                        out.append(f"  have c{i} : Real.cos ({t}) {'<' if st else '≤'} 0 := {'Real.cos_neg_of_pi_div_two_lt_of_lt' if st else 'Real.cos_nonpos_of_pi_div_two_le_of_le'} ({tac}) ({tac})")
                        hints.append(f"c{i}")
                    if lo >= 3 * math.pi / 2 - eps and hi <= 5 * math.pi / 2 + eps and not closed:
                        out.append(f"  have c{i} : 0 < Real.cos ({t}) := by")
                        out.append(f"    have h := Real.cos_pos_of_mem_Ioo (x := {t} - 2 * Real.pi) ⟨{tac}, {tac}⟩; rwa [Real.cos_sub_two_pi] at h")
                        hints.append(f"c{i}")
                    if not closed or lo > eps:
                        for lem, l_, h_ in (("sin_pos_int", 0, 1), ("sin_neg_int", -1, 0), ("cos_pos_int", -0.5, 0.5), ("cos_neg_int", 0.5, 1.5)):
                            k = round((lo + hi - (l_ + h_) * math.pi) / (4 * math.pi))
                            m = eps if closed else -eps
                            if k and lo > (2 * k + l_) * math.pi + m and hi < (2 * k + h_) * math.pi - m:
                                hints.append(f"{lem} {k} (t := {t}) (by push_cast; linarith [Real.pi_pos]) (by push_cast; linarith [Real.pi_pos])")
                    for lem, l_, h_ in (("sin_lt_cos", -3, 1), ("cos_lt_sin", 1, 5), ("sin_add_cos_pos", -1, 3), ("sin_add_cos_neg", 3, 7)):
                        m = eps if closed else -eps
                        if lo > l_ * math.pi / 4 + m and hi < h_ * math.pi / 4 - m:
                            hints.append(f"{lem} (t := {t}) ({tac}) ({tac})")
                    hints += [f"Real.sin_sq_add_cos_sq ({t})", f"Real.sin_le_one ({t})", f"Real.neg_one_le_sin ({t})", f"Real.cos_le_one ({t})", f"Real.neg_one_le_cos ({t})"]
            h = ", ".join(hints)
            consts = "Real.pi_gt_d2, Real.pi_lt_d2, b2.1, b2.2, b3.1, b3.2, b5.1, b5.2, Real.exp_one_gt_d9"
            sq = "sq_nonneg x, sq_nonneg (x - 1), sq_nonneg (x + 1)"
            quick = self.quick(e, closed)
            if quick:
                out.append(f"  have quick : {goal} := {quick}")
                out.append("  exact quick")
                continue
            pre = f"nlinarith [{', '.join(first)}] | " if first else ""
            out.append(f"  first | positivity | linarith [{h}, {consts}] | {pre} nlinarith [{h}] | nlinarith [{h}, {sq}, {consts}]")
        return out

    def direct(self, e):
        """0 < e for logarithms, roots, their sums, and polynomials"""
        k, a = e.kind, e.args
        if k == "fun" and a[0] == "log": return "(Real.log_pos (by nlinarith [h1, h2]))"
        if k == "pow" and a[1] == Fr(1, 2): return f"(Real.sqrt_pos.2 {self.direct(a[0])})"
        if k == "add" and all(t.kind == "pow" and t.args[1] == Fr(1, 2) or t.kind == "fun" and t.args[0] == "log" for t in a): return f"(add_pos {self.direct(a[0])} {self.direct(a[1])})"
        return "(by first | positivity | linarith | nlinarith [h1, h2, sq_nonneg (x ^ 2 - 1), sq_nonneg (x ^ 2), sq_nonneg x, sq_nonneg (x - 1), sq_nonneg (x + 1)])"

    def quick(self, e, closed):
        """The decisive facts for some shapes that nlinarith does not find in time."""
        if self.a >= 0 and self.b <= math.pi / 2 + 1e-9:
            # k(sinⁿx + cosⁿx): one of the two is not 0
            pts = [math.pi * t for t in (0.07, 0.19, 0.31, 0.46)]
            try: v = [[numeric(e, p) / (math.sin(p) ** n + math.cos(p) ** n) for p in pts] for n in (3, 4)]
            except (ValueError, ZeroDivisionError, OverflowError, TypeError): v = []
            if any(r[0] > 1 + 1e-9 and max(r) - min(r) < 1e-9 for r in v):
                return ("(by rcases s0.eq_or_lt with h | h <;> first | positivity | (have q := Real.sin_sq_add_cos_sq (x); have r : 0 < Real.cos (x) := "
                        "lt_of_le_of_ne c0 (fun e => by rw [← h, ← e] at q; norm_num at q); positivity))")
        if ALT[0] and numeric(e, (self.a + self.b) / 2) > 0: return self.direct(e)
        if self.a >= 0:
            try: p = sp.Poly(sp.expand(to_sympy(e)), X)
            except (sp.PolynomialError, Unsupported): p = None
            if p and self.a == 0 and abs(self.b - 1) < 1e-12 and not closed and len(p.monoms()) == 2 and p.degree() >= 4:
                (j,), (i,) = p.monoms()
                if i > 0 and p.LC() < 0 and p.LC() + p.coeff_monomial(X ** i) == 0:
                    return f"by nlinarith [mul_pos (pow_pos x0 {i}) (sub_pos.2 (pow_lt_one₀ x0.le h2 (by norm_num : {j - i} ≠ 0)))]"
            if p and p.degree() == 4 and not p.coeff_monomial(X) and not p.coeff_monomial(X**3):
                return f"by nlinarith [h1, h2, mul_nonneg (sub_nonneg.2 (mul_self_le_mul_self (show (0:ℝ) ≤ {self.lo} by cnum) h1)) (sub_nonneg.2 (mul_self_le_mul_self x0{'' if self.a == 0 and closed else '.le'} h2))]"
        angles = {u for kind, u in self.parts(e) if kind == "trig"}
        if len(angles) != 1: return None
        if e.kind == "add" and not closed and abs(self.a + math.pi) < 1e-9 and abs(self.b - math.pi) < 1e-9 and lean(e) in ("((1:ℝ) + Real.cos (x))", "(Real.cos (x) + (1:ℝ))"):
            half = "((1/2:ℝ) * x)"
            return (f"by have h := Real.cos_pos_of_mem_Ioo (x := {half}) ⟨by linarith, by linarith⟩; have t := Real.cos_two_mul {half}; "
                    f"rw [show 2 * {half} = x by ring] at t; nlinarith [mul_pos h h]")
        t = angles.pop()
        T, vals = lean(t), [numeric(t, self.a + (self.b - self.a) * j / 60) for j in range(61)]
        tac = "by linarith [Real.pi_pos]"
        s, c = sp.symbols("s c")
        try: p = sp.expand(to_sympy(e).subs({sp.sin(to_sympy(t)): s, sp.cos(to_sympy(t)): c}))
        except Unsupported: return None
        for q, lem, lo, hi in ((c - s, "sin_lt_cos", 5, 9), (s + c, "sin_add_cos_pos", 7, 11)):
            if p in (q, -q) and min(vals) > lo * math.pi / 4 - 1e-9 and max(vals) < hi * math.pi / 4 + 1e-9 and not closed:
                return f"by have h := {lem} (t := {T} - 2 * Real.pi) ({tac}) ({tac}); rw [Real.sin_sub_two_pi, Real.cos_sub_two_pi] at h; linarith"
        if p == s**3 + c**3 and min(vals) > -0.78 and max(vals) < 2.35:
            return f"by nlinarith [mul_pos (sin_add_cos_pos (t := {T}) ({tac}) ({tac})) (show 0 < Real.sin ({T}) ^ 2 + Real.cos ({T}) ^ 2 - Real.sin ({T}) * Real.cos ({T}) by nlinarith [Real.sin_sq_add_cos_sq ({T}), sq_nonneg (Real.sin ({T}) - Real.cos ({T}))])]"
        one = f"(show 0 < Real.sin ({T}) ^ 2 + Real.cos ({T}) ^ 2 by rw [Real.sin_sq_add_cos_sq]; norm_num)"
        if p == s**4 + c**4: return f"by nlinarith [mul_pos {one} {one}, sq_nonneg (Real.sin ({T}) ^ 2 - Real.cos ({T}) ^ 2)]"
        k, m = p.coeff(s**2).coeff(c, 0), p.coeff(s, 1).coeff(c, 1)
        if m.has(sp.sqrt(2), sp.sqrt(3)) and sp.expand(p - k * (s**2 + c**2) - m * s * c) == 0 and abs(m) < 2 * k:
            # k(s² + c²) + msc = (k - |m|/2)(s² + c²) + |m|/2 (s ± c)²
            w, d = lean(from_sympy(abs(m) / 2)), lean(from_sympy(k - abs(m) / 2))
            return f"by nlinarith [mul_pos (show (0:ℝ) < {d} by cnum) {one}, mul_nonneg (show (0:ℝ) ≤ {w} by positivity) (sq_nonneg (Real.sin ({T}) {'+' if m > 0 else '-'} Real.cos ({T})))]"
        if sp.simplify(p / (1 - c**2)).is_number and min(vals) > 1e-9 and max(vals) < 3.14:
            h = f"Real.sin_pos_of_pos_of_lt_pi (x := {T}) ({tac}) ({tac})"
            return f"by nlinarith [Real.sin_sq_add_cos_sq ({T}), mul_pos ({h}) ({h})]"
        return None

    def parts(self, e):
        found = {}

        def walk(n):
            if n.kind == "fun" and has_var(n) and n.args[0] in ("sin", "cos", "tan", "exp"):
                k = n.args[0] if n.args[0] in ("exp", "tan") else "trig"
                found.setdefault((k, n.args[1]))
            if n.kind == "pow" and n.args[1].denominator == 2 and has_var(n): found.setdefault(("sqrt", n.args[0]))
            for b in n.args:
                if isinstance(b, E): walk(b)
        walk(e)
        return list(found)


class Const(Algebra):
    """Exact values of constants: every sin(kπ/12), log, √, arctan … gets a lemma line."""

    def __init__(self):
        super().__init__(self)
        self.prefix, self.val, self.done = "k", {}, {}
        self.units = {}     # symbol of log w -> w, for w = a + b√d

    # used as the "proof" object of Algebra
    def ne(self, e): return "(ne_of_gt (by cnum))" if numeric(e) > 0 else "(ne_of_lt (by cnum))"
    def pos(self, e): return "(by cnum)"

    def catom(self, text, v):
        s = self.atom(text)
        self.val[s] = v
        return s

    def value_of(self, p):
        p = sp.sympify(p)
        return float(p.subs({s: self.val[s] for s in p.free_symbols}))

    def sign(self, p): return "(ne_of_gt (by cnum))" if self.value_of(p) > 0 else "(ne_of_lt (by cnum))"

    def tidy(self, p):
        p = self.canon(p)
        for s, u, _ in self.roots:
            if s in p.free_symbols:
                p = sp.expand(sum(c * u ** (m // 2) * s ** (m % 2) for (m,), c in sp.Poly(p, s).terms()))
        return p

    def back(self, p):
        """polynomial in √p → sympy number, or None"""
        rep = {}
        for s in p.free_symbols:
            m = re.fullmatch(r"√\(\((\d+):ℝ\)\)", self.text[s])
            if not m: return None
            rep[s] = sp.sqrt(int(m[1]))
        return sp.expand(p.subs(rep))

    def cancel_pi(self, p):
        """π·(cπ)⁻¹ = 1/c"""
        pi = self.atoms.get("Real.pi")
        for v, i, *_ in self.inv:
            if pi is None or i not in p.free_symbols or pi not in p.free_symbols: continue
            c = sp.cancel(v / pi)
            if not c.is_Rational: continue
            out = sp.Integer(0)
            for (a, b), k in sp.Poly(p, pi, i).terms():
                m = min(a, b)
                out += k * pi ** (a - m) * i ** (b - m) / c ** m
            p = sp.expand(out)
        return p

    def eq(self, e):
        """(value, name of the lemma lean(e) = show(value))"""
        if e not in self.done:
            raw = self.raw(e)
            p = self.cancel_pi(self.tidy(raw))
            self.done[e] = (p, self.lemma(f"{lean(e)} = {self.show(p)}", [self.certificate(raw, p)]))
        return self.done[e]

    def fact(self, e):
        """canonical value of a function application"""
        return self.tidy(self.raw(e))

    def raw(self, e):
        if e.kind == "int": return self.integrals[e]
        if e.kind == "pi": return self.catom("Real.pi", math.pi)
        if e.kind == "apow" and e.args[1].kind == "pow":
            t = lean(e)
            if t in self.atoms: return self.atoms[t]
            p, n = self.eq(e.args[1])
            if p.is_Integer and p >= 0: return self.equal(self.atom(t), sp.Rational(e.args[0].numerator, e.args[0].denominator) ** p, [f"rw [{n}]", "norm_num"])
        if e.kind == "pow":
            b, q = e.args
            node = E("pow", b, Fr(1, 2)) if q.denominator == 2 else b
            n = q.numerator
            if n < 0: return self.inverse(node) ** (-n)
            if q.denominator == 2 and q != Fr(1, 2): return self.raw(node) ** n
        if e.kind == "fun" or (e.kind == "pow" and e.args[1] == Fr(1, 2)):
            t = lean(e)
            if t in self.atoms: return self.atoms[t]
            p, body = self.apply(e)
            s = self.atom(t)
            if body is None or p == s:
                self.val[s] = numeric(e)
                return s
            return self.equal(s, p, body)
        return super().raw(e)

    def inverse(self, node):
        t = f"({lean(node)})⁻¹"
        if t in self.atoms: return self.atoms[t]
        v, n = self.eq(node)
        if v == 0: raise Unsupported("division by zero")
        b = self.back(v)
        if b is not None:
            w = self.surd(1 / b)
            return self.equal(self.atom(t), w, [f"rw [{n}]", f"exact inv_eq_of_mul_eq_one_right (by {self.certificate(v * w, sp.Integer(1))})"])
        text = self.show(v)
        c = f"({text})⁻¹"
        new = c not in self.atoms
        i = self.catom(c, 1 / self.value_of(v))
        if new: self.inv.append((v, i, f"mul_inv_cancel₀ ({self.sign(v)} : {text} ≠ 0)", text))
        return i if c == t else self.equal(self.atom(t), i, [f"rw [{n}]"])

    def rational_log(self, q):
        """(polynomial, lemma name or None) of log q"""
        q = Fr(q)
        key = ("log", q)
        if key in self.done: return self.done[key]
        f = sp.factorint(q.numerator) if q.denominator == 1 else None
        t = f"Real.log {lean_num(q)}"
        if q == 1: r = (sp.Integer(0), self.lemma(f"{t} = 0", ["exact Real.log_one"]))
        elif f and len(f) == 1 and list(f.values()) == [1]: r = (self.catom(f"Real.log ({lean_num(q)})", math.log(q)), None)
        elif q.denominator != 1:
            (a, na), (b, nb) = self.rational_log(q.numerator), self.rational_log(q.denominator)
            p = sp.expand(a - b)
            rw = "".join(f", {n}" for n in dict.fromkeys((na, nb)) if n)
            r = (p, self.lemma(f"{t} = {self.show(p)}", [f"rw [log_div_val (a := {lean_num(q.numerator)}) (b := {lean_num(q.denominator)}) (by norm_num) (by norm_num) (by norm_num){rw}]", DONE]))
        else:
            pr, k = next(iter(f.items()))
            rest = q.numerator // pr ** k
            (a, _), (b, nb) = self.rational_log(pr), self.rational_log(rest)
            p = sp.expand(k * a + b)
            r = (p, self.lemma(f"{t} = {self.show(p)}", [f"rw [log_step (p := {lean_num(pr)}) (r := {lean_num(rest)}) {k} (by norm_num) (by norm_num) (by norm_num){', ' + nb if nb else ''}]", "push_cast", DONE]))
        self.done[key] = r
        return r

    def apply(self, e):
        """(value, tactic lines for lean(e) = value)"""
        if e.kind == "pow": return self.sqrt(e.args[0])
        name, u = e.args
        if name == "log" and u.kind == "fun" and u.args[0] == "Abs":
            w = u.args[1]
            if numeric(w) < 0: w = E("mul", num(-1), w)
            v = self.raw(E("fun", "log", w))
            c = self.tidy(v)
            step = "rw [Real.log_abs]" if w is u.args[1] else f"rw [Real.log_abs, ← Real.log_neg_eq_log, show -({lean(u.args[1])}) = {lean(w)} by ring]"
            return c, [step, f"first | done | ({self.certificate(v, c)})"]
        if name == "log" and "Real.exp" in lean(u) and u.kind == "mul" and numeric(u.args[0]) > 0:
            v = sum(self.raw(E("fun", "log", t)) for t in u.args)
            return self.tidy(v), [f"rw [Real.log_mul {self.ne(u.args[0])} {self.ne(u.args[1])}]", self.certificate(v, self.tidy(v))]
        if name == "log" and "Real.exp" in lean(u) and u.kind == "pow" and u.args[1] == -1:
            v = -self.raw(E("fun", "log", u.args[0]))
            return self.tidy(v), ["rw [Real.log_inv]", self.certificate(v, self.tidy(v))]
        if name == "log" and u.kind == "fun" and u.args[0] == "exp":
            p, n = self.eq(u.args[1])
            return p, [f"rw [Real.log_exp, {n}]"]
        if name == "tan":
            s, c = (self.raw(E("fun", f, u)) for f in ("sin", "cos"))
            sv, cv = self.back(self.tidy(s)), self.back(self.tidy(c))
            if sv is None or cv is None: raise Unsupported("tan of a constant")
            v = self.surd(sp.radsimp(sv / cv))
            return v, [f"rw [Real.tan_eq_sin_div_cos, div_eq_iff {self.ne_by(c)}]", self.certificate(s, v * c)]
        p, n = self.eq(u)
        if name in ("sin", "cos"): return self.special(name, p, n)
        if name == "exp": return self.exp(p, n)
        if name == "Abs":
            up = self.value_of(p) >= 0
            return (p if up else sp.expand(-p)), [f"rw [{n}, abs_of_{'nonneg' if up else 'nonpos'} (by cnum)]", DONE]
        if name == "log": return self.log(p, n)
        if name in ("arctan", "arcsin"):
            v = self.value_of(p)
            k = (math.atan(v) if name == "arctan" else math.asin(max(-1, min(1, v)))) * 12 / math.pi
            if abs(k - round(k)) > 1e-9 and name == "arctan" and abs(2 * k - round(2 * k)) < 1e-9 and v > 0:
                pi = self.catom("Real.pi", math.pi)
                r = sp.Rational(round(2 * k), 24) * pi
                b = self.back(p)
                if b is None: raise Unsupported(f"arctan of {lean(u)}")

                def known(q):
                    e = E("fun", "arctan", from_sympy(self.back(q)))
                    return self.lemma(f"Real.arctan {self.show(q)} = {self.show(self.fact(e))}", [f"have h := {self.lemma(f'{lean(e.args[1])} = {self.show(q)}', [self.certificate(self.raw(e.args[1]), q)])}", "rw [← h]", self.certificate(self.raw(e), self.fact(e))])
                if v > 1:
                    q = self.surd(1 / b)
                    return r, [f"rw [{n}, arctan_compl (t := {self.show(p)}) (s := {self.show(q)}) (by cnum) (by {self.certificate(p * q, sp.Integer(1))}) {known(q)}]", DONE]
                q = self.surd(sp.radsimp(2 * b / (1 - b ** 2)))
                return r, [f"rw [{n}]", f"exact arctan_half (t := {self.show(p)}) (u := {self.show(q)}) (by cnum) (by cnum) (by {self.certificate(q * (1 - p ** 2), 2 * p)}) (by rw [{known(q)}]; ring)"]
            if abs(k - round(k)) > 1e-9: raise Unsupported(f"{name} of {lean(u)}")
            k = round(k)
            r = sp.Rational(k, 12) * self.catom("Real.pi", math.pi)
            th = num(Fr(k, 12)) * E("pi")
            s, c = self.raw(E("fun", "sin", th)), self.raw(E("fun", "cos", th))
            b = "(by linarith [Real.pi_pos]) (by linarith [Real.pi_pos])"
            if name == "arctan":
                return r, [f"rw [{n}]", f"have h := arctan_val (t := {self.show(p)}) (θ := {lean(th)}) {b} rfl rfl {self.ne_by(c)} (by {self.certificate(p * c, s)})", "rw [h]", DONE]
            return r, [f"rw [{n}]", f"have h := arcsin_val (t := {self.show(p)}) (θ := {lean(th)}) {b} (by {self.certificate(s, p)})", "rw [h]", DONE]
        raise Unsupported(f"{name} of a constant")

    def ne_by(self, raw):
        """raw symbol ≠ 0 through its value"""
        if raw not in self.equals: return self.sign(raw)
        v, name = self.equals[raw]
        return f"(by rw [{name}]; exact {self.sign(v)})"

    def sqrt(self, b):
        p, n = self.eq(b)
        v = self.back(p)
        if v is None:
            # a perfect square such as π²/4 or e²
            c, fs = sp.factor_list(p)
            if all(m % 2 == 0 for _, m in fs) and sp.sqrt(c).is_Rational:
                r = sp.expand(sp.sqrt(c) * sp.prod(g ** (m // 2) for g, m in fs))
                if self.value_of(r) < 0: r = -r
                return r, [f"rw [{n}]", "refine sqrt_sq_val (by cnum) ?_", self.certificate(p, r ** 2)]
            t = f"√({self.show(p)})"
            new = t not in self.atoms
            s = self.catom(t, math.sqrt(self.value_of(p)))
            if new: self.roots.append((s, p, "Real.sq_sqrt (by cnum)"))
            return s, [f"rw [{n}]"]
        if v == 0: return sp.Integer(0), [f"rw [{n}]; exact Real.sqrt_zero"]
        if not v.is_Rational:
            r = self.surd(sp.sqrtdenest(sp.sqrt(v)))
            if self.value_of(r) < 0: r = -r
            return r, [f"rw [{n}]", "refine sqrt_sq_val (by cnum) ?_", self.certificate(p, r ** 2)]
        r = self.surd(sp.sqrt(v))
        if r.is_Rational: return r, [f"rw [{n}]; exact sqrt_sq_val (by norm_num) (by norm_num)"]
        c, rest = r.as_coeff_Mul()[0], 1
        for x in r.free_symbols: rest *= int(re.search(r"\d+", self.text[x])[0])
        body = [f"rw [{n}]"]
        if c != 1: body.append(f"rw [sqrt_val (q := {self.show(c)}) (r := {lean_num(rest)}) (by norm_num) (by norm_num)]")
        for pr in list(sp.factorint(rest))[:-1]:
            body.append(f"rw [sqrt_mul_val (t := {lean_num(rest)}) (a := {lean_num(pr)}) (b := {lean_num(rest // pr)}) (by norm_num) (by norm_num)]")
            rest //= pr
        return r, body + ([DONE] if len(body) > 1 else [])

    def special(self, name, p, n):
        r = sp.expand(p / self.catom("Real.pi", math.pi))
        if not r.is_Rational or (12 * r).q != 1:
            x = self.value_of(p)
            if x < 0:
                q = sp.expand(-p)
                m = self.lemma(f"{self.show(q)} = {self.show(q)}", ["rfl"])
                v, body = self.special(name, q, m)
                k = self.lemma(f"Real.{name} {self.show(q)} = {self.show(v)}", body)
                return (-v if name == "sin" else v), [f"rw [{n}, show ({self.show(p)} : ℝ) = -{self.show(q)} by ring, Real.{name}_neg, {k}]", DONE]
            t = self.show(p)
            if t not in self.trig: self.trig[t] = (self.catom(f"Real.sin ({t})", math.sin(x)), self.catom(f"Real.cos ({t})", math.cos(x)))
            return self.trig[t][0 if name == "sin" else 1], [f"rw [{n}]"]
        k = int(12 * r)
        v, total = trig_value(self, k, name)
        return v, [f"rw [{n}, show ({self.show(p)} : ℝ) = {total} by ring]", *trig_simp(k), DONE]

    def exp(self, p, n):
        rest, val, texts, rws = p, sp.Integer(1), [], []
        for s in sorted(p.free_symbols, key=str):
            m = re.fullmatch(r"Real\.log \(\((\d+):ℝ\)\)", self.text[s])
            if not m and s in self.units and p.coeff(s, 1) == 1:
                val *= self.units[s]
                rws.append("Real.exp_log (by cnum)")
                rest = sp.expand(rest - s)
                texts.append(self.show(s))
            if not m: continue
            c, b = p.coeff(s, 1), int(m[1])
            base = f"({b}:ℝ)"
            if c.is_Rational and c.q == 1:
                k = abs(int(c))
                val *= sp.Rational(b) ** int(c)
                rws.append(f"exp_log_{'val' if c > 0 else 'neg'} (t := {self.show(c * s)}) (p := {base}) {k} (by norm_num) (by push_cast; ring)")
            elif c == sp.Rational(1, 2):
                val *= self.sqrt_atom(b) if sp.isprime(b) else self.surd(sp.sqrt(b))
                rws.append(f"exp_log_half (t := {self.show(c * s)}) (p := {base}) (by norm_num) (by ring)")
            elif c.is_Rational and c.q == 2 and c > 0:
                w = self.surd(sp.sqrt(b))
                val *= w ** int(c.p)
                rws.append(f"exp_log_halves (t := {self.show(c * s)}) (p := {base}) {int(c.p)} (by norm_num) (by push_cast; ring)")
            elif c == -sp.Rational(1, 2):
                w = self.surd(1 / sp.sqrt(b))
                val *= w
                rws.append(f"show Real.exp {self.show(c * s)} = {self.show(w)} by rw [show ({self.show(c * s)} : ℝ) = -(1 / 2 * Real.log {base}) by ring, Real.exp_neg, exp_log_half (p := {base}) (by norm_num) rfl]; exact inv_eq_of_mul_eq_one_right (by {self.certificate(self.surd(sp.sqrt(b)) * w, sp.Integer(1))})")
            else: raise Unsupported("exp of " + self.show(p))
            rest = sp.expand(rest - c * s)
            texts.append(self.show(c * s))
        if p == 0: return sp.Integer(1), [f"rw [{n}]; exact Real.exp_zero"]
        if rest != 0:
            pi = self.catom("Real.pi", math.pi)
            unit, kind = (pi, "pi") if rest.has(pi) else (sp.Integer(1), "one")
            c, d = sp.expand(rest / unit), self.den[kind]
            if not c.is_Rational or (c * d).q != 1: raise Unsupported("exp of " + self.show(p))
            b = self.show(unit / d)
            at = self.catom(f"Real.exp ({b})", math.exp((math.pi if kind == "pi" else 1.0) / d))
            m = int(c * d)
            if m > 0: v, arg, lem = at ** m, f"(({m}:ℕ):ℝ) * {b}", "exp_mul_nat"
            else:
                i = self.exp_inverse(b, at)
                self.val[i] = 1 / self.val[at]
                v, arg, lem = i ** (-m), f"-((({-m}:ℕ):ℝ) * {b})", "exp_neg_mul_nat"
            val *= v
            texts.append(self.show(rest))
            if m != 1: rws.append(f"show ({self.show(rest)} : ℝ) = {arg} by push_cast; ring, {lem}")
        raw = sp.expand(val)
        val = self.tidy(raw)
        head = [n] if len(texts) == 1 else [n, f"show ({self.show(p)} : ℝ) = {' + '.join(texts)} by ring"] + ["Real.exp_add"] * (len(texts) - 1)
        return val, [f"rw [{', '.join(head + rws)}]", "first | done | (norm_num; done) | ring1 | (norm_num; ring1) | (ring_nf; done)" + (f" | ({self.certificate(raw, val)})" if raw != val else "")]

    def log_raw(self, c):
        """symbol of log c for a rational c"""
        f = Fr(int(c.p), int(c.q))
        v, name = self.rational_log(f)
        if name is None: return v
        s = self.atom(f"Real.log {lean_num(f)}")
        self.val[s] = math.log(f)
        self.equals[s] = (v, name)
        return s

    def log_of(self, p):
        """raw symbol of log(show p), proved separately"""
        t = f"Real.log ({self.show(p)})"
        if t in self.atoms: return self.atoms[t]
        n = self.lemma(f"{self.show(p)} = {self.show(p)}", ["rfl"])
        v, body = self.log(p, n)
        s = self.atom(t)
        if v == s: return s
        return self.equal(s, v, body)

    def log(self, p, n):
        v = self.back(p)
        if v is not None and v.is_Rational:
            q, k = self.rational_log(Fr(int(v.p), int(v.q)))
            return q, [f"rw [{n}{', ' + k if k else ''}]"]

        c, q = p.as_content_primitive() if v is not None else (sp.Integer(1), p)
        if c != 1:
            lq = self.rational_log(Fr(int(c.p), int(c.q)))
            a = self.log_of(q)
            return self.tidy(lq[0] + a), [f"rw [{n}, show {self.show(p)} = {lean_num(Fr(int(c.p), int(c.q)))} * {self.show(q)} by ring, Real.log_mul (by norm_num) (ne_of_gt (by cnum))]", self.certificate(self.log_raw(c) + a, self.tidy(lq[0] + a))]

        def by_unit(power, fr, w, wlog, k):
            """log p from p^power = fr·w^k"""
            lhs, rhs = (p ** power, fr * w ** k) if k >= 0 else (p ** power * w ** (-k), sp.sympify(fr))
            if self.tidy(lhs - rhs) != 0: return None
            if sp.sympify(fr).is_Rational: lq = self.rational_log(Fr(int(sp.Rational(fr).p), int(sp.Rational(fr).q)))
            else: lq = None
            q = lq[0] if lq else self.log_of(fr)
            r = self.tidy((q + k * wlog[0]) / power)
            body = [f"rw [{n}]", f"refine log_val (q := {self.show(fr)}) (w := {self.show(w)}) {power} (by norm_num) (by cnum) (by cnum) (by cnum) {max(k, 0)} {max(-k, 0)} (by {self.certificate(lhs, rhs)}) ?_"]
            names = [x for x in ((lq[1] if lq else self.equals.get(q, (0, None))[1]), wlog[1]) if x]
            return r, body + [f"rw [{x}]" for x in names] + ["push_cast", DONE]

        one = self.atoms.get("Real.exp ((1:ℝ))")
        if v is None and one is not None:
            i = self.atoms.get("(Real.exp ((1:ℝ)))⁻¹")
            for k in [*range(-12, 0), *range(1, 13)]:
                q = p
                if k < 0 and i is not None and p.has(i) and sp.degree(p, i) == -k:
                    q = sp.expand(sum(c * one ** (-k - m) for (m,), c in sp.Poly(p, i).terms()))
                    if i in q.free_symbols: continue
                elif k > 0 and (i is None or not p.has(i)) and one in p.free_symbols and sp.rem(p, one ** k, one) == 0 and sp.rem(p, one ** (k + 1), one) != 0:
                    q = sp.expand(sp.cancel(p / one ** k))
                else: continue
                c = p * one ** (-k) if k < 0 else p
                if "log_exp" not in self.done: self.done["log_exp"] = self.lemma("Real.log (Real.exp ((1:ℝ))) = 1", ["exact Real.log_exp 1"])
                w = self.done["log_exp"]
                lhs = p * one ** (-k) if k < 0 else p
                rhs = q if k < 0 else q * one ** k
                lq = self.rational_log(Fr(int(q.p), int(q.q))) if q.is_Rational else None
                ql = lq[0] if lq else self.log_of(q)
                r = self.tidy(ql + k)
                nm = [x for x in ((lq[1] if lq else self.equals.get(ql, (0, None))[1]), w) if x]
                del c
                return r, [f"rw [{n}]", f"refine log_val (q := {self.show(q)}) (w := Real.exp ((1:ℝ))) 1 (by norm_num) (by cnum) (by cnum) (Real.exp_pos _) {max(k, 0)} {max(-k, 0)} (by {self.certificate(lhs, rhs)}) ?_",
                           *[f"rw [{x}]" for x in nm], "push_cast", DONE]
        sq = self.tidy(p ** 2)
        if v is not None and sq.is_Rational: return by_unit(2, sq, sp.Integer(1), (sp.Integer(0), None), 0)
        if v is not None and len(p.free_symbols) == 1:
            s = next(iter(p.free_symbols))
            d = int(re.search(r"\d+", self.text[s])[0])
            b, a = p.coeff(s, 1), p.coeff(s, 0)
            if a == 0:
                return by_unit(2, sp.Rational(b ** 2 * d), sp.Integer(1), (sp.Integer(0), None), 0)
            if d in UNITS:
                ua, ub = UNITS[d]
                w = ua + ub * s
                if sp.expand(p - w) == 0:
                    at = self.catom(f"Real.log ({self.show(w)})", math.log(self.value_of(w)))
                    self.units[at] = w
                    return at, [f"rw [{n}]"]
                at = self.catom(f"Real.log ({self.show(w)})", math.log(ua + ub * math.sqrt(d)))
                self.units[at] = w
                for power in (1, 2):
                    for k in range(-8, 9):
                        q = self.value_of(p) ** power / (ua + ub * math.sqrt(d)) ** k
                        fr = Fr(q).limit_denominator(2000)
                        if fr > 0 and abs(float(fr) - q) < 1e-10 and not (power == 1 and k == 1 and fr == 1):
                            r = by_unit(power, sp.Rational(fr.numerator, fr.denominator), w, (at, None), k)
                            if r: return r
        # an irreducible constant such as log(e + 1): kept, with its argument in normal form
        return self.catom(f"Real.log ({self.show(p)})", math.log(self.value_of(p))), [f"rw [{n}]"]


def parse_any(text, var="x"):
    names = {**NAMES, "Integral": lambda f, t: E("int", f, t[1], t[2]),
             "InverseOf": lambda f, t, lo, hi, x: E("inverse", f, lo, hi)}
    for v in "xtuy": names[v] = E("var", v)
    names["theta"] = E("var", "theta")
    return eval(text, {"__builtins__": {}}, names)  # noqa: S307


def lean_int(e):
    if e.kind == "int" and e.args[0].kind == "inverse": return f"(∫ x in ({lean(e.args[1])})..({lean(e.args[2])}), g x)"
    if e.kind == "int": return f"(∫ x in ({lean(e.args[1])})..({lean(e.args[2])}), {lean(e.args[0])})"
    if e.kind in ("add", "mul"): return f"({lean_int(e.args[0])} {'+' if e.kind == 'add' else '*'} {lean_int(e.args[1])})"
    if e.kind == "pow" and any(isinstance(a, E) and has_int(a) for a in e.args):
        raise Unsupported("power of an integral")
    if e.kind == "fun" and has_int(e.args[1]): raise Unsupported("function of an integral")
    return lean(e)


def has_int(e): return e.kind == "int" or any(has_int(a) for a in e.args if isinstance(a, E))


def has_abs(e):
    return (e.kind == "fun" and e.args[0] == "Abs" and has_var(e)) or any(has_abs(a) for a in e.args if isinstance(a, E))


def signed(e, x, keep_log=False):
    """|u| replaced by ±u, with the sign it has at x"""
    if keep_log and e.kind == "fun" and e.args[0] == "log" and e.args[1].kind == "fun" and e.args[1].args[0] == "Abs":
        return E("fun", "log", E("fun", "Abs", signed(e.args[1].args[1], x, True)))
    if e.kind == "fun" and e.args[0] == "Abs" and has_var(e):
        u = signed(e.args[1], x, keep_log)
        return u if numeric(e.args[1], x) > 0 else E("mul", num(-1), u)
    return E(e.kind, *(signed(a, x, keep_log) if isinstance(a, E) else a for a in e.args))


def breaks(f, lo, hi):
    """points inside the interval where some |u| changes its form"""
    a, b, found = numeric(lo), numeric(hi), {}

    def walk(e):
        if e.kind == "fun" and e.args[0] == "Abs" and has_var(e):
            vals = [numeric(e.args[1], a + (b - a) * i / 400) for i in range(1, 400)]
            if min(vals) > 1e-9 or max(vals) < -1e-9: return
            with _Timeout(20):
                roots = sp.solveset(to_sympy(e.args[1]), X, sp.Interval(to_sympy(lo), to_sympy(hi)))
            if not isinstance(roots, sp.FiniteSet): raise Unsupported("zeros of the absolute value")
            for r in roots:
                if a + 1e-9 < float(r) < b - 1e-9: found[round(float(r), 9)] = from_sympy(sp.expand_log(r, force=True))
        for t in e.args:
            if isinstance(t, E): walk(t)
    walk(f)
    return [found[k] for k in sorted(found)]


def order_proof(con, small, large):
    """tactic for small ≤ large"""
    tries = ["cnum", "exact Real.log_le_log (by norm_num) (by norm_num)", f"(rw [{con.eq(small)[1]}, {con.eq(large)[1]}]; cnum)"]
    try:
        names = [con.equals[s][1] for s in (con.raw(E("fun", "exp", small)), con.raw(E("fun", "exp", large))) if s in con.equals]
        if names: tries.append(f"exact Real.exp_le_exp.1 (by rw [{', '.join(dict.fromkeys(names))}]; cnum)")
    except Unsupported: pass
    if small.kind == "fun" and small.args[0] == "log" and small.args[1].kind == "num":
        tries.append("(refine (Real.log_le_sub_one_of_pos (by norm_num)).trans ?_; norm_num; done)")
    return "first | " + " | ".join(tries)


def interval(con, small, large):
    def value(e):
        s = con.raw(e)
        return con.equals[s][1] if s in con.equals else None
    return Interval(lean(small), lean(large), numeric(small), numeric(large), {"loE": small, "hiE": large, "value": value})


def perfect_squares(f, lo, hi):
    """√U in the integrand with U = W²: the pairs U -> W (W may change its sign)"""
    a, b, found = min(lo, hi), max(lo, hi), {}
    pts = [a + (b - a) * t for t in (0.11, 0.29, 0.47, 0.68, 0.91)]
    x = E("var", "x")
    one = num(1)
    s, c = E("fun", "sin", x), E("fun", "cos", x)
    half = num(Fr(1, 2)) * x
    exps = [E("fun", "exp", num(k) * x) for k in (2, 3, -1, -2, Fr(1, 2), Fr(-1, 2))]
    ex, em = E("fun", "exp", x), E("fun", "exp", num(-1) * x)
    basic = [ex, *exps, ex + em, s, c, s * c, s + c, s + num(-1) * c, E("fun", "sin", half), E("fun", "cos", half), E("pow", c, Fr(-1)), E("pow", s, Fr(-1))]

    def walk(e):
        if e.kind == "pow" and e.args[1].denominator == 2 and has_var(e.args[0]):
            U = e.args[0]
            if U in found: return
            forms = list(basic)
            try:
                n, d = sp.fraction(sp.cancel(sp.together(to_sympy(U))))
                if n.is_number and n < 0: d = sp.expand(-d)
                if not n.has(X) and d.has(X): forms.append(E("pow", from_sympy(d), Fr(-1, 2)))
                r = sp.sqrt(sp.factor(sp.cancel(sp.together(to_sympy(U)))))
                r = r.replace(sp.Abs, lambda t: t)
                if r.is_rational_function(X): forms.append(from_sympy(sp.expand(r)))
            except Unsupported: pass
            for w in forms:
                try:
                    q = [numeric(U, p) / numeric(w, p) ** 2 for p in pts]
                except (ValueError, ZeroDivisionError, OverflowError): continue
                if any(isinstance(t, complex) for t in q): continue
                if max(q) - min(q) > 1e-9 * abs(q[0]) or q[0] <= 0: continue
                k = sp.sqrt(sp.nsimplify(q[0], rational=True, tolerance=1e-10))
                if abs(float(k) ** 2 - q[0]) > 1e-9 * q[0]: continue
                found[U] = w if k == 1 else from_sympy(k) * w
                return
        for t in e.args:
            if isinstance(t, E): walk(t)
    walk(f)
    return found


def arcsin_roots(f, F, lo, hi):
    """1 - u² = W² for each arcsin u in F, with W = k·xʲ·√U and √U in the integrand"""
    roots, args, found = [], [], {}

    def walk(e, out, test):
        if test(e) and e not in out: out.append(e)
        for t in e.args:
            if isinstance(t, E): walk(t, out, test)
    walk(f, roots, lambda e: e.kind == "pow" and e.args[1] == Fr(1, 2) and has_var(e))
    walk(F, args, lambda e: e.kind == "fun" and e.args[0] == "arcsin" and has_var(e))
    pts = [lo + (hi - lo) * t for t in (0.11, 0.29, 0.47, 0.68, 0.91)]
    for a in args:
        inner = num(1) + num(-1) * E("pow", a.args[1], Fr(2))
        for R in roots:
            trig = R.args[0].kind == "fun"
            for W in ([R] if trig else [E("var", "x") * R]):
                q = [numeric(inner, p) / numeric(W, p) ** 2 for p in pts]
                if max(q) - min(q) > 1e-9 * abs(q[0]) or q[0] <= 0: continue
                k = sp.sqrt(sp.nsimplify(q[0], rational=True, tolerance=1e-10))
                if k.is_Rational: found[inner] = W if k == 1 else from_sympy(k) * W
    return found


def replace_roots(e, squares):
    if e.kind == "pow" and e.args[1].denominator == 2 and e.args[0] in squares:
        w = E("fun", "Abs", squares[e.args[0]])
        return w if e.args[1] == Fr(1, 2) else E("pow", w, e.args[1] * 2)
    return E(e.kind, *(replace_roots(a, squares) if isinstance(a, E) else a for a in e.args))


def smooth_block(f, lo, hi, con, name, F=None):
    """`have name : ∫ … = value := by …` with one antiderivative"""
    a, b = numeric(lo), numeric(hi)
    rev = a > b
    small, large = (hi, lo) if rev else (lo, hi)
    small_n, large_n = min(a, b), max(a, b)
    squares = perfect_squares(f, a, b)
    g = replace_roots(f, squares) if squares else f
    g = signed(g, (a + b) / 2) if has_abs(g) else g
    if not rev and has_var(f) and a > 0 and abs(a * b - 1) < 1e-9 and not has_abs(f):
        try: return king_block(f, lo, hi, con, name)
        except Unsupported: pass
    if F is None and not rev and king_first(f, lo, hi): return (reciprocal_block if reciprocal(f, lo, hi) else king_block)(f, lo, hi, con, name)
    try: F = F or (antiderivative(g, a, b) if has_var(g) else g * E("var", "x"))
    except Unsupported:
        if rev or has_abs(f): raise
        return king_block(f, lo, hi, con, name)
    Fb, Fa = subst(F, hi), subst(F, lo)
    raw = con.raw(Fb) - con.raw(Fa)
    p = con.tidy(raw)
    v = con.show(p)
    iv = interval(con, small, large)
    iv.closed = True
    cF, cf = iv.cont(F), iv.cont(f)
    iv.closed = False
    iv.squares = {**arcsin_roots(f, F, small_n, large_n), **{U: signed(E("fun", "Abs", w), (a + b) / 2) for U, w in squares.items()}}
    if SPLIT[0]:
        iv.powers = split_radicals([F, f], [small_n + (large_n - small_n) * t for t in (0.11, 0.29, 0.47, 0.68, 0.91)])
        iv.squares = {**{U: w for (U, n), w in iv.powers.items() if n == 2}, **iv.squares}
    d, term = iv.diff(F)
    eq = equality(iv, d, f)
    conds = iv.lines()
    out = [f"have {name} : (∫ x in ({lean(lo)})..({lean(hi)}), {lean(f)}) = {v} := by",
           f"  have hab : ({lean(small)}) ≤ ({lean(large)}) := by {order_proof(con, small, large)}"]
    body = [*conds,
            f"refine {'integral_eq_rev' if rev else 'integral_eq'} (F := fun x : ℝ => {lean(F)}) hab {cF} (fun x hx => ?_) {cf} ?_",
            f"· have h : HasDerivAt (fun x : ℝ => {lean(F)}) ({lean2(d)}) x := {term}",
            "  refine h.congr_deriv ?_", *("  " + t for t in eq),
            f"· show {lean(Fb)} - {lean(Fa)} = {v}", "  " + con.certificate(raw, p)]
    return out + ["  " + c for c in body], p


def factors(e):
    return factors(e.args[0]) + factors(e.args[1]) if e.kind == "mul" else [e]


def product(es):
    out = None
    for e in es: out = e if out is None else out * e
    return out or num(1)


def polynomial_pair(fs, y):
    """(K, rest) when the polynomial factors P of f satisfy P(x) + P(φ(x)) = K, a constant"""
    ps, rest = [], []
    for w in fs:
        try: ok = has_var(w) and to_sympy(w).is_polynomial(X)
        except Unsupported: ok = False
        (ps if ok else rest).append(w)
    if len(ps) < 2: return None
    P = to_sympy(product(ps))
    K = sp.expand(P + P.subs(X, to_sympy(y)))
    return None if K.has(X) else (from_sympy(K), product(rest))


def reciprocal(f, lo, hi):
    """(u, K, F) for f = c·cos u or c/(u² + d²) with u = x - K/x, K = lo·hi; F' = f·(1 + K/x²)"""
    K = sp.expand(to_sympy(lo) * to_sympy(hi))
    if numeric(lo) <= 0: return None
    u = X - K / X
    try: s = to_sympy(f)
    except Unsupported: return None
    x = E("var", "x")
    for w in walk_all(f):
        try: same = w.kind == "add" and sp.expand(to_sympy(w) - u) == 0
        except Unsupported: continue
        if not same: continue
        c = sp.simplify(s / sp.cos(u))
        if c.is_number: return w, from_sympy(K), from_sympy(c) * E("fun", "sin", w)
        inv = sp.expand(sp.simplify(1 / s) if not s.has(sp.cos) else X)
        for d in (1, 2, 3):
            c = sp.simplify(s * (u ** 2 + d ** 2))
            if c.is_number: return w, from_sympy(K), from_sympy(c / d) * E("fun", "arctan", num(Fr(1, d)) * w)
    return None


def walk_all(e):
    yield e
    for t in e.args:
        if isinstance(t, E): yield from walk_all(t)


def king_first(f, lo, hi):
    """the integrands whose own antiderivative is not worth searching for"""
    try: s = to_sympy(f)
    except Unsupported: return False
    a, b = to_sympy(lo), to_sympy(hi)
    if s.is_Add: return False
    if a == 0 and b == 1 and s.has(sp.log(X + 1)) and s.has(1 / (X ** 2 + 1) ** 2): return True
    if a == 0 and b == sp.pi and any(w.kind == "add" and to_sympy(w) == 3 * sp.pi - 2 * X for w in walk_all(f)): return True
    if s.has(sp.sqrt(sp.sin(X))) and sp.simplify(s / sp.sqrt(sp.sin(X)) / sp.sin(X / 2)).is_number | sp.simplify(s / sp.sqrt(sp.sin(X)) / sp.cos(X / 2)).is_number: return True
    if a == -b and s.has(sp.exp) and s.has(sp.sqrt(sp.cos(X) + 1)): return True
    # x²V' on [0, π] and xV' on [0, π/2]
    if a == 0 and b == sp.pi and next(quotient_derivatives(s / X ** 2 * sp.pi * (2 * X - sp.pi)), None) is not None: return True
    if a == 0 and b == sp.pi / 2 and s.has(X) and next(quotient_derivatives(sp.pi * s / X), None) is not None: return True
    if a == 0 and b == sp.pi / 2 and E("var", "x") in factors(f) and s.has(sp.exp(sp.sin(X))) and s.has(sp.exp(sp.cos(X))): return True
    return reciprocal(f, lo, hi) is not None


def reciprocal_block(f, lo, hi, con, name):
    """x ↦ K/x with K = lo·hi swaps the end points, and u = x - K/x changes only its sign"""
    u, K, F = reciprocal(f, lo, hi)
    x = E("var", "x")
    inv = E("pow", x, Fr(-1))
    y, jac = K * inv, K * E("pow", inv, Fr(2))
    g = f * (num(1) + jac)
    block, p = smooth_block(g, lo, hi, con, name + "g", F)
    iv = interval(con, lo, hi)
    iv.closed = True
    cf = iv.cont(f)
    total = con.tidy(p / 2)
    A, B, k = lean(lo), lean(hi), lean(K)
    val = "by first | (norm_num; done) | (field_simp; done) | (field_simp; ring)"
    out = [f"have {name} : (∫ x in ({A})..({B}), {lean(f)}) = {con.show(total)} := by",
           f"  have hab : ({A}) ≤ ({B}) := by {order_proof(con, lo, hi)}",
           f"  have h0 : 0 < ({A}) := by cnum", f"  have h1 : 0 < ({B}) := by cnum",
           f"  have hK : {k} = ({A}) * ({B}) := by first | (norm_num; done) | ring",
           f"  have px : ∀ x ∈ Set.Icc ({A}) ({B}), 0 < x := fun x hx => lt_of_lt_of_le h0 hx.1",
           *("  " + t for t in iv.lines()),
           f"  have s : ∀ x ∈ Set.Icc ({A}) ({B}), {lean(f)} + {lean(subst(f, y))} * {lean(jac)} = {lean(g)} := by",
           "    intro x hx", "    have x0 := (px x hx).ne'",
           f"    have r : {lean(subst(u, y))} = -{lean(u)} := by field_simp; ring",
           "    rw [r]; simp only [Real.cos_neg, neg_sq]; ring",
           f"  have e := king_map (f := fun x : ℝ => {lean(f)}) (g := fun x : ℝ => {lean(g)}) (φ := fun x : ℝ => {lean(y)}) (ψ := fun x : ℝ => {lean(jac)}) hab ({val}) ({val})",
           "    (fun x hx => by", "      have x0 := px x hx", f"      show {k} * x⁻¹ ∈ _", "      rw [← div_eq_mul_inv]",
           "      constructor", "      · rw [le_div_iff₀ x0]; have t := mul_le_mul_of_nonneg_left hx.2 h0.le; linarith",
           "      · rw [div_le_iff₀ x0]; have t := mul_le_mul_of_nonneg_left hx.1 h1.le; linarith)",
           "    (fun x hx => ((hasDerivAt_inv (px x hx).ne').const_mul _).congr_deriv (by first | (ring; done) | (field_simp; done) | (field_simp; ring)))",
           "    (continuousOn_const.mul ((continuousOn_inv₀.mono (fun x hx => (px x hx).ne')).pow 2))",
           f"    {cf} s {name}g",
           f"  exact e.trans (by {con.certificate(sp.expand(p / 2), total)})"]
    return block + out, total


def king_block(f, lo, hi, con, name):
    """f(x) + f(φ(x))·|φ'(x)| = g(x), where φ swaps the end points and g has an antiderivative

    φ(x) = c - x (King property),  1/x  or  c(c-x)/(c+x).
    """
    a, b = numeric(lo), numeric(hi)
    pts = [a + (b - a) * t for t in (0.13, 0.37, 0.61, 0.83)]
    x = E("var", "x")
    cs = sp.expand(to_sympy(lo) + to_sympy(hi))
    c = from_sympy(cs)
    maps = [("king", num(-1) * x if cs == 0 else c + num(-1) * x, None)]
    if a > 0 and abs(a * b - 1) < 1e-9: maps.append(("king_inv", E("pow", x, Fr(-1)), E("pow", E("pow", x, Fr(-1)), Fr(2))))
    if a == 0:
        d = E("pow", hi + x, Fr(-1))
        maps.append(("king_mobius", hi * (hi + num(-1) * x) * d, num(2) * E("pow", hi, Fr(2)) * E("pow", d, Fr(2))))
    fs = factors(f)
    found = None
    for lemma, y, jac in maps:
        other = subst(f, y) if jac is None else subst(f, y) * jac
        options = []
        for i, w in enumerate(fs):
            rest = fs[:i] + fs[i + 1:]
            options += [(product(rest), None), (product([c] + rest), None)]
            if w.kind == "fun" and w.args[0] == "log":
                try: K = [numeric(w.args[1], p) * numeric(w.args[1], numeric(y, p)) for p in pts]
                except (ValueError, ZeroDivisionError): continue
                if max(K) - min(K) > 1e-9: continue
                K = sp.nsimplify(K[0], rational=True, tolerance=1e-10)
                g = num(0) if K == 1 else product([E("fun", "log", from_sympy(K))] + rest)
                options.append((g, (w, from_sympy(K))))
        if jac is None and E("pow", x, Fr(2)) in fs:     # x² - (c-x)² = c(2x-c)
            i = fs.index(E("pow", x, Fr(2)))
            options.append((product([c, num(2) * x + num(-1) * c] + fs[:i] + fs[i + 1:]), None))
        for i, w in enumerate(fs):
            if w.kind != "fun" or w.args[0] != "log" or not king_first(f, lo, hi): continue
            # both logarithms stay: f + f∘φ·|φ'| = (R - R')·log u + R'·log K
            R = product(fs[:i] + fs[i + 1:])
            R1 = subst(R, y) if jac is None else subst(R, y) * jac
            try: K = numeric(w.args[1], pts[0]) * numeric(w.args[1], numeric(y, pts[0]))
            except (ValueError, ZeroDivisionError): continue
            K = from_sympy(sp.nsimplify(K, rational=True, tolerance=1e-10))
            q0, q1 = (sp.factor(sp.cancel(sp.together(t))) for t in (to_sympy(R) - to_sympy(R1), to_sympy(R1)))
            options.append((from_sympy(q0) * w + from_sympy(q1) * E("fun", "log", K), (w, K)))
        pair = polynomial_pair(fs, y) if jac is None and king_first(f, lo, hi) else None
        if pair: options.append((product([pair[0]] + factors(pair[1])), None))
        if jac is None and king_first(f, lo, hi) and to_sympy(f).has(sp.sqrt(sp.sin(X))):
            half = E("fun", "sin", num(Fr(1, 2)) * x) + E("fun", "cos", num(Fr(1, 2)) * x)
            root = E("pow", E("fun", "sin", x), Fr(1, 2))
            options.append((from_sympy(sp.nsimplify(numeric(f, pts[1]) / numeric(root, pts[1]) / max(1e-9, numeric(next(t for t in walk_all(f) if t.kind == "fun" and t.args[0] in ("sin", "cos") and t.args[1] != x), pts[1])), rational=True, tolerance=1e-9)) * half * root, None))
        if jac is None:
            sc = E("fun", "sin", x) * E("fun", "cos", x)
            try:
                v0, v1 = (numeric(f, p) + numeric(other, p) for p in pts[:2])
                k = Fr((v1 - v0) / (numeric(sc, pts[1]) - numeric(sc, pts[0]))).limit_denominator(60)
                m = Fr(v0 - float(k) * numeric(sc, pts[0])).limit_denominator(60)
                options.append((num(m) + num(k) * sc, None))
            except (ValueError, ZeroDivisionError): pass
        if SPLIT[0]: options.append((num(0), None))     # f + f∘φ·|φ'| = 0
        for g, log_ in options:
            try: ok = all(abs(numeric(f, p) + numeric(other, p) - numeric(g, p)) < 1e-9 for p in pts)
            except (ValueError, ZeroDivisionError): ok = False
            if ok:
                found = found or (lemma, y, other, g, log_)
    if not found: raise Unsupported("no elementary antiderivative found")
    lemma, y, other, g, log_ = found
    block, p = smooth_block(g, lo, hi, con, name + "g")
    iv = interval(con, lo, hi)
    iv.closed = True
    cf = iv.cont(f)

    def prepare(alg):
        """log u(φ(x)) = log K - log u(x)"""
        if not log_: return
        w, K = log_
        v = subst(w, y)
        l1, l2 = alg.raw(w), alg.raw(v)
        lk = sp.Integer(0) if K == num(1) else alg.raw(E("fun", "log", K))
        uv = w.args[1] * v.args[1]
        alg.equal(l2, alg.canon(lk - l1), [
            f"have t : {lean(w)} + {lean(v)} = Real.log {lean(K)} := by",
            f"  rw [← Real.log_mul {iv.ne(w.args[1])} {iv.ne(v.args[1])}]", "  congr 1", "  " + alg.certificate(alg.raw(uv), alg.raw(K)),
            *(["rw [Real.log_one] at t"] if K == num(1) else []), "linarith"])
    eq = equality(iv, f + other, g, prepare)
    total = con.tidy(p / 2)
    out = [f"have {name} : (∫ x in ({lean(lo)})..({lean(hi)}), {lean(f)}) = {con.show(total)} := by"]
    common = [f"have hab : ({lean(lo)}) ≤ ({lean(hi)}) := by {order_proof(con, lo, hi)}", *iv.lines(),
              f"have s : ∀ x ∈ Set.Icc ({lean(lo)}) ({lean(hi)}), {lean(f)} + {lean(other)} = {lean(g)} := by",
              "  intro x hx", *("  " + t for t in eq)]
    fg = f"(f := fun x : ℝ => {lean(f)}) (g := fun x : ℝ => {lean(g)})"
    if lemma == "king":
        use = [f"have e := king {fg} (c := {lean(c)}) hab (by ring) {cf} (fun x hx => by",
               f"  have r : ({lean(c)}) - x = {lean(y)} := by ring",
               "  beta_reduce; rw [r]; exact s x hx)" + f" {name}g"]
    elif lemma == "king_inv":
        ab = con.certificate(con.raw(lo) * con.raw(hi), sp.Integer(1))
        use = [f"have e := king_inv {fg} hab (by cnum) (by {ab}) {cf} s {name}g"]
    else: use = [f"have e := king_mobius {fg} (c := {lean(hi)}) (by cnum) {cf} s {name}g"]
    last = con.certificate(sp.expand(p / 2), total)
    if ALT[0] and last == "ring": last = "try ring"       # rw may have closed the goal
    return block + out + ["  " + t for t in [*common, *use, "rw [e]", last]], total


def integral_block(node, con, name):
    f, lo, hi = node.args
    if f.kind == "inverse": return inverse_block(node, con, name)
    if has_int(f) or has_var(lo) or has_var(hi): raise Unsupported("nested integral")
    a, b = numeric(lo), numeric(hi)
    if abs(a - b) < 1e-12: raise Unsupported("empty interval")
    squares = perfect_squares(f, a, b)
    g = replace_roots(f, squares)
    cuts = breaks(g, lo, hi) if has_abs(g) and a < b else []
    if not cuts: return smooth_block(f, lo, hi, con, name)
    pts = [lo, *cuts, hi]
    iv = interval(con, lo, hi)
    iv.closed = True
    cf = iv.cont(f)
    out = [f"have {name}c : ContinuousOn (fun x : ℝ => {lean(f)}) (Set.Icc ({lean(lo)}) ({lean(hi)})) := by",
           *("  " + t for t in iv.lines()), f"  exact {cf}"]
    total, have = sp.Integer(0), None
    for i in range(len(pts) - 1):
        block, p = smooth_block(f, pts[i], pts[i + 1], con, f"{name}p{i}")
        out += block
        if i == 0: total, have = p, f"{name}p0"
        else:
            new = con.tidy(total + p)
            last = name if i == len(pts) - 2 else f"{name}s{i}"
            o1, o2, o3 = (order_proof(con, s, t) for s, t in ((lo, pts[i]), (pts[i], pts[i + 1]), (pts[i + 1], hi)))
            out += [f"have {last} : (∫ x in ({lean(lo)})..({lean(pts[i + 1])}), {lean(f)}) = {con.show(new)} := by",
                    f"  rw [integral_split (by {o1}) (by {o2}) ({name}c.mono (Set.Icc_subset_Icc le_rfl (by {o3}))) {have} {name}p{i}]",
                    f"  {con.certificate(total + p, new)}"]
            total, have = new, last
    return out, total


def exact_point(f, value, lo, hi):
    """t in [lo, hi] with f(t) = value (f increasing)"""
    a, b = lo, hi
    for _ in range(200):
        m = (a + b) / 2
        if numeric(f, m) < value: a = m
        else: b = m
    r = (a + b) / 2
    t = Fr(r).limit_denominator(60)
    if abs(float(t) - r) < 1e-11: return num(t)
    q = Fr(r / math.pi).limit_denominator(12)
    if abs(float(q) - r / math.pi) < 1e-11: return num(q) * E("pi")
    n = round(math.exp(r))
    if n > 1 and abs(math.log(n) - r) < 1e-11: return E("fun", "log", num(n))
    raise Unsupported("end point of the inverse function")


def change_of_variable(f, p, q, al, be, inverse_at, con):
    """The arguments of integral_inverse up to the last one, the conditions and f' """
    iv = interval(con, p, q)
    iv.closed = True
    d, term = iv.diff(f)
    fp = from_sympy(sp.diff(to_sympy(f), X))
    if f.kind == "apow": fp = f * E("fun", "log", num(f.args[0])) * from_sympy(sp.diff(to_sympy(f.args[1]), X))
    eq = equality(iv, d, fp)
    conds = iv.lines()
    nn = interval(con, p, q)
    nn.closed = True
    try: pos, posl = f"{nn.pos(fp)}.le", nn.lines()
    except Unsupported: pos, posl = None, []
    if pos is None:
        if lean(fp) == lean(E("fun", "cos", E("var", "x"))):
            pos = "(Real.cos_nonneg_of_mem_Icc ⟨by linarith [hx.1, Real.pi_pos], by linarith [hx.2, Real.pi_pos]⟩)"
        elif "Real.exp" in lean(fp) and "⁻¹" not in lean(fp) and numeric(p) == 0 and not to_sympy(fp).is_Mul:
            pos = "(by have := Real.exp_le_exp.2 (show (-1:ℝ) * x ≤ x by linarith [hx.1]); linarith)"
        elif numeric(p) >= 0: pos = "(by have x0 : 0 ≤ x := le_trans (by norm_num) hx.1; positivity)"
        else: raise Unsupported("sign of the derivative")
    ends = []
    for t, u in ((p, al), (q, be)):
        l, r_ = con.raw(subst(f, t)), con.raw(u)
        ends.append(f"(by show {lean(subst(f, t))} = {lean(u)}; {con.certificate(l, r_)})")
    lines = [f"have hab : ({lean(p)}) ≤ ({lean(q)}) := by {order_proof(con, p, q)}", *conds, *(t.replace("have H", "have P") for t in posl)]
    call = f"integral_inverse (f := fun x : ℝ => {lean(f)}) (f' := fun x : ℝ => {lean(fp)}) hab (fun x hx => ?_) (fun x hx => {pos.replace('(H', '(P')}) {inverse_at} {ends[0]} {ends[1]}"
    derivative = [f"· have h : HasDerivAt (fun x : ℝ => {lean(f)}) ({lean2(d)}) x := {term}", "  refine h.congr_deriv ?_", *("  " + t for t in eq)]
    return lines, call, derivative, fp


def inverse_block(node, con, name):
    """∫ f⁻¹(x) dx by the substitution x = f(t); f⁻¹ is a function g with g(f t) = t"""
    f, dlo, dhi = node.args[0].args
    al, be = node.args[1:]
    p, q = (exact_point(f, numeric(t), numeric(dlo), numeric(dhi)) for t in (al, be))
    lines, call, derivative, fp = change_of_variable(f, p, q, al, be, "(fun t ht => hg t ⟨?_, ?_⟩)", con)
    block, v = smooth_block(E("var", "x") * fp, p, q, con, name + "t")
    out = [f"have {name} : (∫ x in ({lean(al)})..({lean(be)}), g x) = {con.show(v)} := by",
           *("  " + t for t in lines), f"  refine {call} {name}t", *("  " + t for t in derivative),
           f"  · have := ht.1; have o : ({lean(dlo)}) ≤ ({lean(p)}) := by {order_proof(con, dlo, p)}", "    linarith",
           f"  · have := ht.2; have o : ({lean(q)}) ≤ ({lean(dhi)}) := by {order_proof(con, q, dhi)}", "    linarith"]
    return block + out, v


def prove_pair(name, c):
    """∫_a^b f dx + ∫_{f(a)}^{f(b)} g dx = ∫_a^b (x f)' dx for the inverse g of f"""
    total, value = parse_any(c["expr"]), parse_any(c["value"])
    if total.kind != "add" or any(t.kind != "int" for t in total.args): raise Unsupported("not a sum of two integrals")
    (f, a, b), (g, al, be) = sorted((t.args for t in total.args), key=lambda t: "Real.log" in lean(t[0]) or "3⁻¹" in lean(t[0]))
    con = Const()
    con.integrals = {}
    con.den = exp_units([value, subst(f, a), subst(f, b), al, be])
    x = E("var", "x")
    x0 = "(le_trans (by norm_num) ht.1 : (0:ℝ) ≤ t)"
    at = lean(subst(g, f)).replace("x", "t").replace("Real.etp", "Real.exp")
    if f.kind == "fun": how = f"rw [Real.log_exp, Real.sqrt_sq {x0}]"
    elif f.kind == "apow": how = f"rw [Real.log_rpow (by norm_num), Real.sqrt_mul (sq_nonneg t), Real.sqrt_sq {x0}, mul_assoc, mul_inv_cancel₀ (Real.sqrt_pos.2 (Real.log_pos (by norm_num))).ne', mul_one]"
    else: how = (f"have t0 := {x0}; rw [Real.sq_sqrt (by positivity)]; "
                 "(first | rw [show t ^ 3 + 1 + -1 = t ^ 3 by ring] | rw [show -1 + (t ^ 3 + 1) = t ^ 3 by ring]); "
                 "rw [← Real.rpow_natCast, ← Real.rpow_mul t0]; norm_num")
    lines, call, derivative, fp = change_of_variable(f, a, b, al, be, f"(fun t ht => by show {at} = t; {how})", con)
    whole = f + x * fp
    block, v = smooth_block(whole, a, b, con, "I0", x * f)
    iv = interval(con, a, b)
    iv.closed = True
    c1, c2 = iv.cont(f), iv.cont(x * fp)
    area = f"(∫ x in ({lean(a)})..({lean(b)}), {lean(x * fp)})"
    out = [*block, f"have I1 : (∫ x in ({lean(al)})..({lean(be)}), {lean(g)}) = {area} := by",
           *("  " + t for t in lines), f"  refine {call} rfl", *("  " + t for t in derivative),
           f"have hab : ({lean(a)}) ≤ ({lean(b)}) := by {order_proof(con, a, b)}", *iv.lines(),
           f"have i1 : IntervalIntegrable (fun x : ℝ => {lean(f)}) MeasureTheory.volume ({lean(a)}) ({lean(b)}) :=",
           f"  ContinuousOn.intervalIntegrable (by rw [Set.uIcc_of_le hab]; exact {c1})",
           f"have i2 : IntervalIntegrable (fun x : ℝ => {lean(x * fp)}) MeasureTheory.volume ({lean(a)}) ({lean(b)}) :=",
           f"  ContinuousOn.intervalIntegrable (by rw [Set.uIcc_of_le hab]; exact {c2})",
           f"have e : (∫ x in ({lean(a)})..({lean(b)}), {lean(f)}) + (∫ x in ({lean(al)})..({lean(be)}), {lean(g)}) = {con.show(v)} := by",
           "  rw [I1, ← intervalIntegral.integral_add i1 i2]; exact I0",
           *([] if total.args[0].args[0] == f else ["rw [add_comm]"]),
           f"exact e.trans (by {con.certificate(v, con.raw(value))})"]
    return "\n".join([f"theorem {name} :", f"    {lean_int(total)} = {lean(value)} := by"] + ["  " + t for t in con.lines_ + out])


def exp_units(exprs):
    """common denominators of the exponents rπ and r"""
    den = {"pi": 1, "one": 1}

    def walk(e):
        if e.kind == "fun" and e.args[0] == "exp" and not has_var(e):
            try: s = sp.expand(to_sympy(e.args[1]))
            except Unsupported: s = sp.Integer(0)
            for t, k in ((s.coeff(sp.pi, 1), "pi"), (s.subs(sp.pi, 0).as_coeff_Add()[0], "one")):
                if t.is_Rational: den[k] = math.lcm(den[k], int(t.q))
        for b in e.args:
            if isinstance(b, E): walk(b)
    for e in exprs: walk(e)
    return den


def prove_value(name, expr, value):
    con = Const()
    con.integrals = {}
    nodes = []

    def walk(e):
        if e.kind == "int":
            if e not in nodes: nodes.append(e)
            return
        for b in e.args:
            if isinstance(b, E): walk(b)
    walk(expr)
    if not nodes: raise Unsupported("no integral")
    ends = [value]
    given = ""
    for n in nodes:
        if n.args[0].kind == "inverse":
            f, a, b = n.args[0].args
            given = f" (g : ℝ → ℝ) (hg : ∀ x ∈ Set.Icc ({lean(a)}) ({lean(b)}), g ({lean(f)}) = x)"
            ends += [f, n.args[1], n.args[2]]
            continue
        ends += [subst(n.args[0], n.args[1]), subst(n.args[0], n.args[2])]
    con.den = exp_units(ends)
    blocks = []
    for i, n in enumerate(nodes):
        block, p = integral_block(n, con, f"I{i}")
        s = con.atom(lean_int(n))
        con.val[s] = con.value_of(p)
        con.equals[s] = (p, f"I{i}")
        con.integrals[n] = s
        blocks += block
    final = con.certificate(con.raw(expr), con.raw(value))
    lines = [f"theorem {name}{given} :", f"    {lean_int(expr)} = {lean(value)} := by"]
    return "\n".join(lines + ["  " + t for t in con.lines_ + blocks + [final]])


def prove_def(name, c):
    node = E("int", parse_any(c["f"]), parse_any(c["a"]), parse_any(c["b"]))
    return prove_value(name, node, parse_any(c["value"]))


PROVERS = {"anti": prove_anti, "def": prove_def, "val": prove_pair}


def root_lemmas(n):
    """about the n-th root x ^ (n⁻¹), n > 3 (and the split of a cube root)"""
    return [
        f"have root_pow{n} : ∀ b : ℝ, 0 < b → (b ^ ({n}⁻¹:ℝ)) ^ {n} = b := fun b h => by",
        "  rw [← Real.rpow_natCast, ← Real.rpow_mul h.le]; norm_num",
        f"have root_val{n} : ∀ b w : ℝ, 0 ≤ w → b = w ^ {n} → b ^ ({n}⁻¹:ℝ) = w := fun b w hw h => by",
        "  rw [h, ← Real.rpow_natCast, ← Real.rpow_mul hw]; norm_num",
        f"have d_root{n} : ∀ {{u : ℝ → ℝ}} {{u' y : ℝ}}, HasDerivAt u u' y → 0 < u y →",
        f"    HasDerivAt (fun y => (u y) ^ ({n}⁻¹:ℝ)) (u' * ((u y) ^ ({n}⁻¹:ℝ))⁻¹ ^ {n - 1} * (1/{n}:ℝ)) y := by",
        "  intro u u' y h hp",
        f"  refine (h.rpow_const (p := ({n}⁻¹:ℝ)) (Or.inl hp.ne')).congr_deriv ?_",
        f"  have e : (u y) ^ (({n}⁻¹:ℝ) - 1) = ((u y) ^ ({n}⁻¹:ℝ))⁻¹ ^ {n - 1} := by",
        "    rw [← Real.rpow_neg hp.le, ← Real.rpow_natCast, ← Real.rpow_mul hp.le]; norm_num",
        "  rw [e]; ring",
    ]


def add_root_lemmas(src):
    used = sorted({int(n) for n in re.findall(r"\^ \((\d+)⁻¹:ℝ\)", src) if int(n) > 3} | ({3} if "root_val3 " in src else set()))
    if not used: return src
    head, body = src.split(":= by\n", 1)
    return head + ":= by\n" + "".join(f"  {t}\n" for n in used for t in root_lemmas(n)) + body


def build(job):
    name, c = job
    error = None
    for SPLIT[0], XPOS[0], EXPSUM[0] in ((False, False, False), (True, False, False), (True, True, False), (False, False, True), (True, False, True)):
        if XPOS[0] and c["type"] != "anti": continue
        try:
            return add_root_lemmas(PROVERS[c["type"]](name, c)), None
        except Unsupported as exc:
            error = error or str(exc)
        except Exception as exc:  # noqa: BLE001
            error = error or f"{type(exc).__name__}: {exc}"
    return None, error


def run_lean(job):
    path, names, timeout = job
    env = {**os.environ, "PATH": f"{Path.home()}/.elan/bin:" + os.environ["PATH"]}
    # a new session, so that the time limit also stops the child process of lake
    p = subprocess.Popen(["lake", "env", "lean", "--tstack=262144", str(path)], cwd=LEAN, env=env, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True, start_new_session=True)
    try:
        log, _ = p.communicate(timeout=timeout)
        if len(names) == 1 or "axioms" in log: return [(path, names, log)]
    except subprocess.TimeoutExpired:
        os.killpg(p.pid, signal.SIGKILL)
        p.communicate()
    if len(names) == 1: return [(path, names, "time limit")]
    # one slow proof must not hide the others: check them one by one
    out, text = [], path.read_text()
    head = text[:text.index("\n-- ")]
    for part in re.split(r"\n(?=-- )", text[len(head):].split("\n#print axioms")[0]):
        m = re.search(r"^theorem (\w+)", part, re.M)
        if not m: continue
        one = path.with_name(f"One_{m[1]}.lean")
        one.write_text(f"{head}\n{part}\n#print axioms {m[1]}\n")
        out += run_lean((one, [m[1]], min(timeout, 120)))
    return out


def build_library():
    env = {**os.environ, "PATH": f"{Path.home()}/.elan/bin:" + os.environ["PATH"]}
    r = subprocess.run(["lake", "build"], cwd=LEAN, env=env, capture_output=True, text=True)
    if r.returncode:
        sys.exit("lean/IntegralLab.lean does not build:\n" + (r.stdout + r.stderr)[-3000:])


def fingerprint(src):
    """Identifies a proof by its text (without the running number), the library and the Lean version."""
    base = "".join((LEAN / f).read_text() for f in ("IntegralLab.lean", "lean-toolchain", "lake-manifest.json"))
    return hashlib.sha256((base + re.sub(r"\bp\d+\b", "p", src)).encode()).hexdigest()


def check(jobs, built, variants, out, chunk, timeout, workers, record="", no_check=False):
    """Runs Lean on the written proofs. Returns the names of the proved claims and
    {name: reason} for the others."""
    out = Path(out)
    out.mkdir(parents=True, exist_ok=True)
    for old in [*out.glob("Chunk*.lean"), *out.glob("One_*.lean")]: old.unlink()
    failed, good, proved, prints = {}, [], set(), {}
    record = Path(record) if record else None
    known = set(record.read_text().split()) if record and record.exists() else set()
    for (name, _), (src, err) in zip(jobs, built):
        if err: failed[name] = "no proof written: " + err
        else:
            good.append((name, src))
            if record: prints[name] = fingerprint(src)
    written = len(good)
    if not no_check:
        proved = {n for n, _ in good if prints.get(n) in known}
        good = [(n, src) for n, src in good if n not in proved]
    files = []
    for i in range(0, len(good), chunk):
        part = good[i:i + chunk]
        path = out / f"Chunk{i // chunk:03d}.lean"
        head = "import IntegralLab\nopen IntegralLab\nset_option linter.all false\nset_option maxHeartbeats 4000000\n"
        body = "\n\n".join(f"-- {variants[n]}\n{s}" for n, s in part)
        path.write_text(head + "\n" + body + "\n\n" + "\n".join(f"#print axioms {n}" for n, _ in part) + "\n")
        files.append((path, [n for n, _ in part], timeout))
    print(f"claims: {len(jobs)}, sources written: {written}, already recorded: {len(proved)}", flush=True)
    if not no_check:
        build_library()
        with concurrent.futures.ThreadPoolExecutor(workers) as ex:
            done = concurrent.futures.as_completed([ex.submit(run_lean, f) for f in files])
            for path, names, log in (t for d in done for t in d.result()):
                # a theorem counts only when Lean reports its axioms, all of them allowed
                found = {}
                for m in re.finditer(r"'(\w+)' (does not depend on any axioms|depends on axioms: \[([^\]]*)\])", log):
                    found[m[1]] = {a.strip() for a in (m[3] or "").split(",") if a.strip()}
                starts = [(n, no) for no, line in enumerate(path.read_text().splitlines(), 1) if (m := re.match(r"theorem (\w+)", line)) for n in [m[1]]]
                errors = {}
                for m in re.finditer(r":(\d+):\d+: error: ((?:.|\n)*?)(?=\n\S*:\d+:\d+: |\Z)", log):
                    owner = [n for n, no in starts if no <= int(m[1])]
                    if owner: errors.setdefault(owner[-1], m[2][:700])
                for n in names:
                    if n in errors or n not in found: failed[n] = errors.get(n, "no result from Lean: " + log[-300:])
                    elif not found[n] <= ALLOWED_AXIOMS: failed[n] = f"axioms {found[n]}"
                    else:
                        proved.add(n)
                        if record:
                            with record.open("a") as f: f.write(prints[n] + "\n")
    return proved, failed


def build_all(jobs, workers, second=False):
    """[(source, error)]; second: the proofs for the claims whose first proof Lean rejects"""
    ALT[0] = second
    try:
        with multiprocessing.Pool(workers) as pool: return pool.map(build, jobs, chunksize=4)
    finally: ALT[0] = False


def prove_all(jobs, built, variants, out, chunk, timeout, workers, record="", no_check=False):
    """check, then a second proof for the claims that Lean rejected. Returns the names of the
    proved claims, {name: reason} for the others and {name: source} of the second proofs."""
    proved, failed = check(jobs, built, variants, out, chunk, timeout, workers, record, no_check)
    again = [job for job, (src, _) in zip(jobs, built) if src and job[0] in failed]
    if not again: return proved, failed, {}
    print(f"a second proof for {len(again)} claims that Lean rejected", flush=True)
    rebuilt = build_all(again, workers, second=True)
    second, still = check(again, rebuilt, variants, Path(out) / "second", chunk, timeout, workers, record)
    failed = {n: e for n, e in failed.items() if n not in second} | still
    return proved | second, failed, {n: src for (n, _), (src, _) in zip(again, rebuilt) if n in second}


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--binary", default=str(ROOT / "target/release/integral-cli"))
    ap.add_argument("--only", default="", help="family/variant prefix")
    ap.add_argument("--types", default="anti")
    ap.add_argument("--per-variant", type=int, default=0, help="at most this many distinct claims of each variant")
    ap.add_argument("--chunk", type=int, default=60)
    ap.add_argument("--jobs", type=int, default=os.cpu_count())
    ap.add_argument("--timeout", type=int, default=600, help="seconds for one Lean file")
    ap.add_argument("--no-check", action="store_true", help="only write the sources")
    ap.add_argument("--report", default="", help="write the proved and the total number of claims of each variant")
    ap.add_argument("--record", default="", help="file of proofs already accepted by Lean: they are not run again, new ones are added at once")
    ap.add_argument("--out", default=str(LEAN / "generated"))
    args = ap.parse_args()

    text = subprocess.run([args.binary, "claims"], capture_output=True, text=True, check=True).stdout
    claims, where = {}, collections.defaultdict(int)
    types = set(args.types.split(","))
    for line in text.splitlines():
        row = json.loads(line)
        variant = row["family"] + "/" + row["variant"]
        if not variant.startswith(args.only): continue
        for c in row["claims"]:
            if c["type"] not in types: continue
            key = json.dumps({k: v for k, v in c.items() if k != "points"}, sort_keys=True)
            if key in claims: continue
            if args.per_variant and where[variant] >= args.per_variant: continue
            where[variant] += 1
            claims[key] = (variant, c)
    jobs = [(f"p{i}", c) for i, (_, c) in enumerate(claims.values())]
    variants = {f"p{i}": v for i, (v, _) in enumerate(claims.values())}
    built = build_all(jobs, args.jobs)
    proved, failed, _ = prove_all(jobs, built, variants, args.out, args.chunk, args.timeout, args.jobs, args.record, args.no_check)
    by = collections.defaultdict(list)
    for n, e in failed.items(): by[variants[n]].append((n, e))
    for v, items in sorted(by.items()):
        print(f"FAIL {v} ({len(items)}): {items[0][0]}: {items[0][1]}")
    if args.report:
        ok = collections.Counter(variants[n] for n in proved)
        Path(args.report).write_text("variant\tproved\tclaims\n" + "".join(f"{v}\t{ok[v]}\t{n}\n" for v, n in sorted(where.items())))
    print(f"variants: {len(where)}, proved claims: {len(proved)}")
    print(f"FAILURES {len(failed)}")
    return 1 if failed else 0


if __name__ == "__main__":
    fix_hash_seed()
    sys.exit(main())
