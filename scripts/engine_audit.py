#!/usr/bin/env python3
"""Independent audit of the Rust engine with sympy and mpmath.

1. Every claim of every parameter set (``integral-cli claims``) is checked
   again here, with sympy's parser and derivative and mpmath's quadrature at
   30 digits: nothing of the Rust evaluator is reused.
2. The problem each construction builds at its registry parameters
   (``integral-cli examples``) is compared with the example of taxonomy.json.

    python3 scripts/engine_audit.py [--every N] [--binary PATH]

Exit status 1 when anything disagrees.
"""
from __future__ import annotations

import argparse
import json
import multiprocessing
import subprocess
import sys
from pathlib import Path

import mpmath as mp
import sympy as sp

ROOT = Path(__file__).resolve().parent.parent
mp.mp.dps = 30
TOL = mp.mpf("1e-9")

InverseOf = sp.Function("InverseOf")
NAMES = {name: sp.Symbol(name, real=True) for name in ["x", "t", "a", "k", "n", "f", "p", "A", "B", "theta"]}
NAMES.update({"InverseOf": InverseOf, "E": sp.E})


def parse(text: str) -> sp.Expr:
    return sp.sympify(text, locals=NAMES)


def ev(e, env: dict) -> mp.mpf:
    """Evaluate a sympy expression with mpmath, integrals and inverses included."""
    if e.is_Number:
        return mp.mpf(sp.Rational(e).p) / mp.mpf(sp.Rational(e).q) if e.is_Rational else mp.mpf(str(sp.N(e, 40)))
    if e.is_Symbol:
        return env[e.name]
    if e is sp.pi:
        return mp.pi
    if e is sp.E:
        return mp.e
    if isinstance(e, sp.Add):
        return mp.fsum(ev(a, env) for a in e.args)
    if isinstance(e, sp.Mul):
        r = mp.mpf(1)
        for a in e.args:
            r *= ev(a, env)
        return r
    if isinstance(e, sp.Pow):
        b, x = ev(e.args[0], env), ev(e.args[1], env)
        return mp.power(b, x) if b >= 0 or mp.isint(x) else mp.nan
    if isinstance(e, sp.Integral):
        f, (v, lo, hi) = e.function, e.limits[0]
        a, b = ev(lo, env), ev(hi, env)
        g = lambda s: ev(f, {**env, v.name: s})  # noqa: E731
        pts = [a + (b - a) * i / 8 for i in range(9)]
        # split at the zeros of every |u| so that the quadrature sees no kink
        for u in [n.args[0] for n in f.atoms(sp.Abs)]:
            h = lambda s: ev(u, {**env, v.name: s})  # noqa: E731
            grid = [a + (b - a) * i / 400 for i in range(401)]
            for l, r in zip(grid, grid[1:]):
                if h(l) == 0:
                    pts.append(l)
                elif h(l) * h(r) < 0:
                    pts.append(mp.findroot(h, (l, r), solver="bisect"))
        # a square root of something that touches 0 (e.g. √(1-sin 2x)) has a corner there too
        for u in [n.args[0] for n in f.atoms(sp.Pow) if n.args[1] == sp.Rational(1, 2)]:
            h = lambda s: ev(u, {**env, v.name: s})  # noqa: E731
            grid = [a + (b - a) * i / 400 for i in range(401)]
            vals = [h(s) for s in grid]
            for i in range(1, 400):
                if vals[i] <= vals[i - 1] and vals[i] <= vals[i + 1] and abs(vals[i]) < 1e-3:
                    pts.append(mp.findroot(lambda s: mp.diff(h, s), grid[i]))
        if b < a:
            return -mp.quad(g, sorted(set(pts)))
        return mp.quad(g, sorted(set(pts)))
    if isinstance(e, sp.Derivative):
        f, (v, _) = e.expr, e.variable_count[0]
        return mp.diff(lambda s: ev(f, {**env, v.name: s}), env[v.name])
    if isinstance(e, InverseOf):
        f, v, lo, hi, arg = e.args
        target = ev(arg, env)
        a, b = ev(lo, env), ev(hi, env)
        g = lambda s: ev(f, {**env, v.name: s})  # noqa: E731
        up = g(b) > g(a)
        for _ in range(120):
            m = (a + b) / 2
            if (g(m) < target) == up:
                a = m
            else:
                b = m
        return (a + b) / 2
    funcs = {sp.sin: mp.sin, sp.cos: mp.cos, sp.tan: mp.tan, sp.exp: mp.exp, sp.Abs: abs}
    for k, fn in funcs.items():
        if isinstance(e, k):
            return fn(ev(e.args[0], env))
    if isinstance(e, sp.atan2):
        return mp.atan2(ev(e.args[0], env), ev(e.args[1], env))
    if isinstance(e, sp.sign):
        return mp.sign(ev(e.args[0], env))
    if isinstance(e, sp.log):
        u = ev(e.args[0], env)
        return mp.log(u) if u > 0 else mp.nan
    raise ValueError(f"unknown node {e!r}")


