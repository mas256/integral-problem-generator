//! TeX documents (pLaTeX + dvipdfmx) in the format of the textbooks:
//! jsbook, A4, 11pt, two columns. The page, the command line and the problem
//! bank all use this module.
use crate::engine::{Generated, RouteOut};
use crate::model::Step;

const PREAMBLE: &str = r"% UTF-8 / pLaTeX + dvipdfmx
\documentclass[dvipdfmx,a4paper,11pt,fleqn,openany]{jsbook}
\usepackage{amsmath,amsthm,amssymb,amsfonts}
\everymath{\displaystyle}
\usepackage[paperwidth=210truemm,paperheight=297truemm,margin=20truemm]{geometry}
\usepackage{multicol,enumitem,quotchap}
\usepackage[table]{xcolor}
\usepackage{tcolorbox,graphicx}
\definecolor{shadecolor}{gray}{0.80}
\raggedcolumns
\setlength{\columnsep}{12pt}
\setlength{\columnseprule}{0.4pt}
\setlength{\parskip}{0pt}
\setlength{\emergencystretch}{1em}
\setlength{\mathindent}{1zw}
\setlist[enumerate,1]{label=(\arabic*),leftmargin=\leftmargini,parsep=3pt}
\newsavebox{\mathbox}
\newlength{\mathroom}
\newcommand{\fitmath}[1]{\setlength{\mathroom}{\linewidth}\addtolength{\mathroom}{-\mathindent}%
\sbox{\mathbox}{$\displaystyle #1$}%
\ifdim\wd\mathbox>\mathroom
\resizebox{\mathroom}{!}{\usebox{\mathbox}}%
\else\usebox{\mathbox}\fi}
\begin{document}
";

// ---------- labels written with Unicode characters ----------

fn superscript(c: char) -> Option<char> {
    const FROM: &str = "⁰¹²³⁴⁵⁶⁷⁸⁹⁺⁻ᵃᵇᵏᵐⁿᵗˣᵀ";
    const TO: &str = "0123456789+-abkmntxT";
    FROM.chars().position(|x| x == c).and_then(|i| TO.chars().nth(i))
}
fn subscript(c: char) -> Option<char> {
    const FROM: &str = "₀₁₂₃₄₅₆₇₈₉₊₋ₙₖₘ";
    const TO: &str = "0123456789+-nkm";
    FROM.chars().position(|x| x == c).and_then(|i| TO.chars().nth(i))
}
fn symbol(c: char) -> Option<&'static str> {
    Some(match c {
        '−' => "-",
        '±' => "\\pm ",
        '×' => "\\times ",
        '√' => "\\sqrt",
        '∫' => "\\int ",
        'Σ' => "\\sum ",
        'π' => "\\pi ",
        'θ' => "\\theta ",
        'α' => "\\alpha ",
        'β' => "\\beta ",
        '≤' => "\\le ",
        '≥' => "\\ge ",
        _ => return None,
    })
}
fn mathematical(c: char) -> bool {
    c.is_ascii() || superscript(c).is_some() || subscript(c).is_some() || symbol(c).is_some()
}

/// The end of the group that starts at `open` ("(" or "{").
fn closing(cs: &[char], open: usize) -> Option<usize> {
    let (a, b) = if cs[open] == '(' { ('(', ')') } else { ('{', '}') };
    let mut depth = 0;
    for (i, &c) in cs.iter().enumerate().skip(open) {
        if c == a {
            depth += 1;
        } else if c == b {
            depth -= 1;
            if depth == 0 {
                return Some(i);
            }
        }
    }
    None
}

/// A formula written with Unicode characters ("√(x²+1)", "eᵃˣ") as TeX.
fn formula(cs: &[char]) -> String {
    let mut out = String::new();
    let mut i = 0;
    while i < cs.len() {
        let c = cs[i];
        for (mark, map) in [("^", superscript as fn(char) -> Option<char>), ("_", subscript)] {
            let run: String = cs[i..].iter().map_while(|&c| map(c)).collect();
            if !run.is_empty() {
                i += run.chars().count();
                out += &format!("{mark}{{{run}}}");
            }
        }
        if i >= cs.len() || cs[i] != c {
            continue;
        }
        if c == '√' && i + 1 < cs.len() {
            let end = if cs[i + 1] == '(' { closing(cs, i + 1) } else { None };
            match end {
                Some(e) => {
                    out += &format!("\\sqrt{{{}}}", formula(&cs[i + 2..e]));
                    i = e + 1;
                }
                None => {
                    out += &format!("\\sqrt{{{}}}", cs[i + 1]);
                    i += 2;
                }
            }
        } else if let Some(s) = symbol(c) {
            out += s;
            i += 1;
        } else if c.is_ascii_alphabetic() {
            let word: String = cs[i..].iter().take_while(|c| c.is_ascii_alphabetic()).collect();
            match ["sin", "cos", "tan", "log"].iter().find(|f| word.starts_with(**f)) {
                Some(f) => {
                    out += &format!("\\{f}{}", if cs.get(i + 3).is_some_and(|&c| superscript(c).is_some()) { "" } else { " " });
                    i += 3;
                }
                None => {
                    out.push(c);
                    i += 1;
                }
            }
        } else {
            out.push(c);
            i += 1;
        }
    }
    out
}

