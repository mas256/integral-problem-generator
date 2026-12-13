#!/usr/bin/env python3
"""Check the integral taxonomy and render docs/taxonomy.md.

The taxonomy (taxonomy/taxonomy.json) is the single source for families,
variants and levels. This script checks that:

- ids are unique, operations and patterns are registered;
- each variant's score (sum of operation weights + numeric cost) falls in
  a level band, and every level 1-5 has variants;
- every example's stated answer is right: an antiderivative's derivative
  matches the integrand at sample points, and definite integrals and
  values match by high-precision numerical integration.

Usage:
  python3 scripts/taxonomy.py            # check, then write docs/taxonomy.md
  python3 scripts/taxonomy.py --check    # check, and fail if docs/taxonomy.md is stale
  python3 scripts/taxonomy.py --no-math  # skip the example checks
"""
import argparse
from collections import Counter, defaultdict
import json
from pathlib import Path
import sys

ROOT = Path(__file__).resolve().parents[1]
SOURCE = ROOT / "taxonomy" / "taxonomy.json"
DOC = ROOT / "docs" / "taxonomy.md"
TOLERANCE = 1e-18


def load():
    return json.loads(SOURCE.read_text(encoding="utf-8"))


def level_of(score, bands):
    for band in bands:
        if band["min"] <= score <= band["max"]:
            return band["level"]
    return None


def score_of(variant, operations):
    return sum(operations[op]["weight"] for op in variant["operations"]) + variant["numeric"]


def structural_errors(data):
    errors = []
    operations = data["operations"]
    bands = data["level_bands"]
    family_ids = Counter(f["id"] for f in data["families"])
    for family_id, count in family_ids.items():
        if count > 1:
            errors.append(f"duplicate family id {family_id}")
    authored_ids = Counter(a["id"] for a in data["authored_level6"])
    for a_id, count in authored_ids.items():
        if count > 1 or a_id in family_ids:
            errors.append(f"duplicate authored id {a_id}")
    levels = Counter()
    for family in data["families"]:
        if family["pattern"] not in data["patterns"]:
            errors.append(f"{family['id']}: unknown pattern {family['pattern']}")
        variant_ids = Counter(v["id"] for v in family["variants"])
        for v_id, count in variant_ids.items():
            if count > 1:
                errors.append(f"{family['id']}: duplicate variant {v_id}")
        for variant in family["variants"]:
            name = f"{family['id']}/{variant['id']}"
            unknown = [op for op in variant["operations"] if op not in operations]
            if unknown:
                errors.append(f"{name}: unknown operations {unknown}")
                continue
            if not 0 <= variant["numeric"] <= 6:
                errors.append(f"{name}: numeric cost must be 0-6")
            lean = variant.get("lean", family["lean"])
            if lean not in data["lean_tiers"]:
                errors.append(f"{name}: unknown Lean tier {lean}")
            level = level_of(score_of(variant, operations), bands)
            if level is None:
                errors.append(f"{name}: score {score_of(variant, operations)} is outside Lv1-5; move it to authored_level6")
            else:
                levels[level] += 1
    for band in bands:
        if levels[band["level"]] == 0:
            errors.append(f"Lv{band['level']} has no variants")
    return errors