def close(a, b, tol=TOL) -> bool:
    return abs(a - b) <= tol * max(1, abs(a), abs(b))


def check(c: dict) -> str | None:
    kind = c["type"]
    if kind == "anti":
        x = NAMES[c["v"]]
        f, big = parse(c["f"]), parse(c["F"])
        d = sp.diff(big, x)
        for pt in c["points"]:
            env = {c["v"]: mp.mpf(pt)}
            if not close(ev(d, env), ev(f, env)):
                return f"derivative differs at {pt}"
    elif kind == "def":
        f = parse(c["f"])
        integral = sp.Integral(f, (NAMES[c["v"]], parse(c["a"]), parse(c["b"])))
        got, want = ev(integral, {}), ev(parse(c["value"]), {})
        if not close(got, want, mp.mpf("1e-8")):
            return f"integral {got} != {want}"
    elif kind == "val":
        got, want = ev(parse(c["expr"]), {}), ev(parse(c["value"]), {})
        if not close(got, want, mp.mpf("1e-8")):
            return f"value {got} != {want}"
    elif kind == "same":
        lhs, rhs = parse(c["lhs"]), parse(c["rhs"])
        for pt in c["points"]:
            env = {c["v"]: mp.mpf(pt)}
            if not close(ev(lhs, env), ev(rhs, env), mp.mpf("1e-8")):
                return f"sides differ at {pt}"
    elif kind == "riemann":
        s = parse(c["summand"])
        fn = sp.lambdify((NAMES["k"], NAMES["n"]), s, "math")

        def total(n: int) -> float:
            return sum(fn(k, n) for k in range(1, n + 1))

        n = 4000
        est = 2 * total(2 * n) - total(n)  # Richardson: the error is c/n + O(1/n²)
        if c["exp"]:
            est = mp.exp(est)
        want = ev(parse(c["value"]), {})
        if not close(mp.mpf(est), want, mp.mpf("1e-5")):
            return f"sum {est} != {want}"
    elif kind == "point_limit":
        e = parse(c["expr"])
        at = mp.mpf(c["at"])
        want = ev(parse(c["value"]), {})
        for side in (-1, 1):
            h = side * mp.mpf("1e-4")
            g = lambda s: ev(e, {c["v"]: at + s})  # noqa: E731
            est = 2 * g(h / 2) - g(h)
            if not close(est, want, mp.mpf("1e-6")):
                return f"limit {est} != {want}"
    elif kind == "quadrature":
        f = parse(c["f"])
        x = NAMES["x"]
        a, b, n = sp.Rational(c["a"]), sp.Rational(c["b"]), c["n"]
        h = (b - a) / n
        ys = [f.subs(x, a + i * h) for i in range(n + 1)]
        if c["simpson"]:
            w = [1 if i in (0, n) else (4 if i % 2 else 2) for i in range(n + 1)]
            approx = h / 3 * sum(wi * yi for wi, yi in zip(w, ys))
        else:
            w = [1 if i in (0, n) else 2 for i in range(n + 1)]
            approx = h / 2 * sum(wi * yi for wi, yi in zip(w, ys))
        got = sp.integrate(f, (x, a, b)) - approx if c["error"] else approx
        if sp.simplify(got - parse(c["value"])) != 0:
            return f"rule gives {got}, answer {c['value']}"
    elif kind == "ode":
        y = parse(c["solution"])
        x = NAMES["x"]
        eq = parse(c["equation"]).subs({NAMES["f"]: y, NAMES["p"]: sp.diff(y, x)})
        for pt in c["points"]:
            r = ev(eq, {"x": mp.mpf(pt)})
            if abs(r) > mp.mpf("1e-12") * max(1, abs(ev(y, {"x": mp.mpf(pt)}))):
                return f"residual {r} at {pt}"
        if not close(ev(y, {"x": ev(parse(c["x0"]), {})}), ev(parse(c["y0"]), {})):
            return "initial value"
    else:
        return f"unknown claim {kind}"
    return None


def taxonomy_examples() -> dict:
    tax = json.loads((ROOT / "taxonomy" / "taxonomy.json").read_text())
    return {(f["id"], v["id"]): v.get("example") for f in tax["families"] for v in f["variants"]}