/// A run without Japanese: a formula, or words such as "King property".
fn is_words(run: &str) -> bool {
    run.split(|c: char| !c.is_ascii_alphabetic()).any(|w| w.len() >= 4 && !["sin", "cos", "tan", "log"].iter().any(|f| w.starts_with(f)))
}

fn escape(text: &str) -> String {
    let mut out = String::new();
    for c in text.chars() {
        match c {
            '\\' => out += "\\textbackslash{}",
            '~' => out += "\\textasciitilde{}",
            '^' => out += "\\textasciicircum{}",
            '%' | '&' | '#' | '_' | '$' | '{' | '}' => {
                out.push('\\');
                out.push(c)
            }
            '→' => out += "$\\to$",
            c => out.push(c),
        }
    }
    out
}

/// A label of the registry: its formulas are set as mathematics.
pub fn label(text: &str) -> String {
    let cs: Vec<char> = text.chars().collect();
    let mut out = String::new();
    let mut i = 0;
    while i < cs.len() {
        let n = cs[i..].iter().take_while(|&&c| mathematical(c)).count();
        if n == 0 {
            out += &escape(&cs[i].to_string());
            i += 1;
            continue;
        }
        let run: String = cs[i..i + n].iter().collect();
        let body = run.trim();
        if body.is_empty() {
            out += &run;
        } else if is_words(body) {
            out += &escape(&run);
        } else {
            let lead = if run.starts_with(' ') { " " } else { "" };
            let tail = if run.ends_with(' ') { " " } else { "" };
            out += &format!("{lead}${}${tail}", formula(&body.chars().collect::<Vec<_>>()));
        }
        i += n;
    }
    out
}

// ---------- text and formulas of the solutions ----------

/// Text whose formulas are written as $…$ (statements and steps).
fn prose(text: &str) -> String {
    text.split('$').enumerate().map(|(i, part)| if i % 2 == 1 { format!("${part}$") } else { escape(part) }).collect()
}

/// Splits TeX at the separators that stand outside every group.
fn split_top<'a>(tex: &'a str, separators: &[&str]) -> Vec<(&'a str, &'a str)> {
    let (mut out, mut start, mut depth, mut i, mut sep) = (Vec::new(), 0, 0i32, 0, "");
    while i < tex.len() {
        let rest = &tex[i..];
        if depth == 0 {
            if let Some(s) = separators.iter().find(|s| rest.starts_with(**s)) {
                if !tex[start..i].trim().is_empty() || !sep.is_empty() {
                    out.push((sep, &tex[start..i]));
                }
                sep = &rest[..s.len()];
                i += s.len();
                start = i;
                continue;
            }
        }
        if rest.starts_with("\\left") && !rest.starts_with("\\leftarrow") || rest.starts_with("\\begin") {
            depth += 1;
        } else if rest.starts_with("\\right") && !rest.starts_with("\\rightarrow") || rest.starts_with("\\end{") {
            depth -= 1;
        }
        let c = rest.chars().next().unwrap();
        if c == '\\' {
            // a command or an escaped brace
            let n = rest[1..].chars().take_while(|c| c.is_ascii_alphabetic()).count().max(1);
            i += 1 + rest[1..].chars().take(n).map(char::len_utf8).sum::<usize>();
            continue;
        }
        match c {
            '{' => depth += 1,
            '}' => depth -= 1,
            _ => {}
        }
        i += c.len_utf8();
    }
    out.push((sep, &tex[start..]));
    out
}

/// A rough width of a formula, in characters. The longer part of a fraction counts.
fn width(tex: &str) -> usize {
    let cs: Vec<char> = tex.chars().collect();
    let mut n = 0;
    let mut i = 0;
    while i < cs.len() {
        match cs[i] {
            '\\' => {
                let word: String = cs[i + 1..].iter().take_while(|c| c.is_ascii_alphabetic()).collect();
                i += 1 + word.len().max(1);
                if word == "frac" && cs.get(i) == Some(&'{') {
                    if let Some(a) = closing(&cs, i) {
                        if cs.get(a + 1) == Some(&'{') {
                            if let Some(b) = closing(&cs, a + 1) {
                                let part = |x: &[char]| width(&x.iter().collect::<String>());
                                n += part(&cs[i + 1..a]).max(part(&cs[a + 2..b]));
                                i = b + 1;
                                continue;
                            }
                        }
                    }
                }
                n += match word.as_str() {
                    "sin" | "cos" | "tan" | "log" | "lim" => 3,
                    "quad" => 2,
                    "left" | "right" | "" | "text" => 0,
                    _ => 1,
                };
            }
            '{' | '}' | '^' | '_' | ' ' => i += 1,
            c => {
                n += if c.is_ascii() { 1 } else { 2 };
                i += 1;
            }
        }
    }
    n
}