def example_errors(data):
    import mpmath
    import sympy as sp

    mpmath.mp.dps = 40
    x, t = sp.symbols("x t", real=True)
    names = {"x": x, "t": t, "E": sp.E, "pi": sp.pi, "oo": sp.oo}

    def parse(text):
        return sp.sympify(text, locals=names)

    def close(a, b):
        return abs(complex(a) - complex(b)) <= TOLERANCE * max(1.0, abs(complex(b)))

    def evaluate(expr):
        return sp.N(expr, 40)

    errors = []
    for family in data["families"]:
        for variant in family["variants"]:
            name = f"{family['id']}/{variant['id']}"
            ex = variant["example"]
            try:
                if ex["type"] == "indefinite":
                    f = sp.lambdify(x, parse(ex["integrand"]), "mpmath")
                    big_f = sp.lambdify(x, parse(ex["antiderivative"]), "mpmath")
                    for point in ex["samples"]:
                        derivative = mpmath.diff(big_f, mpmath.mpf(point))
                        if not close(derivative, f(mpmath.mpf(point))):
                            errors.append(f"{name}: F'({point})={derivative} differs from f({point})")
                elif ex["type"] == "definite":
                    integrand = parse(ex["integrand"])
                    lower, upper = parse(ex["lower"]), parse(ex["upper"])
                    value = parse(ex["value"])
                    if value is sp.oo:
                        result = sp.integrate(integrand, (x, lower, upper))
                        if result is not sp.oo:
                            errors.append(f"{name}: expected divergence, got {result}")
                        continue
                    f = sp.lambdify(x, integrand, "mpmath")
                    a, b = (mpmath.inf if e is sp.oo else mpmath.mpf(evaluate(e)) for e in (lower, upper))
                    # Split at interior kinks of |.| so the quadrature stays accurate.
                    points = [a]
                    if integrand.has(sp.Abs) and b != mpmath.inf:
                        interval = sp.Interval(min(lower, upper), max(lower, upper))
                        kinks = set()
                        for node in integrand.atoms(sp.Abs):
                            kinks |= set(sp.solveset(node.args[0], x, interval))
                        points += sorted((mpmath.mpf(evaluate(k)) for k in kinks), reverse=bool(a > b))
                    points.append(b)
                    numeric = mpmath.quad(f, points)
                    if not close(numeric, evaluate(value)):
                        errors.append(f"{name}: integral {mpmath.nstr(numeric, 20)} differs from {ex['value']}")
                elif ex["type"] == "value":
                    numeric = evaluate(parse(ex["expression"]))
                    if not close(numeric, evaluate(parse(ex["value"]))):
                        errors.append(f"{name}: {ex['expression']} = {numeric} differs from {ex['value']}")
                elif ex["type"] == "identity":
                    lhs, rhs = parse(ex["lhs"]), parse(ex["rhs"])
                    for point in ex["samples"]:
                        exact = sp.Rational(str(point))
                        left = evaluate(lhs.subs(x, exact).doit())
                        right = evaluate(rhs.subs(x, exact).doit())
                        if not close(left, right):
                            errors.append(f"{name}: at x={point}, {left} differs from {right}")
                else:
                    errors.append(f"{name}: unknown example type {ex['type']}")
            except Exception as exc:  # report and keep checking the rest
                errors.append(f"{name}: {type(exc).__name__}: {exc}")
    return errors


def example_tex(ex):
    import sympy as sp

    x = sp.Symbol("x", real=True)
    names = {"x": x, "E": sp.E, "pi": sp.pi, "oo": sp.oo}

    def tex(text):
        return sp.latex(sp.sympify(text, locals=names), ln_notation=False).replace(r"\operatorname{atan}", r"\arctan")

    def integrand(text):
        expr = sp.sympify(text, locals=names)
        return f"\\left({tex(text)}\\right)" if isinstance(expr, sp.Add) else tex(text)

    if ex["type"] == "indefinite":
        return f"$\\int {integrand(ex['integrand'])}\\,dx={tex(ex['antiderivative'])}+C$"
    if ex["type"] == "definite":
        value = "発散" if ex["value"] == "oo" else tex(ex["value"])
        return f"$\\int_{{{tex(ex['lower'])}}}^{{{tex(ex['upper'])}}} {integrand(ex['integrand'])}\\,dx={value}$" if value != "発散" \
            else f"$\\int_{{{tex(ex['lower'])}}}^{{{tex(ex['upper'])}}} {integrand(ex['integrand'])}\\,dx$ は発散"
    return ex["statement"] + (f"（答え ${tex(ex['value'])}$）" if ex["type"] == "value" else "")


