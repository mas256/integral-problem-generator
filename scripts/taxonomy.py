#!/usr/bin/env python3
"""Check the integral taxonomy and render docs/taxonomy.md.

The taxonomy (taxonomy/taxonomy.json) is the single source for families,
variants and levels. This script checks that:

- ids are unique, operations and patterns are registered;
- each variant's score falls in a level band, and every level 1-5 has
  variants. A route's score is the sum of its operation weights, its numeric
  cost, and the combo bonus of any operation used with another operation of
  weight >= combination.partner_min_weight. The main route must score lowest;
  alternatives (別解) are shown but never lower the level;
- inverse trig functions appear in an integrand only as f^{-1}(x) alone, and
  never in an answer;
- the word "arc" (arcsin, arctan, ...) appears nowhere in the rendered list,
  the README or the docs; an inverse function in an integrand is introduced
  in the statement as f^{-1}(x);
- trig functions are sin, cos and tan only: no example uses the names of their
  reciprocals or of the hyperbolic functions (those are written with e^x), and
  neither do the rendered list, the README or the docs;
- every checklist entry (common substitutions, by-parts choices, exam topics,
  textbook subsections) names registered variants, Lv6 areas (lv6:ID) or
  excluded topics (excluded:ID);
- formulas follow one bracket convention: brackets around brackets change
  from ( ) to { } to [ ], and are sized only around tall content (see
  scripts/brackets.py); a function's argument is bracketed only when it is
  not a single term (sin x, log 2, log|x−1|, but sin(2x+1));
- no improper integral: bounds are finite and the integrand is finite at both
  ends (and, by the quadrature, inside);
- every example's stated answer is right: an antiderivative's derivative
  matches the integrand at sample points (so does the unsimplified
  raw_antiderivative, which may differ only by a constant), and definite integrals and
  values match by high-precision numerical integration; limits of integrals,
  quadrature sums (trapezoid, Simpson) and solutions of differential
  equations are checked the same way.

Usage:
  python3 scripts/taxonomy.py            # check, then write docs/taxonomy.md
  python3 scripts/taxonomy.py --check    # check, and fail if docs/taxonomy.md is stale
  python3 scripts/taxonomy.py --no-math  # skip the example checks
"""
import argparse
from collections import Counter, defaultdict
import json
import re
from pathlib import Path
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent))
from brackets import nest_math, nest_tex, plain_functions  # noqa: E402

ROOT = Path(__file__).resolve().parents[1]
SOURCE = ROOT / "taxonomy" / "taxonomy.json"
DOC = ROOT / "docs" / "taxonomy.md"
PROSE = [ROOT / "README.md", ROOT / "docs" / "difficulty.md"]
FORBIDDEN_WORDS = [
    (re.compile(r"arc", re.IGNORECASE), "the word 'arc' must not appear"),
    (re.compile(r"(?<![a-z])(sec|csc|cosec|cot|sinh|cosh|tanh)(?![a-z])|セカント|コセカント|コタンジェント", re.IGNORECASE),
     "use sin, cos and tan only, and write the hyperbolic functions with e^x"),
]
POINT_LIMIT_STEP = "1/10**8"
POINT_LIMIT_TOLERANCE = 1e-6
LIMIT_TERMS = 4000
LIMIT_TOLERANCE = 1e-3
TOLERANCE = 1e-18


def load():
    return json.loads(SOURCE.read_text(encoding="utf-8"))


def level_of(score, bands):
    for band in bands:
        if band["min"] <= score <= band["max"]:
            return band["level"]
    return None


def route_score(route, data):
    operations = data["operations"]
    ops = route["operations"]
    score = sum(operations[op]["weight"] for op in ops) + route["numeric"]
    partner = data["combination"]["partner_min_weight"]
    for op in set(ops):
        bonus = operations[op].get("combo_bonus", 0)
        if bonus and any(other != op and operations[other]["weight"] >= partner for other in ops):
            score += bonus
    return score


