#!/usr/bin/env python3
"""Check how every generated problem is written (statement, steps, answer).

The finite check and scripts/engine_audit.py verify the mathematics of the
claims. The steps are written text, so this script catches what they do not:

- TeX commands MathJax does not know (e.g. \\cosx);
- fractions that are not reduced (\\frac{2}{2}, \\frac{3}{1});
- a coefficient 1, an exponent 1 or a lone \\cdot left behind ("1x", "1(", "x^{1}", "=\\cdot");
- an empty coefficient or group ("(1+)I", "()", "{}");
- \\left and \\right around a formula that is one line high, a minus sign in a
  numerator;
- a step whose two sides are the same text ("A = A");
- doubled signs ("+ -", "- -");
- a derivation left out ("2I = \\cdots", "\\pm \\cdots");
- the names this project never uses (arc..., the reciprocal and hyperbolic
  trig functions);
- unbalanced $ in text and unbalanced braces or brackets in math.

The rules for formulas are applied to the math fields and to $...$ in text.

Usage: python3 scripts/lint_display.py [--binary target/release/integral-cli]
       python3 scripts/lint_display.py --self-test
"""
import argparse
import collections
import json
import math
import re
import subprocess
import sys

KNOWN = {
    "frac", "left", "right", "int", "log", "pi", "cos", "sin", "tan", "sqrt", "theta",
    "alpha", "beta", "le", "ge", "cdot", "cdots", "ldots", "quad", "to", "lim", "sum",
    "infty", "text", "begin", "end", "times", "iff", "pm", "prod",
}
BANNED = re.compile(r"\\(sec|csc|cot|sinh|cosh|tanh)\b|arc(sin|cos|tan)")
PATTERNS = {
    "coefficient 1 written": re.compile(
        r"(?<![\d.^_])1\s*(?:\\left)?(?:\(|\\\{)|(?<![\d.^_])1(?:\\(?:sin|cos|tan|log|pi|sqrt|int|frac|theta)(?![a-z])|x|t(?![a-z])|e\^)"
    ),
    # "\int^1" and "]^1" are bounds, not exponents
    "exponent 1 written": re.compile(r"(?:(?<![A-Za-z\\])[a-z]|\)|\\\}|\\pi)\s*\^\s*(?:\{1\}|1(?!\d))"),
    "lone \\cdot": re.compile(r"(^|[=({$])\s*\\cdot(?![a-z])"),
    "empty coefficient": re.compile(r"\(1\s*\+\s*(?:\\right)?\)|\{\}\\"),
    "empty group": re.compile(r"\\(?:sin|cos|tan|log)\s*\(\s*\)|\{\s*\}|(?<![A-Za-z'])(?:\\left)?\(\s*(?:\\right)?\)|\[\s*\]|\\\{\s*(?:\\right)?\\\}"),
    "doubled sign": re.compile(r"\+\s*-|-\s*-|\+\s*\+|-\s*\+"),
    "minus sign in a numerator": re.compile(r"\\frac\{\s*-"),
    # "= \cdots", "\cdots =", "\pm \cdots", "(\cdots)": a derivation left out
    "derivation left out (\\cdots)": re.compile(
        r"=\s*\\cdots(?![a-z])\s*(?:$|[-+=]|\\quad)|\\cdots\s*=|\\pm\s*\\cdots|\(\s*\\cdots\s*(?:\\right)?\)"
    ),
}
LEFT_RIGHT = re.compile(r"\\(left|right)(?![a-z])\s*(\\\{|\\\}|[()\[\]|.])")


def low_pairs(s):
    """The \\left ... \\right pairs around a formula one line high."""
    stack = []
    for m in LEFT_RIGHT.finditer(s):
        if m.group(1) == "left":
            stack.append((m.group(2), m.end()))
        elif stack:
            opener, start = stack.pop()
            inside = s[start : m.start()]
            high = re.search(r"\\(frac|dfrac|int|sum|begin)(?![a-z])", inside)
            # [F]_a^b keeps tall brackets; |-x| keeps the space of \left
            if not high and opener in ("(", "\\{", "|") and not (opener == "|" and inside.lstrip().startswith("-")):
                yield opener, inside


def brackets_balanced(s):
    if len(re.findall(r"\\left(?![a-z])", s)) != len(re.findall(r"\\right(?![a-z])", s)):
        return False
    s = re.sub(r"\\(?:left|right)\s*\.", "", s)
    stack = []
    for tok in re.findall(r"\\\{|\\\}|\\\\|[()\[\]]", s):
        if tok in ("(", "[", "\\{"):
            stack.append(tok)
        elif tok != "\\\\":
            if not stack or {")": "(", "]": "[", "\\}": "\\{"}[tok] != stack.pop():
                return False
    # an evaluation bar "F |_a^b" stands alone
    bars = len(re.findall(r"(?<!\\)\|(?!_)", s))
    return not stack and bars % 2 == 0