def render(data):
    operations = data["operations"]
    bands = data["level_bands"]
    rows = defaultdict(list)
    family_levels = defaultdict(set)
    for family in data["families"]:
        for variant in family["variants"]:
            score = score_of(variant, operations)
            level = level_of(score, bands)
            family_levels[family["id"]].add(level)
            rows[level].append((family, variant, score))
    total = sum(len(f["variants"]) for f in data["families"])
    out = [
        "# 積分の問題：系統・細分類・難易度",
        "",
        "<!-- scripts/taxonomy.py が taxonomy/taxonomy.json から生成する。直接編集しない。 -->",
        "",
        f"規則版 `{data['rules_version']}`。{len(data['families'])}系統・{total}細分類（Lv1〜5）と、Lv6の固定問題で扱う{len(data['authored_level6'])}分野。",
        "スコアは細分類に登録した操作の重みの和に数値コストを足した値で、難易度の区間は漸化式の問題生成（規則版 education-2.0）と同じです。決め方は [difficulty.md](difficulty.md) にあります。",
        "",
        "## 難易度の区間",
        "",
        "| Lv | スコア | 目安 | 細分類数 |",
        "| --- | --- | --- | ---: |",
    ]
    for band in bands:
        out.append(f"| {band['level']} | {band['min']}〜{band['max']} | {band['summary']} | {len(rows[band['level']])} |")
    out += ["", "## 系統の一覧", "", "| 大分類 | 系統 | 細分類 | Lv | Lean | 教科書（予定） |", "| --- | --- | ---: | --- | --- | --- |"]
    for pattern_id, pattern in data["patterns"].items():
        for family in (f for f in data["families"] if f["pattern"] == pattern_id):
            levels = sorted(family_levels[family["id"]])
            span = f"{levels[0]}" if len(levels) == 1 else f"{levels[0]}〜{levels[-1]}"
            tiers = sorted({v.get("lean", family["lean"]) for v in family["variants"]})
            lean = "・".join(tiers) + ("（立式は対象外）" if family.get("setup_outside_lean") else "")
            out.append(f"| {pattern} | `{family['id']}` {family['label']} | {len(family['variants'])} | {span} | {lean} | {family['chapter']} |")
    for band in bands:
        level = band["level"]
        out += ["", f"## Lv{level}（スコア {band['min']}〜{band['max']}）", "",
                "| 系統 | 細分類 | スコア | 操作 | 例 |", "| --- | --- | ---: | --- | --- |"]
        for family, variant, score in sorted(rows[level], key=lambda r: (list(data["patterns"]).index(r[0]["pattern"]), r[2])):
            ops = "、".join(operations[op]["label"] for op in variant["operations"])
            if variant["numeric"]:
                ops += f"（数値 +{variant['numeric']}）"
            out.append(f"| {family['label']} | `{family['id']}/{variant['id']}` {variant['label']} | {score} | {ops} | {example_tex(variant['example'])} |")
    out += ["", "## Lv6（固定問題で扱う分野）", "", "| ID | 分野 | 教科書（予定） | 生成しない理由 |", "| --- | --- | --- | --- |"]
    for item in data["authored_level6"]:
        out.append(f"| `{item['id']}` | {item['label']} | {item['chapter']} | {item['reason']} |")
    out += ["", "## 操作の重み", "", "| ID | 操作 | 重み | 使う細分類 |", "| --- | --- | ---: | ---: |"]
    usage = Counter(op for f in data["families"] for v in f["variants"] for op in set(v["operations"]))
    for op_id, op in sorted(operations.items(), key=lambda kv: (kv[1]["weight"], kv[0])):
        out.append(f"| `{op_id}` | {op['label']} | {op['weight']} | {usage[op_id]} |")
    out += ["", "## Leanの検証区分", "", "| 区分 | 内容 |", "| --- | --- |"]
    for tier, text in data["lean_tiers"].items():
        out.append(f"| {tier} | {text} |")
    return "\n".join(out) + "\n"


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--check", action="store_true", help="fail if docs/taxonomy.md is out of date")
    parser.add_argument("--no-math", action="store_true", help="skip checking the example answers")
    args = parser.parse_args()
    data = load()
    errors = structural_errors(data)
    if not errors and not args.no_math:
        errors += example_errors(data)
    if errors:
        print("\n".join(errors), file=sys.stderr)
        sys.exit(1)
    text = render(data)
    if args.check:
        if not DOC.exists() or DOC.read_text(encoding="utf-8") != text:
            sys.exit("docs/taxonomy.md is stale: run python3 scripts/taxonomy.py")
    else:
        DOC.write_text(text, encoding="utf-8")
    counts = Counter()
    for family in data["families"]:
        for variant in family["variants"]:
            counts[level_of(score_of(variant, data["operations"]), data["level_bands"])] += 1
    print(f"OK: {len(data['families'])} families, {sum(counts.values())} variants "
          + ", ".join(f"Lv{k}={counts[k]}" for k in sorted(counts)) + f", Lv6 areas={len(data['authored_level6'])}")


if __name__ == "__main__":
    main()
