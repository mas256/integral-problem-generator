#!/usr/bin/env python3
"""Check the integral taxonomy and render docs/taxonomy.md.

The taxonomy (taxonomy/taxonomy.json) is the single source for families,
variants and levels. This script checks that:

- ids are unique, operations and patterns are registered;
- each variant's score falls in a level band, and every level 1-5 has
  variants. A route's score is the sum of its operation weights and the combo
  bonus of any operation used with another operation of weight >=
  combination.partner_min_weight. A route that misses a band's requirements
  (requires_key: an operation marked "key"; requires: one operation of every
  list) goes down to the first band whose requirements it meets. A variant is
  ranked by its lowest route, as in the engine;
- no integrand and no answer uses an inverse trig function (the check of an
  inverse-function example may, in "expression", which is not shown), and "arc"
  (arcsin, arctan, ...) appears nowhere in the rendered list, the README or
  the docs;
- a problem is only the integral: an example has no statement of its own,
  except in the family of inverse functions, where the statement defines f;
- trig functions are sin, cos and tan only: no example uses the names of their
  reciprocals or of the hyperbolic functions (those are written with e^x), and
  neither do the rendered list, the README or the docs;
- every checklist entry (common substitutions, by-parts choices, exam topics,
  textbook subsections) names registered variants, Lv6 areas (lv6:ID) or
  excluded topics (excluded:ID);
- no improper integral: bounds are finite and the integrand is finite at both
  ends (and, by the quadrature, inside);
- every example's stated answer is right: an antiderivative's derivative
  matches the integrand at sample points (so does the unsimplified
  raw_antiderivative, which may differ only by a constant), and definite integrals and
  values match by high-precision numerical integration.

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

ROOT = Path(__file__).resolve().parents[1]
SOURCE = ROOT / "taxonomy" / "taxonomy.json"
DOC = ROOT / "docs" / "taxonomy.md"
PROSE = [ROOT / "README.md", ROOT / "docs" / "difficulty.md", ROOT / "docs" / "engine-design.md"]
FORBIDDEN_WORDS = [
    # (?!_form): the id root_of_square/arc_form (the form used for arc lengths)
    (re.compile(r"arc(?!_form)", re.IGNORECASE), "the word 'arc' must not appear"),
    (re.compile(r"(?<![a-z])(sec|csc|cosec|cot|sinh|cosh|tanh)(?![a-z])|セカント|コセカント|コタンジェント", re.IGNORECASE),
     "use sin, cos and tan only, and write the hyperbolic functions with e^x"),
]
TOLERANCE = 1e-18


def load():
    return json.loads(SOURCE.read_text(encoding="utf-8"))


def level_of_route(route, data):
    """The band of the score, or the first band below whose requirements the
    route meets."""
    score = route_score(route, data)
    bands = data["level_bands"]
    ops = route["operations"]
    for i, band in enumerate(bands):
        if not band["min"] <= score <= band["max"]:
            continue
        for lower in reversed(bands[:i + 1]):
            has_key = not lower.get("requires_key") or any(data["operations"][op].get("key") for op in ops)
            if has_key and all(any(op in ops for op in group) for group in lower.get("requires", [])):
                return lower["level"]
    return None


def route_score(route, data):
    operations = data["operations"]
    ops = route["operations"]
    score = sum(operations[op]["weight"] for op in ops)
    partner = data["combination"]["partner_min_weight"]
    for op in set(ops):
        bonus = operations[op].get("combo_bonus", 0)
        if bonus and any(other != op and operations[other]["weight"] >= partner for other in ops):
            score += bonus
    return score


def rank_of(variant, data):
    """(score, level) of the lowest route: the main one or an alternative
    that every problem of the variant has. A route marked "brute" (it expands
    everything) does not count."""
    routes = [variant] + [a for a in variant.get("alternatives", []) if not a.get("brute") and "only" not in a]
    return min(((route_score(r, data), level_of_route(r, data)) for r in routes), key=lambda x: (x[0], x[1] or 0))


def score_of(variant, data):
    return rank_of(variant, data)[0]


def level_of(variant, data):
    return rank_of(variant, data)[1]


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
            if sum(a.get("first", False) and "only" not in a for a in routes[1:]) > 1:
                errors.append(f"{name}: two alternatives are shown first")
            if any(a.get("first") and a.get("brute") for a in routes[1:]):
                errors.append(f"{name}: a brute route is shown first")
            if unknown:
                errors.append(f"{name}: unknown operations {unknown}")
                continue
            lean = variant.get("lean", family["lean"])
            if lean not in data["lean_tiers"]:
                errors.append(f"{name}: unknown Lean tier {lean}")
            level = level_of(variant, data)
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
    expression_keys = ("integrand", "antiderivative", "raw_antiderivative", "value")

    def improper(integrand, lower, upper):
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

    errors = []
    for family in data["families"]:
        for variant in family["variants"]:
            name = f"{family['id']}/{variant['id']}"
            ex = variant.get("example")
            if ex is None:
                errors.append(f"{name}: no example")
                continue
            try:
                for key in expression_keys:
                    if key in ex and parse(ex[key]).has(*forbidden_functions):
                        errors.append(f"{name}: {key} uses a function other than sin, cos, tan (write 1/cos x, or e^x for the hyperbolic ones): {ex[key]}")
                    if key in ex and parse(ex[key]).has(*inverse_trig):
                        errors.append(f"{name}: {key} contains an inverse trig function: {ex[key]}")
                if ("statement" in ex or ex["type"] == "value") and family["id"] != "inverse_function_integral":
                    errors.append(f"{name}: the problem is only the integral; put guidance in the hint")
                if ex["type"] == "definite" and improper(parse(ex["integrand"]), parse(ex["lower"]), parse(ex["upper"])):
                    errors.append(f"{name}: improper integral of {ex['integrand']} on [{ex['lower']}, {ex['upper']}]")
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
                    # Split at interior kinks of |.| and zeros under √ so the quadrature stays accurate.
                    points = [a]
                    roots = [node for node in integrand.atoms(sp.Pow) if node.exp == sp.Rational(1, 2)]
                    if integrand.has(sp.Abs) or roots:
                        interval = sp.Interval(min(lower, upper), max(lower, upper))
                        kinks = set()
                        for node in list(integrand.atoms(sp.Abs)) + roots:
                            kinks |= set(sp.solveset(node.args[0], x, interval))
                        points += sorted((mpmath.mpf(evaluate(k)) for k in kinks), reverse=bool(a > b))
                    points.append(b)
                    numeric = mpmath.quad(f, points)
                    if not close(numeric, evaluate(value)):
                        errors.append(f"{name}: integral {mpmath.nstr(numeric, 20)} differs from {ex['value']}")
                elif ex["type"] == "value":
                    for node in parse(ex["expression"]).atoms(sp.Integral):
                        (var, lower, upper), = node.limits
                        if improper(node.function.subs(var, x), lower, upper):
                            errors.append(f"{name}: improper integral {node}")
                    numeric = evaluate(parse(ex["expression"]))
                    if not close(numeric, evaluate(parse(ex["value"]))):
                        errors.append(f"{name}: {ex['expression']} = {numeric} differs from {ex['value']}")
                else:
                    errors.append(f"{name}: unknown example type {ex['type']}")
            except Exception as exc:  # report and keep checking the rest
                errors.append(f"{name}: {type(exc).__name__}: {exc}")
    return errors


def alternative_text(route, variant, data):
    """The name of a solution that is not shown first, with its score."""
    name = variant.get("route", variant["label"]) if route is variant else route["label"]
    notes = [str(route_score(route, data))]
    if "only" in route:
        notes.append(route["only"] + ("は、これが主解法" if route.get("first") else "だけ"))
    if route.get("brute"):
        notes.append("展開し切る解法なので、難易度には数えない")
    return f"{name}（{'。'.join(notes)}）"


def example_tex(variant):
    ex = variant["example"]
    import sympy as sp

    x = sp.Symbol("x", real=True)
    names = {"x": x, "E": sp.E, "pi": sp.pi, "oo": sp.oo}

    def tex(text):
        return sp.latex(sp.sympify(text, locals=names), ln_notation=False)

    def integrand(text):
        expr = sp.sympify(text, locals=names)
        return f"\\left({tex(text)}\\right)" if isinstance(expr, sp.Add) else tex(text)

    if ex["type"] == "indefinite":
        final = f"$\\int {integrand(ex['integrand'])}\\,dx={tex(ex['antiderivative'])}+C$"
        if "raw_antiderivative" in ex:
            final += f"（途中式のまま ${tex(ex['raw_antiderivative'])}$ を最後に整理）"
        return final
    hint = f"（ヒント：{variant['hint']}）" if "hint" in variant else ""
    if ex["type"] == "definite":
        formula = f"$\\int_{{{tex(ex['lower'])}}}^{{{tex(ex['upper'])}}} {integrand(ex['integrand'])}\\,dx={tex(ex['value'])}$"
        return formula + hint
    if ex["type"] == "value":
        return f"{ex['statement']}、値は ${tex(ex['value'])}$"
    raise ValueError(ex["type"])


def render(data):
    operations = data["operations"]
    bands = data["level_bands"]
    rows = defaultdict(list)
    family_levels = defaultdict(set)
    for family in data["families"]:
        for variant in family["variants"]:
            score = score_of(variant, data)
            level = level_of(variant, data)
            family_levels[family["id"]].add(level)
            rows[level].append((family, variant, score))
    total = sum(len(f["variants"]) for f in data["families"])
    out = [
        "# 積分の問題：系統・細分類・難易度",
        "",
        "<!-- scripts/taxonomy.py が taxonomy/taxonomy.json から生成する。直接編集しない。 -->",
        "",
        f"規則版 `{data['rules_version']}`。{len(data['families'])}系統・{total}細分類（Lv1〜5）と、Lv6の固定問題で扱う{len(data['authored_level6'])}分野。",
        data["level_rule"],
        "決め方は [difficulty.md](difficulty.md) にあります。",
        "",
        f"- 範囲：{data['scope_rule']}",
        f"- 組み合わせ：{data['combination']['note']}",
        f"- Lv4の条件：{data['level4_rule']}",
        f"- Lv5の条件：{data['level5_rule']}",
        f"- 解法の選び方：{data['route_rule']}",
        f"- 答え：{data['answer_rule']}",
        f"- 逆三角関数：{data['inverse_trig_rule']}",
        f"- 広義積分：{data['improper_rule']}",
        f"- 誘導とヒント：{data['hint_rule']}",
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
            lean = "・".join(tiers)
            out.append(f"| {pattern} | `{family['id']}` {family['label']} | {len(family['variants'])} | {span} | {lean} | {family['chapter']} |")
    codes = dict(reversed(line.split(": ")[0].split(" ")) for line in (ROOT / "taxonomy/ids.txt").read_text().splitlines() if line and line[0] != "#")
    for band in bands:
        level = band["level"]
        out += ["", f"## Lv{level}（スコア {band['min']}〜{band['max']}）", "",
                "| 系統 | 細分類 | スコア | 主解法の操作 | 別解（スコア） | 例 |", "| --- | --- | ---: | --- | --- | --- |"]
        for family, variant, score in sorted(rows[level], key=lambda r: (list(data["patterns"]).index(r[0]["pattern"]), r[2])):
            others = variant.get("alternatives", [])
            main = next((a for a in others if a.get("first") and "only" not in a), variant)
            ops = "、".join(operations[op]["label"] for op in main["operations"])
            bonus = route_score(main, data) - sum(operations[op]["weight"] for op in main["operations"])
            if bonus:
                ops += f"（組み合わせ +{bonus}）"
            alternatives = "<br>".join(alternative_text(a, variant, data) for a in [variant] + others if a is not main)
            out.append(f"| {family['label']} | {codes[family['id'] + '/' + variant['id']]} `{family['id']}/{variant['id']}` {variant['label']} | {score} | {ops} | {alternatives} | {example_tex(variant)} |")
    out += ["", "## Lv6（固定問題で扱う分野）", "", "| ID | 分野 | 教科書（予定） | 生成しない理由 |", "| --- | --- | --- | --- |"]
    for item in data["authored_level6"]:
        out.append(f"| `{item['id']}` | {item['label']} | {item['chapter']} | {item['reason']} |")
    labels = {f"{f['id']}/{v['id']}": f"{f['label']}：{v['label']}" for f in data["families"] for v in f["variants"]}
    levels = {f"{f['id']}/{v['id']}": level_of(v, data) for f in data["families"] for v in f["variants"]}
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
            counts[level_of(variant, data)] += 1
    print(f"OK: {len(data['families'])} families, {sum(counts.values())} variants "
          + ", ".join(f"Lv{k}={counts[k]}" for k in sorted(counts)) + f", Lv6 areas={len(data['authored_level6'])}")


if __name__ == "__main__":
    main()