def compare_example(engine: dict, ex: dict) -> str | None:
    """The engine's problem at the registry parameters is the registry example."""
    claims = engine["claims"]
    kind = ex["type"]

    def main_value():
        for c in claims:
            if c["type"] in ("def", "val", "riemann", "point_limit", "quadrature"):
                return ev(parse(c["value"]), {})
        return None

    if kind in ("definite", "value", "limit", "point_limit", "quadrature"):
        got = main_value()
        want = ev(parse(ex["value"]), {})
        if got is None or not close(got, want, mp.mpf("1e-8")):
            return f"value {got} != registry {want}"
        c = next((c for c in claims if c["type"] == "def"), None)
        if kind == "definite" and c is not None:
            for pt in (0.37, 0.61, 0.83):
                lo, hi = ev(parse(ex["lower"]), {}), ev(parse(ex["upper"]), {})
                s = lo + (hi - lo) * mp.mpf(pt)
                if not close(ev(parse(c["f"]), {"x": s}), ev(parse(ex["integrand"]), {"x": s})):
                    return "integrand differs from the registry"
    elif kind == "indefinite":
        c = next(c for c in claims if c["type"] == "anti")
        for pt in ex.get("samples", [0.4, 1.1, 2.7]):
            env = {"x": mp.mpf(pt)}
            if not close(ev(parse(c["f"]), env), ev(parse(ex["integrand"]), env)):
                return f"integrand differs at {pt}"
    elif kind in ("identity", "ode"):
        target = parse(ex["lhs"] if kind == "identity" else ex["solution"])
        mine = None
        for c in claims:
            if c["type"] == "anti":
                mine = parse(c["f"])
            elif c["type"] == "ode":
                mine = parse(c["solution"])
            elif c["type"] == "same" and mine is None:
                lhs = parse(c["lhs"])
                mine = lhs if not lhs.has(sp.Integral) else parse(c["rhs"])
        if mine is None:
            return "no comparable claim"
        sym = list(target.free_symbols)
        var = "x" if NAMES["x"] in target.free_symbols or not sym else sym[0].name
        for pt in ex.get("samples", [0.3, 0.9, 1.4]):
            env = {var: mp.mpf(pt), "x": mp.mpf(pt), "a": mp.mpf(pt)}
            if not close(ev(mine, env), ev(target, env), mp.mpf("1e-8")):
                return f"function differs at {pt}"
    return None


def check_claim(c):
    try:
        return check(c)
    except Exception as exc:  # noqa: BLE001
        return f"exception {exc}"


def check_example(pair):
    try:
        return compare_example(*pair)
    except Exception as exc:  # noqa: BLE001
        return f"exception {exc}"


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--every", type=int, default=1)
    ap.add_argument("--binary", default=str(ROOT / "target" / "release" / "integral-cli"))
    args = ap.parse_args()

    failures = 0
    out = subprocess.run([args.binary, "claims", "--every", str(args.every)], capture_output=True, text=True, check=True).stdout
    rows = [json.loads(line) for line in out.splitlines() if line.strip()]
    tasks = [(row, c) for row in rows for c in row["claims"]]
    claims = len(tasks)
    with multiprocessing.Pool() as pool:
        errors = pool.map(check_claim, [c for _, c in tasks], chunksize=8)
    for (row, c), err in zip(tasks, errors):
        if err:
            failures += 1
            print(f"FAIL {row['family']}/{row['variant']} {row['params']}: {c['type']}: {err}")
    print(f"claims checked: {claims} in {len(rows)} problems")

    examples = taxonomy_examples()
    out = subprocess.run([args.binary, "examples"], capture_output=True, text=True, check=True).stdout
    pairs = []
    for line in out.splitlines():
        e = json.loads(line)
        ex = examples.get((e["family"], e["variant"]))
        if "error" in e or ex is None:
            failures += 1
            print(f"FAIL example {e['family']}/{e['variant']}: {e.get('error', 'not in the registry')}")
            continue
        pairs.append((e, ex))
    compared = len(pairs)
    with multiprocessing.Pool() as pool:
        errors = pool.map(check_example, pairs, chunksize=4)
    for (e, _), err in zip(pairs, errors):
        if err:
            failures += 1
            print(f"FAIL example {e['family']}/{e['variant']}: {err}")
    print(f"registry examples compared: {compared}")
    print(f"FAILURES {failures}")
    return 1 if failures else 0


if __name__ == "__main__":
    sys.exit(main())