def formula_problems(s):
    """What is wrong with one piece of TeX."""
    for name, pattern in PATTERNS.items():
        if pattern.search(s):
            yield name
    if " = " in s:
        parts = s.split(" = ")
        if parts[0].strip() == parts[-1].strip():
            yield "both sides are the same"
    if not braces_balanced(s):
        yield "unbalanced braces"
    elif not brackets_balanced(s):
        yield "unbalanced brackets"
    if any(True for _ in low_pairs(s)):
        yield "\\left around a low formula"


def strings(row):
    yield "statement", row.get("statement") or "", False
    yield "display", row.get("display") or "", True
    yield "answer", row.get("answer") or "", True
    for i, s in enumerate(row.get("steps") or []):
        yield f"step {i + 1} text", s.get("text") or "", False
        yield f"step {i + 1} math", s.get("math") or "", True
    for j, alt in enumerate(row.get("alternatives") or []):
        for i, s in enumerate(alt):
            yield f"alt {j + 1}.{i + 1} text", s.get("text") or "", False
            yield f"alt {j + 1}.{i + 1} math", s.get("math") or "", True


def braces_balanced(s):
    depth = 0
    for i, ch in enumerate(s):
        if ch == "{" and (i == 0 or s[i - 1] != "\\"):
            depth += 1
        elif ch == "}" and (i == 0 or s[i - 1] != "\\"):
            depth -= 1
            if depth < 0:
                return False
    return depth == 0


def problems(row):
    for where, s, is_math in strings(row):
        if not s:
            continue
        for cmd in re.findall(r"\\([A-Za-z]+)", s):
            if cmd not in KNOWN:
                yield where, f"unknown TeX command \\{cmd}", s
        if BANNED.search(s):
            yield where, "banned function name", s
        for a, b in re.findall(r"\\frac\{(\d+)\}\{(\d+)\}", s):
            if b == "1" or math.gcd(int(a), int(b)) > 1:
                yield where, f"fraction not reduced: {a}/{b}", s
        if not is_math and s.count("$") % 2:
            yield where, "unbalanced $", s
        for formula in [s] if is_math else s.split("$")[1::2]:
            for name in formula_problems(formula):
                yield where, name, s


# every one of these must be flagged
BAD = [
    r"1x + 2", r"2 + 1(x + 1)", r"1\sin x", r"= 1\left(x\right)", r"1\{(x+1)x\}", r"x^{1}", r"(x + 1)^1",
    r"x + - 2", r"x - -2", r"x + + 2", r"--x", r"\sin()", r"\frac{}{2}", r"(1+)I", r"(x + 1", r"x + 1)",
    r"\{x", r"|x", r"\left(x", r"\frac{x}{2", r"\frac{-x}{x + 1}", r"\frac{2}{4}", r"\frac{3}{1}",
    r"\left(x + 1\right)", r"\left|x\right|", r"= \cdot x", r"2I = \cdots", r"\cosx", r"\sec x",
    r"\arctan x", r"A = A",
]
# and none of these
GOOD = [
    r"\int_0^1 x^{2}\,dx", r"\left[x^{2}\right]_{0}^{1}", r"\log\left|\frac{x + 1}{x + 2}\right|", r"11x + 21(x + 1)",
    r"\frac{1}{2} \{x + \log(x + 1)\}", r"|x - 1| + |x|", r"(x)' = 1", r"x^{n - 1}(x + 1)", r"x^{10}", r"\left|-x\right|",
    r"\frac{\pi}{2} \log 2",
]


def self_test():
    def found(math):
        return [what for _, what, _ in problems({"display": math})]

    bad = [f"not flagged: {s}" for s in BAD if not found(s)]
    bad += [f"flagged {found(s)}: {s}" for s in GOOD if found(s)]
    for line in bad:
        print("self-test:", line)
    print(f"self-test: {len(BAD)} bad and {len(GOOD)} good examples, {len(bad)} wrong")
    sys.exit(1 if bad else 0)


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--binary", default="target/release/integral-cli")
    ap.add_argument("--self-test", action="store_true")
    args = ap.parse_args()
    if args.self_test:
        self_test()
    out = subprocess.run([args.binary, "claims"], capture_output=True, text=True, check=True).stdout
    rows = [json.loads(line) for line in out.splitlines() if line.strip()]
    found = collections.defaultdict(list)
    for row in rows:
        for where, what, text in problems(row):
            found[(row["family"] + "/" + row["variant"], what)].append((row["params"], where, text))
    for (variant, what), items in sorted(found.items()):
        params, where, text = items[0]
        print(f"FAIL {variant}: {what} ({len(items)} problems), e.g. {params} {where}: {text[:200]}")
    print(f"problems checked: {len(rows)}")
    print(f"FAILURES {sum(len(v) for v in found.values())}")
    sys.exit(1 if found else 0)


if __name__ == "__main__":
    main()