def score_of(variant, data):
    return route_score(variant, data)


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
            routes = [variant] + variant.get("alternatives", [])
            unknown = [op for r in routes for op in r["operations"] if op not in operations]
            if unknown:
                errors.append(f"{name}: unknown operations {unknown}")
                continue
            for key, text in variant.get("example", {}).items():
                if isinstance(text, str) and "$" in text and nest_math(text) != text:
                    errors.append(f"{name}: brackets in example {key} should read {nest_math(text)}")
            if any(not 0 <= r["numeric"] <= 6 for r in routes):
                errors.append(f"{name}: numeric cost must be 0-6")
            for alt in variant.get("alternatives", []):
                if route_score(alt, data) < route_score(variant, data):
                    errors.append(f"{name}: alternative '{alt['label']}' scores lower than the main route; make it the main route")
            lean = variant.get("lean", family["lean"])
            if lean not in data["lean_tiers"]:
                errors.append(f"{name}: unknown Lean tier {lean}")
            level = level_of(score_of(variant, data), bands)
            if level is None:
                errors.append(f"{name}: score {score_of(variant, data)} is outside Lv1-5; move it to authored_level6")
            else:
                levels[level] += 1
    for band in bands:
        if levels[band["level"]] == 0:
            errors.append(f"Lv{band['level']} has no variants")
    registered = ({f"{f['id']}/{v['id']}" for f in data["families"] for v in f["variants"]}
                  | {f"lv6:{a['id']}" for a in data["authored_level6"]}
                  | {f"excluded:{e['id']}" for e in data["excluded"]})
    for group, entries in data["checklists"].items():
        for entry in entries:
            missing = [v for v in entry["variants"] if v not in registered]
            if missing or not entry["variants"]:
                errors.append(f"checklist {group}/{entry['label']}: unknown or no variants {missing}")
    for item in data["excluded"]:
        if item["id"] in family_ids:
            errors.append(f"excluded {item['id']} is also a family")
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

    inverse_trig = (sp.atan, sp.asin, sp.acos)
    forbidden_functions = (sp.sec, sp.csc, sp.cot, sp.acot, sp.asec, sp.acsc,
                           sp.sinh, sp.cosh, sp.tanh, sp.coth, sp.asinh, sp.acosh, sp.atanh)
    f_, fp_ = sp.symbols("f fp")
    expression_keys = ("integrand", "antiderivative", "raw_antiderivative", "value", "expression", "lhs", "rhs", "summand", "solution", "equation")

    def integrals(ex):
        """(integrand, lower, upper) of every integral in an example; bounds are None if indefinite."""
        if ex["type"] == "indefinite":
            yield parse(ex["integrand"]), None, None
        elif ex["type"] in ("definite", "quadrature"):
            yield parse(ex["integrand"]), parse(ex["lower"]), parse(ex["upper"])
        for key in ("expression", "lhs", "rhs"):
            if key in ex:
                for node in parse(ex[key]).atoms(sp.Integral):
                    (var, lower, upper), = node.limits
                    yield node.function.subs(var, x), lower, upper

    def improper(integrand, lower, upper):
        if lower is None or (lower.free_symbols | upper.free_symbols):
            return False
        if not (lower.is_finite and upper.is_finite):
            return True
        f = sp.lambdify(x, integrand, "mpmath")
        for end in (lower, upper):
            try:
                value = f(mpmath.mpf(evaluate(end)))
            except (ZeroDivisionError, ValueError):
                return True
            if not mpmath.isfinite(value) or abs(mpmath.im(value)) > TOLERANCE:
                return True
        return False

    def inverse_trig_alone(expr):
        """f^{-1}(x) alone, its argument at most linear in x."""
        return isinstance(expr, inverse_trig) and sp.Poly(expr.args[0], x).degree() <= 1

    errors = []
    for family in data["families"]:
        for variant in family["variants"]:
            name = f"{family['id']}/{variant['id']}"
            ex = variant["example"]
            try:
                for key in expression_keys:
                    if key in ex and sp.sympify(ex[key], locals={**names, "f": f_, "fp": fp_}).has(*forbidden_functions):
                        errors.append(f"{name}: {key} uses a function other than sin, cos, tan (write 1/cos x, or e^x for the hyperbolic ones): {ex[key]}")
                for integrand, lower, upper in integrals(ex):
                    if integrand.has(*inverse_trig) and not inverse_trig_alone(integrand):
                        errors.append(f"{name}: an inverse trig function in the integrand must stand alone, got {integrand}")
                    if improper(integrand, lower, upper):
                        errors.append(f"{name}: improper integral of {integrand} on [{lower}, {upper}]")
                if any(i.has(*inverse_trig) for i, _, _ in integrals(ex)) and "の逆関数を $f^{-1}(x)$ とする" not in ex.get("statement", ""):
                    errors.append(f"{name}: introduce the inverse function as f^{{-1}}(x) in the statement")
                for key in ("antiderivative", "raw_antiderivative", "value", "rhs"):
                    if key in ex and key != "rhs" and parse(ex[key]).has(*inverse_trig):
                        errors.append(f"{name}: the answer {ex[key]} contains an inverse trig function")
                if ex["type"] == "indefinite":
                    f = sp.lambdify(x, parse(ex["integrand"]), "mpmath")
                    for key in ("raw_antiderivative", "antiderivative"):
                        if key not in ex:
                            continue
                        big_f = sp.lambdify(x, parse(ex[key]), "mpmath")
                        for point in ex["samples"]:
                            derivative = mpmath.diff(big_f, mpmath.mpf(point))
                            if not close(derivative, f(mpmath.mpf(point))):
                                errors.append(f"{name}: {key}'({point})={derivative} differs from f({point})")
                elif ex["type"] == "definite":
                    integrand = parse(ex["integrand"])
                    lower, upper = parse(ex["lower"]), parse(ex["upper"])
                    value = parse(ex["value"])
                    f = sp.lambdify(x, integrand, "mpmath")
                    a, b = (mpmath.mpf(evaluate(e)) for e in (lower, upper))
                    # Split at interior kinks of |.| so the quadrature stays accurate.
                    points = [a]
                    if integrand.has(sp.Abs):
                        interval = sp.Interval(min(lower, upper), max(lower, upper))
                        kinks = set()
                        for node in integrand.atoms(sp.Abs):
                            kinks |= set(sp.solveset(node.args[0], x, interval))
                        points += sorted((mpmath.mpf(evaluate(k)) for k in kinks), reverse=bool(a > b))
                    points.append(b)
                    numeric = mpmath.quad(f, points)
                    if not close(numeric, evaluate(value)):
                        errors.append(f"{name}: integral {mpmath.nstr(numeric, 20)} differs from {ex['value']}")
                elif ex["type"] == "limit":
                    n_, k_ = sp.symbols("n k", positive=True, integer=True)
                    term = sp.lambdify((k_, n_), sp.sympify(ex["summand"], locals={**names, "n": n_, "k": k_}), "mpmath")
                    total = mpmath.fsum(term(mpmath.mpf(k), mpmath.mpf(LIMIT_TERMS)) for k in range(1, LIMIT_TERMS + 1))
                    if ex.get("outer") == "exp":
                        total = mpmath.exp(total)
                    target = evaluate(parse(ex["value"]))
                    if abs(total - target) > LIMIT_TOLERANCE * max(1, abs(target)):
                        errors.append(f"{name}: the sum at n={LIMIT_TERMS} is {mpmath.nstr(total, 10)}, far from {ex['value']}")
                elif ex["type"] == "value":
                    expression = parse(ex["expression"])
                    if expression.has(sp.Abs):
                        expression = expression.doit()  # quadrature loses digits at |.| kinks
                    numeric = evaluate(expression)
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
                elif ex["type"] == "point_limit":
                    expression, at = parse(ex["expression"]), parse(ex["at"])
                    target = evaluate(parse(ex["value"]))
                    for side in (1, -1):
                        near = evaluate(expression.subs(x, at + side * sp.sympify(POINT_LIMIT_STEP)).doit())
                        if abs(complex(near) - complex(target)) > POINT_LIMIT_TOLERANCE * max(1, abs(complex(target))):
                            errors.append(f"{name}: near x={ex['at']} the expression is {near}, far from {ex['value']}")
                elif ex["type"] == "quadrature":
                    integrand = parse(ex["integrand"])
                    lower, upper, n = parse(ex["lower"]), parse(ex["upper"]), ex["n"]
                    h = (upper - lower) / n
                    ys = [integrand.subs(x, lower + i * h) for i in range(n + 1)]
                    if ex["rule"] == "trapezoid":
                        approx = h / 2 * (ys[0] + 2 * sum(ys[1:-1]) + ys[-1])
                    elif ex["rule"] == "simpson" and n % 2 == 0:
                        approx = h / 3 * (ys[0] + ys[-1] + sum((4 if i % 2 else 2) * ys[i] for i in range(1, n)))
                    else:
                        raise ValueError(f"unknown rule {ex['rule']} with n={n}")
                    exact = mpmath.quad(sp.lambdify(x, integrand, "mpmath"), [evaluate(lower), evaluate(upper)])
                    stated = evaluate(parse(ex["value"]))
                    if not close(exact - evaluate(approx) if ex.get("error") else evaluate(approx), stated):
                        errors.append(f"{name}: the {ex['rule']} sum is {sp.nsimplify(approx)}, which does not give {ex['value']}")
                    if ex.get("exact") and not close(exact, evaluate(approx)):
                        errors.append(f"{name}: the {ex['rule']} sum {approx} is not exact (integral {mpmath.nstr(exact, 20)})")
                elif ex["type"] == "ode":
                    solution = parse(ex["solution"])
                    equation = sp.sympify(ex["equation"], locals={**names, "f": f_, "fp": fp_})
                    residual = equation.subs({fp_: sp.diff(solution, x), f_: solution})
                    for point in ex["samples"]:
                        value = evaluate(residual.subs(x, sp.Rational(str(point))))
                        if not close(value, 0):
                            errors.append(f"{name}: the equation is off by {value} at x={point}")
                    x0, y0 = (parse(v) for v in ex["initial"])
                    if not close(evaluate(solution.subs(x, x0)), evaluate(y0)):
                        errors.append(f"{name}: f({ex['initial'][0]}) is not {ex['initial'][1]}")
                else:
                    errors.append(f"{name}: unknown example type {ex['type']}")
            except Exception as exc:  # report and keep checking the rest
                errors.append(f"{name}: {type(exc).__name__}: {exc}")
    return errors


