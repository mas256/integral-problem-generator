#!/usr/bin/env python3
"""Check how every generated problem is written (statement, steps, answer).

The finite check and scripts/engine_audit.py verify the mathematics of the
claims. The steps are written text, so this script catches what they do not:

- TeX commands MathJax does not know (e.g. \\cosx);
- fractions that are not reduced (\\frac{2}{2}, \\frac{3}{1});
- a coefficient 1 or a lone \\cdot left in front of something ("1\\left(", "=\\cdot");
- an empty coefficient ("(1+)I", "\\left(\\right)");
- a step whose two sides are the same text ("A = A");
- doubled signs ("+ -", "- -");
- a derivation left out ("2I = \\cdots", "\\pm \\cdots");
- the names this project never uses (arc..., the reciprocal and hyperbolic
  trig functions);
- unbalanced $ in text and unbalanced braces in math.

Usage: python3 scripts/lint_display.py [--binary target/release/integral-cli]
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
    "coefficient 1 before a bracket": re.compile(r"(?<![\d.}^_])1\\left[(\[]"),
    "lone \\cdot": re.compile(r"(^|[=({$])\s*\\cdot(?![a-z])"),
    "empty coefficient": re.compile(r"\(1\+\)|\\left\(1\+\\right\)|\\left\(\\right\)|\{\}\\"),
    "doubled sign": re.compile(r"\+\s*-|-\s+-|\+\s*\+"),
    # "= \cdots", "\cdots =", "\pm \cdots", "\left(\cdots\right)": a derivation left out
    "derivation left out (\\cdots)": re.compile(r"=\s*\\cdots(?![a-z])\s*(?:$|[-+=]|\\quad)|\\cdots\s*=|\\pm\s*\\cdots|\\left\(\s*\\cdots\s*\\right\)"),
}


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
        for name, pattern in PATTERNS.items():
            if pattern.search(s):
                yield where, name, s
        if is_math:
            if " = " in s:
                parts = s.split(" = ")
                if parts[0].strip() == parts[-1].strip():
                    yield where, "both sides are the same", s
            if not braces_balanced(s):
                yield where, "unbalanced braces", s
        elif s.count("$") % 2:
            yield where, "unbalanced $", s


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--binary", default="target/release/integral-cli")
    args = ap.parse_args()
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