/// Characters that fit in one line of a column.
const COLUMN: usize = 33;

/// A displayed formula. A chain a = b = c wider than the column gets one line
/// for each part; what is still too wide is scaled down by \fitmath.
fn display(tex: &str) -> String {
    let mut lines: Vec<String> = Vec::new();
    if width(tex) > COLUMN && !tex.contains("\\begin{") {
        for (_, part) in split_top(tex, &[",\\quad", "\\quad"]) {
            let parts = split_top(part, &["=", "\\le ", "\\ge "]);
            if width(part) <= COLUMN || parts.len() < 2 {
                lines.push(format!("&{}", part.trim()));
                continue;
            }
            // a short left side stays on the first line, and the signs are aligned
            let short = width(parts[0].1) <= 10;
            let indent = if short { "&" } else { "&\\quad " };
            let mut line = String::new();
            for (k, (sep, body)) in parts.iter().enumerate() {
                let next = format!("{sep}{body}");
                if k == 0 {
                    line = format!("{}{}", if short { "" } else { "&" }, next.trim());
                } else if k == 1 && short {
                    line += &format!("&{next}");
                } else if width(&line) + width(&next) <= COLUMN {
                    line += &next;
                } else {
                    lines.push(std::mem::take(&mut line));
                    line = format!("{indent}{}", next.trim());
                }
            }
            lines.push(line);
        }
    }
    if lines.is_empty() && width(tex) > COLUMN && !tex.contains("\\begin{") {
        lines.push(format!("&{tex}"));
    }
    // a sum of integrals that is still too wide continues on the next line
    let lines: Vec<String> = lines
        .into_iter()
        .flat_map(|l| {
            let parts = split_top(&l, &["+ \\int", "- \\int", "+ 2\\int"]);
            if width(&l) <= COLUMN + 4 || parts.len() < 2 {
                return vec![l];
            }
            parts.iter().enumerate().map(|(k, (sep, body))| if k == 0 { body.trim().to_string() } else { format!("&\\qquad {sep}{}", body.trim_end()) }).collect()
        })
        .collect();
    // and so does a long sum of other terms
    let lines: Vec<String> = lines
        .into_iter()
        .flat_map(|l| {
            let parts = split_top(&l, &[" + ", " - "]);
            if width(&l) <= COLUMN + 4 || parts.len() < 2 {
                return vec![l];
            }
            let mut out: Vec<String> = Vec::new();
            let mut line = String::new();
            for (sep, body) in parts {
                if !line.is_empty() && width(&line) + width(body) + 1 > COLUMN && body.trim() != "C" {
                    out.push(std::mem::replace(&mut line, format!("&\\qquad {}{body}", sep.trim_start())));
                } else {
                    line += &format!("{sep}{body}");
                }
            }
            out.push(line);
            out
        })
        .collect();
    if lines.len() < 2 {
        return format!("\\[\\fitmath{{{tex}}}\\]\n");
    }
    format!("\\[\\fitmath{{\\begin{{aligned}}{}\\end{{aligned}}}}\\]\n", lines.join("\\\\\n"))
}

/// Text and the formula that belongs to it. No paragraph ends between them:
/// TeX would add an empty line and could break the column there.
fn paragraph(text: &str, math: Option<&str>) -> String {
    prose(text) + if text.is_empty() { "" } else { "\n" } + &math.map(display).unwrap_or_default() + "\\par\n"
}

fn statement(p: &Generated) -> String {
    paragraph(&p.statement, p.display.as_deref())
}

fn steps(list: &[Step]) -> String {
    list.iter().map(|s| paragraph(&s.text, s.math.as_deref())).collect()
}

fn plan(r: &RouteOut) -> String {
    // the same operation twice in a row is written once with the count
    let mut parts: Vec<(&String, usize)> = Vec::new();
    for o in &r.operations {
        match parts.last_mut() {
            Some((last, n)) if *last == o => *n += 1,
            _ => parts.push((o, 1)),
        }
    }
    parts.iter().map(|(o, n)| label(o) + &if *n > 1 { format!("（${n}$回）") } else { String::new() }).collect::<Vec<_>>().join(" $\\to$ ")
}