def example_tex(variant):
    ex = variant["example"]
    import sympy as sp

    x = sp.Symbol("x", real=True)
    names = {"x": x, "E": sp.E, "pi": sp.pi, "oo": sp.oo}

    def tex(text):
        printed = (sp.latex(sp.sympify(text, locals=names), ln_notation=False)
                   .replace(r"\operatorname{atan}", r"\arctan").replace(r"\operatorname{asin}", r"\arcsin"))
        return nest_tex(plain_functions(printed))

    def integrand(text):
        expr = sp.sympify(text, locals=names)
        return nest_tex(f"\\left({tex(text)}\\right)") if isinstance(expr, sp.Add) else tex(text)

    if ex["type"] == "indefinite":
        final = f"$\\int {integrand(ex['integrand'])}\\,dx={tex(ex['antiderivative'])}+C$"
        if "raw_antiderivative" in ex:
            final += f"（途中式のまま ${tex(ex['raw_antiderivative'])}$ を最後に整理）"
        return final
    hint = f"（誘導：{variant['statement_hint']}）" if "statement_hint" in variant else ""
    if ex["type"] == "definite":
        formula = f"$\\int_{{{tex(ex['lower'])}}}^{{{tex(ex['upper'])}}} {integrand(ex['integrand'])}\\,dx={tex(ex['value'])}$"
        return (f"{ex['statement']}（{formula}）" if "statement" in ex else formula) + hint
    if ex["type"] == "limit":
        return f"{ex['statement'][:-1]}={tex(ex['value'])}$" + hint
    if ex["type"] == "ode":
        return f"{ex['statement']}（答え $f(x)={tex(ex['solution'])}$）" + hint
    if ex["type"] in ("value", "point_limit", "quadrature"):
        return f"{ex['statement']}（答え ${tex(ex['value'])}$）" + hint
    return ex["statement"] + hint


