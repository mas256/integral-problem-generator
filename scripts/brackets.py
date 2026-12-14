"""Bracket conventions for displayed formulas.

Brackets that enclose other brackets change shape from the inside out:
( ) first, then { }, then [ ], as in \\{(2x+1)^{2}+1\\}. Brackets inside a
superscript or subscript are a separate level. Brackets are sized with
\\left/\\right only around tall content (fractions, sums, roots of fractions,
integrals); absolute values |...| and function arguments follow the same rule.
The same convention is used by the recurrence generator.
"""
import re

SHAPES = [("(", ")"), ("\\{", "\\}"), ("[", "]")]
TALL = ("\\frac", "\\dfrac", "\\sum", "\\prod", "\\int", "\\binom", "\\lim")
OPENERS = ["\\left(", "\\left\\{", "\\left[", "\\{", "(", "["]
CLOSERS = ["\\right)", "\\right\\}", "\\right]", "\\}", ")", "]"]


def _push(out, text):
    """Append text, keeping a control word such as \\sin apart from a letter."""
    if out and text[:1].isalpha() and re.search(r"\\[A-Za-z]+$", out[-1] if out else ""):
        out.append(" ")
    out.append(text)


def nest_tex(tex):
    """Rewrite brackets by nesting level; idempotent."""
    out, _, _ = _sequence(tex, 0, None)
    return out


def _sequence(s, i, until):
    out = []
    level = None
    while i < len(s):
        if until == "bracket" and any(s.startswith(c, i) for c in CLOSERS):
            closer = next(c for c in CLOSERS if s.startswith(c, i))
            return "".join(out), level, i + len(closer)
        if until == "brace" and s[i] == "}":
            return "".join(out), level, i + 1
        opener = next((o for o in OPENERS if s.startswith(o, i)), None)
        if opener:
            inner, inside, i = _sequence(s, i + len(opener), "bracket")
            own = 0 if inside is None else inside + 1
            o, c = SHAPES[own % len(SHAPES)]
            if any(t in inner for t in TALL):
                _push(out, f"\\left{o}{inner}\\right{c}")
            else:
                _push(out, f"{o}{inner}{c}")
            level = own if level is None else max(level, own)
            continue
        if s[i] == "{":
            script = i > 0 and s[i - 1] in "^_"
            inner, inside, i = _sequence(s, i + 1, "brace")
            out.append("{" + inner + "}")
            if not script and inside is not None:
                level = inside if level is None else max(level, inside)
            continue
        m = re.match(r"\\(?:[A-Za-z]+|.)", s[i:])
        token = m.group(0) if m else s[i]
        _push(out, token)
        i += len(token)
    return "".join(out), level, i


def nest_math(text):
    """Apply nest_tex to every $...$ formula of a text."""
    return re.sub(r"\$([^$]+)\$", lambda m: "$" + nest_tex(m.group(1)) + "$", text)


FUNCTION = re.compile(r"\\(sin|cos|tan|log|exp)(\^\{[^{}]*\})?\{\\left\(")
FUNCTION_NAMES = re.compile(r"\\(sin|cos|tan|log|exp)(?![A-Za-z])")
MONOMIAL = re.compile(r"(\d+ ?)?x(\^\{[^{}]*\})?|\d+|\\sqrt\{[^{}]*\}|\\frac\{[^{}]*\}\{[^{}]*\}|\\pi")


def _match(s, i, opener, closer):
    """Index just after `closer`, whose bracket matches an opener ending at i.

    `opener` and `closer` start with the bracket pair counted for nesting
    (\\left( and \\right), or \\left| and \\right|); `closer` may carry a suffix such as }.
    """
    left, right = ("\\left(", "\\right)") if "(" in opener else ("\\left|", "\\right|")
    depth = 1
    while i < len(s):
        if s.startswith(left, i):
            depth += 1
            i += len(left)
        elif s.startswith(right, i) or (right == "\\right|" and s.startswith(closer, i)):
            if depth == 1 and s.startswith(closer, i):
                return i + len(closer)
            depth -= 1
            i += len(right)
        else:
            i += 1
    raise ValueError(f"unbalanced {opener} in {s}")


def _simple_argument(arg):
    """An argument written without brackets: x, 2x, x^{2}, 2, \\sqrt{3}, \\frac{3}{2}, |x-1|."""
    for open_, close in (("\\lvert ", "\\rvert"), ("\\left\\lvert ", "\\right\\rvert")):
        if arg.startswith(open_) and arg.endswith(close) and arg.count("lvert") == 1:
            return True
    return bool(MONOMIAL.fullmatch(arg))


def plain_functions(tex):
    """Rewrite sympy's \\sin{\\left(x \\right)} as \\sin x, and keep brackets only
    around an argument that is not a single term: \\sin(2x+1), \\log(\\cos x)."""
    out = []
    i = 0
    while i < len(tex):
        if tex.startswith("\\left|{", i):
            end = _match(tex, i + len("\\left|{"), "\\left|", "}\\right|")
            inner = plain_functions(tex[i + len("\\left|{"):end - len("}\\right|")]).strip()
            # \lvert and \rvert, not |, so that a Markdown table keeps its cells.
            if any(t in inner for t in TALL):
                out.append(f"\\left\\lvert {inner}\\right\\rvert")
            else:
                out.append(f"\\lvert {inner}\\rvert")
            i = end
            continue
        m = FUNCTION.match(tex, i)
        if m:
            end = _match(tex, m.end(), "\\left(", "\\right)}")
            arg = plain_functions(tex[m.end():end - len("\\right)}")]).strip()
            head = "\\" + m.group(1) + (m.group(2) or "")
            if _simple_argument(arg):
                out.append(f"{head} {arg}")
            else:
                out.append(f"{head}\\left({arg}\\right)")
            i = end
            continue
        out.append(tex[i])
        i += 1
    return "".join(out)


if __name__ == "__main__":
    cases = {
        r"\left(\left(2 x + 1\right)^{5}+1\right)": r"\{(2 x + 1)^{5}+1\}",
        r"\left(\frac{(2n)!}{n!\,n^n}\right)^{\frac{1}{n}}": r"\left\{\frac{(2n)!}{n!\,n^n}\right\}^{\frac{1}{n}}",
        r"e^{\left(x+1\right)}\left(x\right)": r"e^{(x+1)}(x)",
    }
    for given, expected in cases.items():
        assert nest_tex(given) == expected, (nest_tex(given), expected)
        assert nest_tex(expected) == expected
    functions = {
        r"\sin{\left(x \right)}": r"\sin x",
        r"\sin^{2}{\left(2 x \right)}": r"\sin^{2} 2 x",
        r"\log{\left(2 \right)}": r"\log 2",
        r"\log{\left(\left|{x - 1}\right| \right)}": r"\log \lvert x - 1\rvert",
        r"\log{\left(\left|{\cos{\left(x \right)}}\right| \right)}": r"\log \lvert \cos x\rvert",
        r"\sin{\left(2 x + \frac{\pi}{3} \right)}": r"\sin\left(2 x + \frac{\pi}{3}\right)",
        r"\sin{\left(\log{\left(x \right)} \right)}": r"\sin(\log x)",
        r"\log{\left(\frac{3}{2} \right)}": r"\log \frac{3}{2}",
    }
    for given, expected in functions.items():
        assert nest_tex(plain_functions(given)) == expected, (nest_tex(plain_functions(given)), expected)
    print("ok")