fn solution(p: &Generated, section: &str) -> String {
    let routes: Vec<&RouteOut> = p.routes.iter().filter(|r| r.complete).collect();
    let mut out = String::new();
    let Some(best) = routes.first() else { return out };
    out += &format!("{section}{{方針}}\n{}\\par\n", plan(best));
    out += &format!("{section}{{解答}}\n\\nobreak\\medskip\\noindent\n{}", display(&p.answer));
    out += &format!("{section}{{解法：{}}}\n{}", label(&best.label), steps(&best.steps));
    for r in &routes[1..] {
        out += &format!("{section}{{別解：{}}}\n方針：{}\\par\n{}", label(&r.label), plan(r), steps(&r.steps));
    }
    out
}

const NOTE: &str = "以下、$\\log$ は自然対数、$C$ は積分定数を表す。\\par\n";

/// One problem, with its solution when `answers` is set.
pub fn document(p: &Generated, answers: bool) -> String {
    let mut out = format!("{PREAMBLE}\\chapter{{問題演習}}\n\\begin{{multicols*}}{{2}}\n{NOTE}\\section*{{問題 {}（Lv{}）}}\n{}\\end{{multicols*}}\n", p.id, p.level, statement(p));
    if answers {
        out += &format!("\\chapter{{方針・解答・解法}}\n\\begin{{multicols*}}{{2}}\n{}\\end{{multicols*}}\n", solution(p, "\\section*"));
    }
    out + "\\end{document}\n"
}

/// A collection in the given order: all problems first, then the solutions.
pub fn workbook(problems: &[Generated], answers: bool) -> String {
    let mut out = String::from(PREAMBLE);
    let part = |out: &mut String, title: &str, note: &str, body: &dyn Fn(&Generated) -> String| {
        *out += &format!("\\chapter{{{title}}}\n\\begin{{multicols*}}{{2}}\n{note}");
        let mut level = 0;
        for (i, p) in problems.iter().enumerate() {
            if p.level != level {
                level = p.level;
                *out += &format!("\\section*{{Lv{level}}}\n");
            }
            *out += &format!("\\subsection*{{問題 {}\\quad{{\\footnotesize\\mdseries {}}}}}\n{}", i + 1, p.id, body(p));
        }
        *out += "\\end{multicols*}\n";
    };
    part(&mut out, "問題演習", NOTE, &statement);
    if answers {
        part(&mut out, "方針・解答・解法", "", &|p| solution(p, "\\subsubsection*"));
    }
    out + "\\end{document}\n"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn labels_become_formulas() {
        assert_eq!(label("sin²x+cos²x=1 で書き換える"), "$\\sin^{2}x+\\cos^{2}x=1$ で書き換える");
        assert_eq!(label("t=x+√(x²+1) と置く"), "$t=x+\\sqrt{x^{2}+1}$ と置く");
        assert_eq!(label("eᵃˣ を掛けて"), "$e^{ax}$ を掛けて");
        assert_eq!(label("区間の反転（King property）"), "区間の反転（King property）");
        assert_eq!(label("tanⁿx（Tₙ+Tₙ₋₂）"), "$\\tan^{n}x$（$T_{n}+T_{n-2}$）");
        assert_eq!(label("√x sin√x"), "$\\sqrt{x} \\sin \\sqrt{x}$");
    }

    #[test]
    fn every_label_can_be_set_by_platex() {
        // nothing outside JIS X 0208 and ASCII may be left
        let tax = crate::taxonomy::get();
        let mut all: Vec<String> = tax.operations.values().map(|o| o.label.clone()).collect();
        for f in &tax.families {
            for v in &f.variants {
                all.push(v.label.clone());
                all.extend(v.alternatives.iter().map(|a| a.label.clone()));
            }
        }
        for l in all {
            let t = label(&l);
            assert!(!t.chars().any(|c| superscript(c).is_some() || subscript(c).is_some() || symbol(c).is_some()), "{t}");
            assert_eq!(t.matches('$').count() % 2, 0, "{t}");
            for part in t.split('\\').skip(1) {
                let command: String = part.chars().take_while(|c| c.is_ascii_alphabetic()).collect();
                let known = ["", "sin", "cos", "tan", "log", "sqrt", "int", "sum", "pm", "times", "pi", "theta", "alpha", "beta", "le", "ge", "to"];
                assert!(known.contains(&command.as_str()), "{t}");
            }
        }
    }

    #[test]
    fn splits_only_outside_groups() {
        let parts = split_top("I = \\int_{x=0}^{1} f = \\left(a=b\\right)", &["="]);
        assert_eq!(parts.len(), 3);
    }
}