def render(data):
    operations = data["operations"]
    bands = data["level_bands"]
    rows = defaultdict(list)
    family_levels = defaultdict(set)
    for family in data["families"]:
        for variant in family["variants"]:
            score = score_of(variant, data)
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
        "スコアは主解法に登録した操作の重みの和に、数値コストと組み合わせの加点を足した値です。難易度の区間は漸化式の問題生成（規則版 education-2.0）と同じです。決め方は [difficulty.md](difficulty.md) にあります。",
        "",
        f"- 組み合わせ：{data['combination']['note']}",
        f"- 逆三角関数：{data['inverse_trig_rule']}",
        f"- 広義積分：{data['improper_rule']}",
        f"- 誘導：{data['hint_rule']}",
        f"- 三角関数：{data['trig_rule']}",
        f"- 書き方：{data['description_rule']}",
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
                "| 系統 | 細分類 | スコア | 主解法の操作 | 別解（スコア） | 例 |", "| --- | --- | ---: | --- | --- | --- |"]
        for family, variant, score in sorted(rows[level], key=lambda r: (list(data["patterns"]).index(r[0]["pattern"]), r[2])):
            ops = "、".join(operations[op]["label"] for op in variant["operations"])
            if variant["numeric"]:
                ops += f"（数値 +{variant['numeric']}）"
            bonus = score - sum(operations[op]["weight"] for op in variant["operations"]) - variant["numeric"]
            if bonus:
                ops += f"（組み合わせ +{bonus}）"
            alternatives = "<br>".join(f"{a['label']}（{route_score(a, data)}）" for a in variant.get("alternatives", []))
            out.append(f"| {family['label']} | `{family['id']}/{variant['id']}` {variant['label']} | {score} | {ops} | {alternatives} | {example_tex(variant)} |")
    out += ["", "## Lv6（固定問題で扱う分野）", "", "| ID | 分野 | 教科書（予定） | 生成しない理由 |", "| --- | --- | --- | --- |"]
    for item in data["authored_level6"]:
        out.append(f"| `{item['id']}` | {item['label']} | {item['chapter']} | {item['reason']} |")
    labels = {f"{f['id']}/{v['id']}": f"{f['label']}：{v['label']}" for f in data["families"] for v in f["variants"]}
    levels = {f"{f['id']}/{v['id']}": level_of(score_of(v, data), bands) for f in data["families"] for v in f["variants"]}
    for item in data["authored_level6"]:
        labels[f"lv6:{item['id']}"], levels[f"lv6:{item['id']}"] = f"Lv6：{item['label']}", 6
    for item in data["excluded"]:
        labels[f"excluded:{item['id']}"], levels[f"excluded:{item['id']}"] = f"扱わない：{item['label']}", "—"
    titles = {"substitutions": "よくある置換", "by_parts": "部分積分の f' の選び方", "exam_topics": "よくある出題",
              "textbook": "教科書の小節との対応"}
    out += ["", "## 網羅の確認", "",
            "よくある置換・部分積分・出題と、教科書（微積分の体系的解説）の第4〜12章の小節を、どの細分類が扱うかの対応です。"
            "生成しないものは Lv6 の固定問題か、扱わない範囲に対応させます。検査で、全ての項目に登録済みの対応先があることを確かめます。"]
    for group, entries in data["checklists"].items():
        out += ["", f"### {titles[group]}", "", "| 項目 | 細分類（Lv） |", "| --- | --- |"]
        for entry in entries:
            out.append(f"| {entry['label']} | " + "<br>".join(f"`{v}` {labels[v]}（{levels[v]}）" for v in entry["variants"]) + " |")
    out += ["", "## 扱わない範囲", "", "| ID | 内容 | 理由 |", "| --- | --- | --- |"]
    for item in data["excluded"]:
        out.append(f"| `{item['id']}` | {item['label']} | {item['reason']} |")
    out += ["", "## 操作の重み", "", "| ID | 操作 | 重み | 組み合わせの加点 | 主解法で使う細分類 |", "| --- | --- | ---: | ---: | ---: |"]
    usage = Counter(op for f in data["families"] for v in f["variants"] for op in set(v["operations"]))
    for op_id, op in sorted(operations.items(), key=lambda kv: (kv[1]["weight"], kv[0])):
        out.append(f"| `{op_id}` | {op['label']} | {op['weight']} | {op.get('combo_bonus', '')} | {usage[op_id]} |")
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
    for path, content in [(DOC, text)] + [(p, p.read_text(encoding="utf-8")) for p in PROSE]:
        for number, line in enumerate(content.splitlines(), 1):
            for pattern, message in FORBIDDEN_WORDS:
                if pattern.search(line):
                    errors.append(f"{path.relative_to(ROOT)}:{number}: {message}: {line.strip()[:80]}")
    if errors:
        print("\n".join(errors), file=sys.stderr)
        sys.exit(1)
    if args.check:
        if not DOC.exists() or DOC.read_text(encoding="utf-8") != text:
            sys.exit("docs/taxonomy.md is stale: run python3 scripts/taxonomy.py")
    else:
        DOC.write_text(text, encoding="utf-8")
    counts = Counter()
    for family in data["families"]:
        for variant in family["variants"]:
            counts[level_of(score_of(variant, data), data["level_bands"])] += 1
    print(f"OK: {len(data['families'])} families, {sum(counts.values())} variants "
          + ", ".join(f"Lv{k}={counts[k]}" for k in sorted(counts)) + f", Lv6 areas={len(data['authored_level6'])}")


if __name__ == "__main__":
    main()
