#!/usr/bin/env python3
"""Writes src/families/kinds/composed.txt: integrals built backwards from an
integral g(t) dt, a substitution t = phi(x) and a disguise that hides phi'.

A row below is (phi, g, f, F): the integrand f = g(phi) phi' as the statement
writes it and the answer F, all in the syntax of src/parse.rs. The steps are
made from the row; the engine checks every problem, scripts/check_steps.py
every equality of its steps.

  compose.py               write composed.txt
  compose.py --check       fail if composed.txt is out of date
  compose.py --duplicates  compare the integrands with all other problems of
                           the release integral-cli (up to a factor and x + c)
"""
import argparse, json, math, pathlib, re, subprocess, sys
import sympy as sp

ROOT = pathlib.Path(__file__).resolve().parent.parent
OUT = ROOT / "src/families/kinds/composed.txt"
x, t = sp.symbols("x t", real=True)

# phi'(x), as it is shown
DPHI = {
    "2*x+2/x": "2-2/x^2",
    "2*x-2/x": "2+2/x^2",
    "cos(x)": "-sin(x)",
    "cos(x)/x": "-(x*sin(x)+cos(x))/x^2",
    "exp(x)": "exp(x)",
    "exp(x) + log(x)": "exp(x) + 1/x",
    "exp(x)*cos(x)": "exp(x)*(cos(x)-sin(x))",
    "exp(x)*sin(x)": "exp(x)*(sin(x)+cos(x))",
    "exp(x)/x": "(x-1)*exp(x)/x^2",
    "log(x) + cos(x)": "-sin(x) + 1/x",
    "log(x) + sin(x)": "cos(x) + 1/x",
    "log(x) + tan(x)": "tan(x)^2 + 1 + 1/x",
    "log(x)/x": "(1-log(x))/x^2",
    "sin(x)": "cos(x)",
    "sin(x) + cos(x)": "-sin(x) + cos(x)",
    "sin(x) + exp(-x)": "cos(x) - exp(-x)",
    "sin(x)+cos(x)": "cos(x)-sin(x)",
    "sin(x)/x": "(x*cos(x)-sin(x))/x^2",
    "tan(x)": "1+tan(x)^2",
    "x + 1/x": "1 - 1/x^2",
    "x + exp(-x)": "1 - exp(-x)",
    "x + log(x)": "1 + 1/x",
    "x + tan(x)": "tan(x)^2 + 2",
    "x - 1/x": "1 + x^(-2)",
    "x*exp(-x)": "(1-x)*exp(-x)",
    "x*exp(x)": "(x+1)*exp(x)",
    "x*log(x)": "log(x)+1",
    "x+1/x": "1-1/x^2",
    "x-1/x": "1+1/x^2",
    "x/cos(x)": "(x*sin(x)+cos(x))/cos(x)^2",
    "x/sin(x)": "(sin(x)-x*cos(x))/sin(x)^2",
    "x^2*exp(x)": "(x^2+2*x)*exp(x)",
    "x^2*log(x)": "x*(2*log(x)+1)",
}

# (family/variant of taxonomy.json, kind of steps, further step, rows)
KINDS = [
    ("one_variable_trig/tan_poly_direct", "tan_poly", "", [
        ("tan(x)", "t/(t^2 + 4)", "(tan(x)^3 + tan(x))/(tan(x)^2 + 4)", "log(tan(x)^2 + 4)/2"),
        ("tan(x)", "t/(t^2 + 2)^2", "(tan(x)^3 + tan(x))/(tan(x)^2 + 2)^2", "-1/(2*(tan(x)^2+2))"),
        ("tan(x)", "t/(t^2 - 1)", "(tan(x)^3 + tan(x))/(tan(x)^2 - 1)", "log(abs(tan(x)^2-1))/2"),
    ]),
    ("one_variable_trig/tan_poly_divide", "tan_poly", "decompose", [
        ("tan(x)", "(t - 1)/t^2", "(tan(x)^3 - tan(x)^2 + tan(x) - 1)/tan(x)^2", "log(abs(tan(x))) + 1/tan(x)"),
        ("tan(x)", "(t + 1)/(t + 2)", "(tan(x)^3 + tan(x)^2 + tan(x) + 1)/(tan(x) + 2)", "tan(x)-log(abs(tan(x)+2))"),
        ("tan(x)", "(t + 1)/(t - 1)", "(tan(x)^3 + tan(x)^2 + tan(x) + 1)/(tan(x) - 1)", "2*log(abs(tan(x) - 1)) + tan(x)"),
    ]),
    ("one_variable_trig/tan_poly_partial", "tan_poly", "decompose", [
        ("tan(x)", "(t + 2)/(t*(t + 1))", "(tan(x)^3 + 2*tan(x)^2 + tan(x) + 2)/(tan(x)*(tan(x) + 1))", "log(tan(x)^2/abs(1+tan(x)))"),
        ("tan(x)", "(t^2 - 2)/(t^2 - 1)", "(tan(x)^4 - tan(x)^2 - 2)/(tan(x)^2 - 1)", "log(abs((tan(x) + 1)/(tan(x) - 1)))/2 + tan(x)"),
    ]),
    ("one_variable_trig/tan_homog_direct", "tan_homog", "", [
        ("tan(x)", "1/(t + 2)", "1/(cos(x)*(sin(x) + 2*cos(x)))", "log(abs(tan(x) + 2))"),
    ]),
    ("one_variable_trig/tan_homog_divide", "tan_homog", "decompose", [
        ("tan(x)", "t/(t - 1)", "sin(x)/(cos(x)^2*(sin(x) - cos(x)))", "log(abs(tan(x) - 1)) + tan(x)"),
        ("tan(x)", "t/(t + 1)", "sin(x)/(cos(x)^2*(sin(x) + cos(x)))", "tan(x)-log(abs(tan(x)+1))"),
    ]),
    ("one_variable_trig/tan_homog_repeated", "tan_homog", "decompose", [
        ("tan(x)", "t/(t + 2)^2", "sin(x)/(cos(x)*(sin(x) + 2*cos(x))^2)", "log(abs(tan(x) + 2)) + 2/(tan(x) + 2)"),
    ]),
    ("one_variable_trig/tan_homog_divide_partial", "tan_homog", "decompose", [
        ("tan(x)", "t^2/(t^2 - 4)", "sin(x)^2/(cos(x)^2*(sin(x)^2 - 4*cos(x)^2))", "log(abs((tan(x) - 2)/(tan(x) + 2))) + tan(x)"),
        ("tan(x)", "t^2/(t^2 - 1)", "sin(x)^2/(cos(x)^2*(sin(x)^2 - cos(x)^2))", "log(abs((tan(x) - 1)/(tan(x) + 1)))/2 + tan(x)"),
    ]),
    ("one_variable_trig/tan_homog_partial", "tan_homog", "decompose", [
        ("tan(x)", "1/(t*(t + 2))", "1/(sin(x)*(sin(x) + 2*cos(x)))", "log(abs(tan(x)/(tan(x) + 2)))/2"),
        ("tan(x)", "1/(t^2 - 4)", "1/(sin(x)^2 - 4*cos(x)^2)", "log(abs((tan(x) - 2)/(tan(x) + 2)))/4"),
    ]),
    ("one_variable_trig/tan_double_partial", "tan_double", "decompose", [
        ("tan(x)", "1/((t+1)*(t+3))", "1/(2+cos(2*x)+2*sin(2*x))", "log(abs((tan(x)+1)/(tan(x)+3)))/2"),
        ("tan(x)", "1/(2*(t+1)*(t+2))", "1/(3+cos(2*x)+3*sin(2*x))", "log(abs((tan(x)+1)/(tan(x)+2)))/2"),
        ("tan(x)", "1/((t-1)*(t+3))", "1/(sin(2*x)-2*cos(2*x)-1)", "log(abs((tan(x)-1)/(tan(x)+3)))/4"),
    ]),
    ("one_variable_trig/tan_over_cos", "tan_over", "decompose", [
        ("cos(x)", "-1/(t*(t + 1))", "tan(x)/(cos(x) + 1)", "log(abs((1+cos(x))/cos(x)))"),
        ("cos(x)", "-1/(t*(t^2 + 2))", "tan(x)/(cos(x)^2 + 2)", "log((cos(x)^2+2)/cos(x)^2)/4"),
        ("cos(x)", "-1/(t*(t + 2))", "tan(x)/(cos(x) + 2)", "log(abs((2+cos(x))/cos(x)))/2"),
    ]),
    ("one_variable_trig/tan_over_sin", "tan_over", "decompose", [
        ("sin(x)", "t/((-t^2 + 1)*(t^2 + 2))", "tan(x)/(sin(x)^2 + 2)", "log((sin(x)^2 + 2)/cos(x)^2)/6"),
        ("sin(x)", "t/((-t^2 + 1)*(t + 1))", "tan(x)/(sin(x) + 1)", "log((1+sin(x))/(1-sin(x)))/4+1/(2*(1+sin(x)))"),
    ]),
    ("one_variable_trig/sum_double_divide", "sum_double", "decompose", [
        ("sin(x) + cos(x)", "t/(t - 1)", "cos(2*x)/((sin(x) + cos(x) - 1))", "sin(x)+cos(x)+log(abs(sin(x)+cos(x)-1))"),
        ("sin(x) + cos(x)", "t/(t + 2)", "cos(2*x)/((sin(x) + cos(x) + 2))", "sin(x)+cos(x)-2*log(sin(x)+cos(x)+2)"),
    ]),
    ("one_variable_trig/sum_double_partial", "sum_double", "decompose", [
        ("sin(x) + cos(x)", "t/(t + 1)^2", "cos(2*x)/((sin(x) + cos(x) + 1)^2)", "log(abs(sin(x) + cos(x) + 1)) + 1/(sin(x) + cos(x) + 1)"),
        ("sin(x) + cos(x)", "t/((t + 1)*(t + 2))", "cos(2*x)/((sin(x) + cos(x) + 1)*(sin(x) + cos(x) + 2))", "2*log(sin(x) + cos(x) + 2) - log(abs(sin(x) + cos(x) + 1))"),
    ]),
    ("one_variable_trig/sin_double_divide", "sin_double", "decompose", [
        ("cos(x)", "-2*t/(t + 1)", "sin(2*x)/(cos(x) + 1)", "2*log(cos(x) + 1) - 2*cos(x)"),
        ("cos(x)", "-2*t/(t + 2)", "sin(2*x)/(cos(x) + 2)", "4*log(cos(x) + 2) - 2*cos(x)"),
    ]),
    ("one_variable_trig/sin_double_partial", "sin_double", "decompose", [
        ("sin(x)", "2*t/(t + 1)^2", "sin(2*x)/(sin(x) + 1)^2", "2*log(sin(x) + 1) + 2/(sin(x) + 1)"),
        ("cos(x)", "-2*t/((t + 1)*(t + 2))", "sin(2*x)/((cos(x) + 1)*(cos(x) + 2))", "2*log(cos(x) + 1) - 4*log(cos(x) + 2)"),
    ]),
    ("one_variable_trig/triple_angle", "triple", "decompose", [
        ("sin(x)", "(-4*t^2 + 1)/t", "cos(3*x)/sin(x)", "log(abs(sin(x))) - 2*sin(x)^2"),
        ("sin(x)", "(-4*t^2 + 1)/t^2", "cos(3*x)/sin(x)^2", "-1/sin(x)-4*sin(x)"),
        ("sin(x)", "(-4*t^2 + 1)/(t + 1)", "cos(3*x)/(sin(x) + 1)", "4*sin(x)-2*sin(x)^2-3*log(1+sin(x))"),
        ("sin(x)", "(-4*t^2 + 1)/(t + 2)", "cos(3*x)/(sin(x) + 2)", "8*sin(x)-2*sin(x)^2-15*log(2+sin(x))"),
    ]),
    ("one_variable_trig/half_angle_partial", "half_angle", "", [
        ("2/((t + 1)*(t + 3))", "1/(2*sin(x) + cos(x) + 2)", "log(abs((tan(x/2) + 1)/(tan(x/2) + 3)))"),
        ("-2/((t - 3)*(t + 1))", "1/(sin(x) + 2*cos(x) + 1)", "log(abs((tan(x/2) + 1)/(tan(x/2) - 3)))/2"),
        ("-1/((t - 2)*(2*t + 1))", "1/(3*sin(x) + 4*cos(x))", "log(abs((2*tan(x/2) + 1)/(tan(x/2) - 2)))/5"),
        ("-2/((t - 3)*(3*t + 1))", "1/(4*sin(x) + 3*cos(x))", "log(abs((3*tan(x/2) + 1)/(tan(x/2) - 3)))/5"),
    ]),
    ("exp_form/poly_divide", "exp_poly", "decompose", [
        ("exp(x)", "(t + 1)/(t + 2)", "(exp(2*x)+exp(x))/((exp(x)+2))", "exp(x) - log(exp(x) + 2)"),
        ("exp(x)", "(t^2 + 1)/(t + 1)", "(exp(3*x)+exp(x))/((exp(x)+1))", "exp(2*x)/2 - exp(x) + 2*log(exp(x) + 1)"),
        ("exp(x)", "(t + 2)/(t + 1)", "(exp(2*x)+2*exp(x))/((exp(x)+1))", "exp(x) + log(exp(x) + 1)"),
        ("exp(x)", "(t + 1)/(t - 1)", "(exp(2*x)+exp(x))/((exp(x)-1))", "exp(x) + 2*log(abs(exp(x) - 1))"),
    ]),
    ("exp_form/balance_direct", "exp_balance", "", [
        ("exp(x)", "(t + 1)^(-2)", "1/(exp(x)+2+exp(-x))", "-1/(exp(x) + 1)"),
        ("exp(x)", "(t - 1)^(-2)", "1/(exp(x)-2+exp(-x))", "-1/(exp(x) - 1)"),
    ]),
    ("exp_form/balance_partial", "exp_balance", "decompose", [
        ("exp(x)", "1/((t + 1)*(t + 2))", "1/(exp(x)+3+2*exp(-x))", "log((exp(x) + 1)/(exp(x) + 2))"),
        ("exp(x)", "1/(t^2 - 1)", "1/(exp(x)-exp(-x))", "log(abs((exp(x)-1)/(exp(x)+1)))/2"),
        ("exp(x)", "1/((t - 1)*(t + 2))", "1/(exp(x)+1-2*exp(-x))", "log(abs((exp(x)-1)/(exp(x)+2)))/3"),
        ("exp(x)", "1/((t + 1)*(t + 3))", "1/(exp(x)+4+3*exp(-x))", "log((exp(x) + 1)/(exp(x) + 3))/2"),
    ]),
    ("reciprocal_form/factored_direct", "reciprocal", "", [
        ("x - 1/x", "t/(t^2 + 2)^2", "(x^5 - x)/(x^4 + 1)^2", "-x^2/(2*(x^4+1))"),
        ("x + 1/x", "t/(t^2 + 1)", "(x^4 - 1)/(x*(x^4 + 3*x^2 + 1))", "log((x^4 + 3*x^2 + 1)/x^2)/2"),
        ("x + 1/x", "t/(t^2 + 2)", "(x^4 - 1)/(x*(x^4 + 4*x^2 + 1))", "log((x^4 + 4*x^2 + 1)/x^2)/2"),
        ("x - 1/x", "(t + 2)^(-2)", "(x^2 + 1)/(x^2 + 2*x - 1)^2", "-x/(x^2 + 2*x - 1)"),
    ]),
    ("reciprocal_form/factored_divide", "reciprocal", "decompose", [
        ("x + 1/x", "t/(t + 1)", "(x^4 - 1)/(x^2*(x^2 + x + 1))", "x + log(abs(x/(x^2 + x + 1))) + 1/x"),
        ("x - 1/x", "t/(t - 1)", "(x^4 - 1)/(x^2*(x^2 - x - 1))", "x+log(abs((x^2-x-1)/x))-1/x"),
    ]),
    ("reciprocal_form/factored_repeated", "reciprocal", "decompose", [
        ("x - 1/x", "t/(t + 1)^2", "(x^4 - 1)/(x*(x^2 + x - 1)^2)", "x/(x^2 + x - 1) + log(abs((x^2 + x - 1)/x))"),
    ]),
    ("reciprocal_form/factored_partial", "reciprocal", "decompose", [
        ("x + 1/x", "1/(t*(t^2 + 1))", "(x^3 - x)/((x^2 + 1)*(x^4 + 3*x^2 + 1))", "log(x^2 + 1) - log(x^4 + 3*x^2 + 1)/2"),
        ("x + 1/x", "1/(t*(t^2 + 2))", "(x^3 - x)/((x^2 + 1)*(x^4 + 4*x^2 + 1))", "log(x^2 + 1)/2 - log(x^4 + 4*x^2 + 1)/4"),
    ]),
    ("reciprocal_form/expanded_square", "reciprocal_x", "", [
        ("x-1/x", "1/(t+1)^2", "(x^2+1)/(x^4+2*x^3-x^2-2*x+1)", "-x/(x^2+x-1)"),
    ]),
    ("reciprocal_form/expanded_partial", "reciprocal_x", "decompose", [
        ("x+1/x", "1/((t+1)*(t+3))", "(x^2-1)/(x^4+4*x^3+5*x^2+4*x+1)", "log(abs((x^2+x+1)/(x^2+3*x+1)))/2"),
        ("x-1/x", "1/((t+1)*(t+3))", "(x^2+1)/(x^4+4*x^3+x^2-4*x+1)", "log(abs((x^2+x-1)/(x^2+3*x-1)))/2"),
    ]),
    ("hidden_rule_substitution/product_direct", "product", "", [
        ("x*exp(x)", "1/(t - 1)", "(x+1)/(x-exp(-x))", "log(abs(x*exp(x) - 1))"),
        ("x^2*exp(x)", "1/(t + 1)", "(x^2+2*x)/(x^2+exp(-x))", "log(x^2*exp(x) + 1)"),
        ("exp(x)*sin(x)", "1/(t+1)", "(sin(x)+cos(x))/(sin(x)+exp(-x))", "log(abs(exp(x)*sin(x)+1))"),
    ]),
    ("hidden_rule_substitution/product_partial", "product", "decompose", [
        ("x*log(x)", "1/(t*(t + 1))", "(log(x)+1)/(x*log(x)*(x*log(x) + 1))", "log(abs(x*log(x)/(x*log(x) + 1)))"),
        ("x*exp(x)", "1/(t*(t^2 + 1))", "(x+1)/(x*(x^2*exp(2*x) + 1))", "log(x^2*exp(2*x)/(x^2*exp(2*x) + 1))/2"),
        ("x^2*log(x)", "1/(t*(t - 1))", "(2*log(x)+1)/(x*log(x)*(x^2*log(x) - 1))", "log(abs((x^2*log(x) - 1)/(x^2*log(x))))"),
        ("x^2*exp(x)", "1/(t*(t + 2))", "(x+2)/(x*(x^2*exp(x) + 2))", "log(x^2*exp(x)/(x^2*exp(x) + 2))/2"),
        ("exp(x)*sin(x)", "1/(t*(t + 3))", "(sin(x)+cos(x))/(sin(x)*(exp(x)*sin(x) + 3))", "log(abs(exp(x)*sin(x)/(exp(x)*sin(x)+3)))/3"),
        ("x*exp(x)", "1/(t*(t - 2))", "(x+1)/(x*(x*exp(x) - 2))", "log(abs((x*exp(x)-2)*pow(x*exp(x),-1)))/2"),
        ("exp(x)*cos(x)", "1/(t*(t+1))", "(cos(x)-sin(x))/(cos(x)*(exp(x)*cos(x)+1))", "log(abs(exp(x)*cos(x)/(exp(x)*cos(x)+1)))"),
    ]),
    ("hidden_rule_substitution/quotient_direct", "quotient", "", [
        ("x/cos(x)", "(t + 1)^(-2)", "(x*sin(x) + cos(x))/(x + cos(x))^2", "x/(x + cos(x))"),
        ("log(x)/x", "1/(t + 1)", "(1-log(x))/(x*(x+log(x)))", "log(abs((x + log(x))/x))"),
        ("exp(x)/x", "t/(t^2 + 1)", "(x - 1)*exp(2*x)/(x*(x^2 + exp(2*x)))", "log((x^2 + exp(2*x))/x^2)/2"),
        ("x*exp(-x)", "t/(t^2 + 1)^2", "(-x + 1)*x*exp(2*x)/(x^2 + exp(2*x))^2", "x^2/(2*(x^2+exp(2*x)))"),
        ("sin(x)/x", "1/(t - 1)", "(sin(x)-x*cos(x))/(x*(x-sin(x)))", "log(abs((x - sin(x))/x))"),
    ]),
    ("hidden_rule_substitution/quotient_divide", "quotient", "decompose", [
        ("exp(x)/x", "t/(t + 1)", "(x - 1)*exp(2*x)/(x^2*(x + exp(x)))", "log(abs(x/(x + exp(x)))) + exp(x)/x"),
        ("sin(x)/x", "t/(t - 1)", "(x*cos(x) - sin(x))*sin(x)/(x^2*(-x + sin(x)))", "log(abs((x - sin(x))/x)) + sin(x)/x"),
    ]),
    ("hidden_rule_substitution/quotient_repeated", "quotient", "decompose", [
        ("log(x)/x", "t/(t + 1)^2", "(1-log(x))*log(x)/(x*(x+log(x))^2)", "x/(x + log(x)) + log(abs((x + log(x))/x))"),
    ]),
    ("hidden_rule_substitution/quotient_partial", "quotient", "decompose", [
        ("log(x)/x", "1/(t*(t + 1))", "(1-log(x))/(log(x)*(x+log(x)))", "log(abs(log(x)/(x + log(x))))"),
        ("cos(x)/x", "1/(t^2 - 1)", "(x*sin(x)+cos(x))/(x^2-cos(x)^2)", "log(abs((x - cos(x))/(x + cos(x))))/2"),
        ("x/cos(x)", "1/(t*(t + 2))", "(x*sin(x) + cos(x))/(x*(x + 2*cos(x)))", "log(abs(x/(x + 2*cos(x))))/2"),
        ("x/sin(x)", "1/(t^2 - 4)", "(-x*cos(x) + sin(x))/(x^2 - 4*sin(x)^2)", "log(abs((x - 2*sin(x))/(x + 2*sin(x))))/4"),
        ("x*exp(-x)", "1/(t*(t+1))", "(1-x)*exp(x)/(x*(x+exp(x)))", "log(abs(x/(x+exp(x))))"),
    ]),
    ("hidden_rule_substitution/sum_log", "sum_multiplied", "", [
        ("x + log(x)", "1/t", "(x+1)/(x^2+x*log(x))", "log(abs(x + log(x)))"),
        ("x + tan(x)", "1/t", "(cos(x)^2+1)/(cos(x)*(x*cos(x)+sin(x)))", "log(abs(x + tan(x)))"),
        ("log(x) + cos(x)", "1/t", "(1-x*sin(x))/(x*cos(x)+x*log(x))", "log(abs(log(x) + cos(x)))"),
        ("log(x) + sin(x)", "1/t", "(x*cos(x)+1)/(x*sin(x)+x*log(x))", "log(abs(log(x) + sin(x)))"),
        ("exp(x) + log(x)", "1/t", "(x*exp(x)+1)/(x*exp(x)+x*log(x))", "log(abs(exp(x) + log(x)))"),
        ("log(x) + tan(x)", "1/t", "(x+cos(x)^2)/(x*cos(x)*(sin(x)+cos(x)*log(x)))", "log(abs(log(x) + tan(x)))"),
        ("x + exp(-x)", "1/t", "(exp(x)-1)/(x*exp(x)+1)", "log(x*exp(x)+1)-x"),
        ("sin(x) + exp(-x)", "1/t", "(exp(x)*cos(x)-1)/(exp(x)*sin(x)+1)", "log(abs(exp(x)*sin(x)+1))-x"),
    ]),
    ("hidden_rule_substitution/sum_square", "sum_multiplied", "", [
        ("x + tan(x)", "t^(-2)", "(cos(x)^2+1)/(x*cos(x)+sin(x))^2", "-1/(x + tan(x))"),
        ("x + exp(-x)", "t^(-2)", "(exp(x)-1)*exp(x)/(x*exp(x)+1)^2", "-exp(x)/(x*exp(x) + 1)"),
        ("sin(x) + exp(-x)", "t^(-2)", "(exp(x)*cos(x)-1)*exp(x)/(exp(x)*sin(x)+1)^2", "-exp(x)/(exp(x)*sin(x) + 1)"),
    ]),
    ("substitution_parts/exp_direct", "parts", "parts", [
        ("exp(x)", "t*exp(t)", "exp(2*x)*exp(exp(x))", "(exp(x) - 1)*exp(exp(x))", "t*exp(t)", "exp(t)", "(t-1)*exp(t)", "e^{2x} e^{e^{x}}"),
        ("exp(x)", "t*exp(t)/(t+1)^2", "exp(2*x)*exp(exp(x))/(exp(x)+1)^2", "exp(exp(x))/(exp(x) + 1)", "-t*exp(t)/(t+1)", "-exp(t)", "exp(t)/(t+1)", r"\frac{e^{2x} e^{e^{x}}}{(e^{x} + 1)^{2}}"),
    ]),
    ("substitution_parts/exp_hidden", "parts", "parts", [
        ("x*exp(x)", "t*exp(t)", "(x+1)*x*exp(2*x)*exp(x*exp(x))", "(x*exp(x) - 1)*exp(x*exp(x))", "t*exp(t)", "exp(t)", "(t-1)*exp(t)", "x (x + 1) e^{2x} e^{x e^{x}}"),
        ("x*log(x)", "log(t+1)", "(log(x)+1)*log(x*log(x)+1)", "-x*log(x) + (x*log(x) + 1)*log(x*log(x) + 1)", "(t+1)*log(t+1)", "1", "(t+1)*log(t+1)-t", r"(\log x + 1) \log(x \log x + 1)"),
    ]),
    ("substitution_parts/quotient_parts", "parts", "parts", [
        ("log(x)/x", "log(t)", "(1-log(x))*log(log(x)/x)/x^2", "(log(log(x)/x) - 1)*log(x)/x", "t*log(t)", "1", "t*log(t)-t"),
        ("sin(x)/x", "log(t)", "(x*cos(x)-sin(x))*log(sin(x)/x)/x^2", "(log(sin(x)/x) - 1)*sin(x)/x", "t*log(t)", "1", "t*log(t)-t"),
        ("log(x)/x", "t*exp(t)/(t+1)^2", "(1-log(x))*log(x)*exp(log(x)/x)/(x*(x+log(x))^2)", "x*exp(log(x)/x)/(x + log(x))", "-t*exp(t)/(t+1)", "-exp(t)", "exp(t)/(t+1)"),
        ("exp(x)/x", "log(t)", "(x-1)*(x-log(x))*exp(x)/x^2", "(x-log(x)-1)*exp(x)/x", "t*log(t)", "1", "t*log(t)-t"),
        ("x*exp(-x)", "log(t)", "(1-x)*(log(x)-x)*exp(-x)", "x*(log(x)-x-1)*exp(-x)", "t*log(t)", "1", "t*log(t)-t"),
        ("sin(x)/x", "t*exp(t)/(t+1)^2", "(x*cos(x)-sin(x))*sin(x)*exp(sin(x)/x)/(x*(x+sin(x))^2)", "x*exp(sin(x)/x)/(x+sin(x))", "-t*exp(t)/(t+1)", "-exp(t)", "exp(t)/(t+1)"),
    ]),
    ("substitution_parts/reciprocal_parts", "parts", "parts", [
        ("x+1/x", "t*exp(t)", "(x^4-1)*exp(x+1/x)/x^3", "(x - 1 + 1/x)*exp(x + 1/x)", "t*exp(t)", "exp(t)", "(t-1)*exp(t)"),
        ("x-1/x", "log(t)", "(x^2+1)*log(x-1/x)/x^2", "(x-1/x)*log(x-1/x)-x+1/x", "t*log(t)", "1", "t*log(t)-t"),
        ("x-1/x", "t*exp(t)", "(x^4-1)*exp(x-1/x)/x^3", "(x-1/x-1)*exp(x-1/x)", "t*exp(t)", "exp(t)", "(t-1)*exp(t)"),
        ("x+1/x", "t*log(t)", "(x^4-1)*log(x+1/x)/x^3", "(x+1/x)^2*(2*log(x+1/x)-1)/4", "t^2*log(t)/2", "t/2", "t^2*log(t)/2-t^2/4"),
    ]),
    ("substitution_parts/trig_parts", "parts", "parts", [
        ("sin(x)", "2*t*log(t)", "sin(2*x)*log(sin(x))", "log(sin(x))*sin(x)^2 - sin(x)^2/2", "t^2*log(t)", "t", "t^2*log(t)-t^2/2"),
        ("sin(x)", "2*t*log(t+1)", "sin(2*x)*log(1+sin(x))", "sin(x)-sin(x)^2/2-cos(x)^2*log(1+sin(x))", "(t^2-1)*log(t+1)", "t-1", "(t^2-1)*log(t+1)-t^2/2+t"),
    ]),
    ("substitution_parts/sum_parts", "parts", "parts", [
        ("sin(x)+cos(x)", "t*exp(t)", "cos(2*x)*exp(sin(x)+cos(x))", "(sin(x) + cos(x) - 1)*exp(sin(x) + cos(x))", "t*exp(t)", "exp(t)", "(t-1)*exp(t)"),
        ("sin(x)+cos(x)", "t*log(t)", "cos(2*x)*log(sin(x)+cos(x))", "(sin(2*x) + 1)*log(sin(x) + cos(x))/2 - sin(2*x)/4", "t^2*log(t)/2", "t/2", "t^2*log(t)/2-t^2/4"),
    ]),
    ("substitution_parts/tan_parts", "parts", "parts", [
        ("tan(x)", "t*exp(t)", "sin(x)*exp(tan(x))/cos(x)^3", "(tan(x)-1)*exp(tan(x))", "t*exp(t)", "exp(t)", "(t-1)*exp(t)"),
    ]),
    ("substitution_parts/trig_parts_twice", "parts", "twice", [
        ("sin(x)", "(1-t^2)*exp(t)", "cos(x)^3*exp(sin(x))", "-(1-sin(x))^2*exp(sin(x))", "(1-t^2)*exp(t)", "-2*t*exp(t)", "-(1-t)^2*exp(t)"),
    ]),
    ("substitution_parts/log_outside", "parts_log", "", [
        ("2*x+2/x", "(x^2-1)/(2*x^2+5*x+2)^2", "(1-1/x^2)/(2*x+5+2/x)^2", "1/(2*(t+5)^2)", "-x/(2*(2*x^2+5*x+2))", "1/(2*(2*x^2+5*x+2))", "1/(3*(2*x+1))-1/(6*(x+2))", "(x^2-1)*log(x)/(4*x^4+20*x^3+33*x^2+20*x+4)", "log(abs((2*x+1)/(x+2)))/6-x*log(x)/(4*x^2+10*x+4)"),
        ("2*x-2/x", "(x^2+1)/(2*x^2+3*x-2)^2", "(1+1/x^2)/(2*x+3-2/x)^2", "1/(2*(t+3)^2)", "-x/(2*(2*x^2+3*x-2))", "1/(2*(2*x^2+3*x-2))", "1/(5*(2*x-1))-1/(10*(x+2))", "(x^2+1)*log(x)/(2*x^2+3*x-2)^2", "log(abs((2*x-1)/(x+2)))/10-x*log(x)/(4*x^2+6*x-4)"),
        ("x-1/x", "(x^2+1)/(x^2-1)^2", "(1+1/x^2)/(x-1/x)^2", "1/t^2", "-x/(x^2-1)", "1/(x^2-1)", "1/(2*(x-1))-1/(2*(x+1))", "(x^2+1)*log(x)/(x^2-1)^2", "log(abs((x-1)/(x+1)))/2-x*log(x)/(x^2-1)"),
    ]),
    ("substitution_parts/log_outside_square", "parts_log", "", [
        ("x+1/x", "(x-1)/(x+1)^3", "(1-1/x^2)/(x+2+1/x)^2", "1/(t+2)^2", "-x/(x+1)^2", "1/(x+1)^2", "1/(x+1)^2", "(x-1)*log(x)/(x+1)^3", "-x*log(x)/(x+1)^2-1/(x+1)"),
        ("x+1/x", "(x+1)/(x-1)^3", "(1-1/x^2)/(x-2+1/x)^2", "1/(t-2)^2", "-x/(x-1)^2", "1/(x-1)^2", "1/(x-1)^2", "(x+1)*log(x)/(x-1)^3", "-x*log(x)/(x-1)^2-1/(x-1)"),
    ]),
]

# ---------- the steps ----------

KEYS = {
    "tan_poly": "分子を $\\tan x$ の式とみて $\\tan^{2}x+1=\\frac{1}{\\cos^{2}x}$ をくくり出せないか調べる",
    "tan_homog": "分母と分子の次数を比べて $\\frac{1}{\\cos^{2}x}$ を作り、$\\tan x$ だけの式にする",
    "tan_double": "$1$ と $\\cos 2x$、$\\sin 2x$ を $\\sin x$、$\\cos x$ の2次式に直す",
    "tan_over": "$\\tan x=\\frac{\\sin x}{\\cos x}$ と直して、分母に合う置き換えができる形にする",
    "exp_poly": "分子から $e^{x}$ をくくり出すと、残りは $e^{x}$ だけの式になる",
    "exp_balance": "分母と分子に $e^{x}$ を掛けて、$e^{x}$ だけの式にする",
    "reciprocal": "分母と分子を $x$ の累乗で割り、$x+\\frac{1}{x}$ か $x-\\frac{1}{x}$ のまとまりを作る",
    "reciprocal_x": "分母の係数が左右対称（符号を除く）なので、$x^{2}$ で割る",
    "sum_double": "$\\cos 2x=(\\cos x-\\sin x)(\\cos x+\\sin x)$ と分けて、$\\sin x\\pm\\cos x$ をまとまりとみる",
    "sin_double": "$\\sin 2x=2\\sin x\\cos x$ と分けて、$\\sin x$ か $\\cos x$ をまとまりとみる",
    "triple": "3倍角の公式で書き直すと、1つの三角関数の式にできる",
    "quotient": "分子が商の微分の分子になるように、分母と分子を2乗の式で割る",
    "product": "積の微分を思い出し、分母と分子に同じ式を掛けて $t$ とおくまとまりを作る",
    "sum_multiplied": "分母と分子を同じ式で割ると、分子が分母の中の式の微分になる",
    "half_angle": "$t=\\tan\\frac{x}{2}$ とおくと、$\\sin x$、$\\cos x$ は $t$ の分数式になる",
    "parts": "どの式の微分が掛かっているかを見抜いて $t$ と置き、そのあと部分積分する",
    "parts_log": "$\\log x$ 以外の部分が、ある分数式の微分になっている",
}
# the step that undoes the disguise
UNDO = {
    "tan_poly": "分子から $\\tan^{2}x+1$ をくくり出すと",
    "tan_homog": "$\\tan x$ の式と $\\tan^{2}x+1=\\frac{1}{\\cos^{2}x}$ の積に直すと",
    "tan_double": "2倍角の公式で2次式に直し、$\\cos^{2}x$ でくくると",
    "tan_over": "$\\tan x=\\frac{\\sin x}{\\cos x}$ を使って書き直すと",
    "exp_poly": "$e^{x}$ をくくり出すと",
    "exp_balance": "分母と分子に $e^{x}$ を掛けると",
    "reciprocal": "分母と分子を $x$ の累乗で割ってまとめると",
    "reciprocal_x": "分母と分子を $x^{2}$ で割ってまとめると",
    "sum_double": "$\\cos 2x$ を因数分解すると",
    "sin_double": "2倍角の公式を使うと",
    "triple": "3倍角の公式で書き直すと",
    "quotient": "商の微分の形が現れるように割ると",
    "product": "分母と分子をそろえて積の微分の形にすると",
    "sum_multiplied": "分母と分子を同じ式で割ると",
    "parts": "置き換えるまとまりの微分をくくり出すと",
}
LAST = "step 積分して $x$ に戻すと :: [[∫t @w]] = [[@H]] + C = [[@F]] + C"
SUBSTITUTE = "step $t=[[@u]]$ とおくと $dt=[[@c]]\\,dx$ なので :: "


def steps(fam, extra):
    if fam == "half_angle":
        return ["step $t=\\tan\\frac{x}{2}$ とおくと $\\sin x=\\frac{2t}{1+t^{2}}$、$\\cos x=\\frac{1-t^{2}}{1+t^{2}}$、"
                "$dx=\\frac{2}{1+t^{2}}\\,dt$ なので :: [[∫ @f]] = [[∫t @w]]",
                "step 分母を因数分解して整理すると :: [[@w]] = [[@v]]", LAST]
    if fam == "parts_log":
        return ["step $\\log x$ に掛かる分数式@h $x^{2}$ で割ると :: [[@q]] = [[@d]]",
                "step $t=[[@u]]$ とおくと $dt=[[@c]]\\,dx$ なので :: [[∫ @q]] = [[∫t @w]] = [[@V]] + C",
                "step $\\log x$ 以外の部分は $[[@V]]$ の微分だから、部分積分すると :: [[∫ @f]] = [[(@V)*log(x)]] + [[∫ @R]]",
                "step 残った積分の式は $[[@v]]$ と書けるので、積分すると :: [[∫ @R]] = [[@N]] + C",
                "step したがって :: [[∫ @f]] = [[@F]] + C"]
    out = [f"step {UNDO[fam]} :: [[@f]] = [[@a]] \\cdot [[@b]]", SUBSTITUTE + "[[∫ @f]] = [[∫t @w]]"]
    if extra == "decompose":
        out.append("step 割り算や部分分数分解をすると :: [[@w]] = [[@v]]")
    if extra == "parts":
        out.append("step 部分積分すると :: [[∫t @w]] = [[@m]] @j [[∫t (@r)]]")
    if extra == "twice":
        out.append("step 部分積分を2回すると :: [[∫t @w]] = [[@m]] @j [[∫t (@r)]] = [[@H]] + C")
    return out + [LAST]


# further solutions of some kinds: (more columns, one row of them each, lines)
ALTERNATIVES = {
    "one_variable_trig/tan_over_sin": ([], [[], []], r"""alt where @k = 0
key $\sin^{2}x$ と定数だけの分母なので、$\cos^{2}x$ で割って $t=\tan x$ の式にする
step $1=\sin^{2}x+\cos^{2}x$ より $\sin^{2}x+2=3\sin^{2}x+2\cos^{2}x$ なので、分母と分子を $\cos^{2}x$ で割ると :: [[@f]] = [[tan(x)/(3*tan(x)^2+2)]] \cdot [[1/cos(x)^2]]
step $t=\tan x$ とおくと $dt=[[1/cos(x)^2]]\,dx$ なので :: [[∫ @f]] = [[∫t t/(3*t^2+2)]] = [[log(3*t^2+2)/6]] + C
step $x$ に戻すと :: [[∫ @f]] = [[log(3*tan(x)^2+2)/6]] + C = [[@F]] + C"""),
    "reciprocal_form/factored_partial": (["o", "r", "s"], [
        ["(t-1)/(2*(t+1)*(t^2+3*t+1))", "1/(t+1)-(2*t+3)/(2*(t^2+3*t+1))", "log(t+1)-log(t^2+3*t+1)/2"],
        ["(t-1)/(2*(t+1)*(t^2+4*t+1))", "1/(2*(t+1))-(2*t+4)/(4*(t^2+4*t+1))", "log(t+1)/2-log(t^2+4*t+1)/4"]], r"""alt
key 分子が $x(x^{2}-1)$ で、残りは $x^{2}$ だけの式なので、$t=x^{2}$ とおく
step $t=x^{2}$ とおくと $x\,dx=\frac{1}{2}\,dt$ なので :: [[∫ @f]] = [[∫t @o]]
step 部分分数に分けると、2つ目の分子は分母の導関数の定数倍になって :: [[@o]] = [[@r]]
step 積分して $t$ を戻すと :: [[∫ @f]] = [[@s]] + C = [[@F]] + C"""),
    "substitution_parts/log_outside_square": (["o", "r"], [
        ["1/(x+1)^2-2/(x+1)^3", "-1/(x+1)+1/(x+1)^2"],
        ["1/(x-1)^2+2/(x-1)^3", "-1/(x-1)-1/(x-1)^2"]], r"""alt
key 分子を分母の中の式で書いて2つに分けると、$\log x$ 以外の部分を積分できる
step $\log x$ に掛かる分数式を、分子を分母の中の式で書いて分けると :: [[@q]] = [[@o]]
step 積分すると :: [[∫ @q]] = [[@r]] + C = [[@V]] + C
step これを使って部分積分すると :: [[∫ @f]] = [[(@V)*log(x)]] + [[∫ @R]]
step 残りを積分して :: [[∫ @f]] = [[@F]] + C"""),
}


# ---------- writing ----------

def parse(text):
    return sp.parse_expr(text.replace("^", "**").replace("abs(", "Abs("), local_dict={"x": x, "t": t, "e": sp.E})


def text(e):
    return sp.sstr(e, order="lex").replace("**", "^").replace("Abs(", "abs(")


def primitive(g):
    """The primitive of g(t), term by term of its partial fractions (no arc functions)."""
    out = 0
    for term in sp.Add.make_args(sp.apart(sp.together(g), t)):
        num, den = sp.fraction(sp.factor(term))
        c, factors = sp.factor_list(den)
        base, m = next(((b, m) for b, m in factors if b.has(t)), (None, 0))
        if base is None:
            out += sp.integrate(term, t)
            continue
        coef = num / c / sp.prod([b**k for b, k in factors if b != base])
        poly = sp.Poly(base, t)
        if poly.degree() == 2:  # t/(t^2 + a)^m
            coef = coef / t / 2
        assert not coef.has(t), f"no short primitive: {g}"
        coef /= poly.LC()
        out += coef * sp.log(sp.Abs(base)) if m == 1 else -coef / ((m - 1) * base ** (m - 1))
    return out


def derivative(u):
    """phi' as a factor (b) and before dx (c): in brackets when it is a sum, and b also after a minus sign"""
    d = DPHI[u]
    total = isinstance(parse(d), sp.Add)
    return dict(b=f"({d})" if total or d.startswith("-") else d, c=f"({d})" if total else d)


def cells(fam, extra, row):
    """The columns of one row of the table."""
    if fam == "parts_log":
        u, q, d, w, V, R, v, p, F = row
        # a numerator of degree 1 is multiplied up first; R = v needs no partial fractions
        low = sp.degree(sp.numer(parse(q)), x) < 2
        h = f"は、分母と分子に ${q.split('/(')[1].split(')')[0]}$ を掛けてから" if low else "の分母と分子を"
        N = text(primitive(parse(R).subs(x, t)).subs(t, x))
        return dict(p=p, G=F, q=q, d=d, u=u, **derivative(u), w=w, V=V, R=R, v=v, h=h, N=N)
    if fam == "half_angle":
        w, p, F = row
        g = parse(w)
        return dict(p=p, G=F, w=w, v=text(sp.apart(g, t)), H=text(primitive(g)))
    if extra in ("parts", "twice"):
        u, w, p, F, m, r, H, *shown = row
        out = dict(p=p, G=F, a=f"sub({w},{u})", **derivative(u), u=u, w=w, m=m, j="+" if r.startswith("-") else "-", r=r.removeprefix("-"), H=H)
        return out | ({"s": shown[0]} if shown else {})
    u, w, p, F = row
    g = parse(w)
    return dict(p=p, G=F, a=f"sub({w},{u})", **derivative(u), u=u, w=w, v=text(sp.apart(sp.together(g), t)), H=text(primitive(g)))


def render():
    out = ["# Written by scripts/compose.py; do not edit.", ""]
    for name, fam, extra, rows in KINDS:
        table = [cells(fam, extra, row) for row in rows]
        lines = steps(fam, extra)
        shown = "s" in table[0]
        more, more_rows, more_lines = ALTERNATIVES.get(name, ([], [[] for _ in rows], ""))
        if shown:  # an integrand that is not written as the engine would
            lines = [line.replace("[[∫ @f]]", "\\int @s \\, dx").replace("[[@f]]", "@s") for line in lines]
        used = set(re.findall(r"@([a-zA-Z]+)", " ".join(lines))) | ({"s"} if shown else set())
        columns = ["p", "G"] + [c for c in table[0] if c in used and c not in ("p", "G")]
        out += [f"== {name}", "table " + " | ".join(columns + more)]
        out += ["| " + " | ".join([row[c] for c in columns] + extra_cells) for row, extra_cells in zip(table, more_rows, strict=True)]
        out += [f"key {KEYS[fam]}", "f @p", *(["show @s"] if shown else []), "F @G", *lines, *more_lines.splitlines(), ""]
    return "\n".join(out)


# ---------- the duplicate check ----------

SHIFTS = [0, math.pi / 4, -math.pi / 4, math.pi / 2, -math.pi / 2, math.pi, 1, -1, 2, -2,
          math.log(2), -math.log(2), math.log(3), -math.log(3)]
POINTS = [[0.3137, 0.5411, 0.7693, 0.9277, 1.1381, 1.3029], [2.1137, 2.2911, 2.4693, 2.6277, 2.8381, 2.9629]]


def table_of(f, shift):
    def at(p):
        try:
            v = complex(f(p + shift))
            return v.real if abs(v.imag) < 1e-12 and math.isfinite(v.real) else None
        except (ValueError, ZeroDivisionError, OverflowError, TypeError):
            return None
    return [[at(p) for p in base] for base in POINTS]


def proportional(a, b):
    for us, vs in zip(a, b):
        pairs = [(u, v) for u, v in zip(us, vs) if u is not None and v is not None]
        if len(pairs) < 4 or any(abs(v) < 1e-12 for _, v in pairs):
            continue
        r = pairs[0][0] / pairs[0][1]
        if r and all(abs(u - r * v) <= 1e-8 * (abs(u) + abs(r * v) + 1e-12) for u, v in pairs):
            return True
    return False


def duplicates():
    cli = [str(ROOT / "target/release/integral-cli"), "claims"]
    lines = subprocess.run(cli, capture_output=True, text=True, check=True).stdout.splitlines()
    env = {"Integer": sp.Integer, "Rational": sp.Rational, "x": x, "exp": sp.exp, "log": sp.log, "Abs": sp.Abs,
           "sin": sp.sin, "cos": sp.cos, "tan": sp.tan, "pi": sp.pi, "E": sp.E, "sqrt": sp.sqrt}
    new = {name.split("/")[0] for name, *_ in KINDS}
    others, seen = [], set()
    for d in map(json.loads, lines):
        if d["family"] in new:
            continue
        for claim in d["claims"]:
            f = claim.get("f", "InverseOf")
            if claim.get("v") == "x" and "InverseOf" not in f and f not in seen:
                seen.add(f)
                others.append((f"{d['family']}/{d['variant']}", table_of(sp.lambdify(x, eval(f, env), "math"), 0)))
    found = 0
    for name_, fam, extra, rows in KINDS:
        for row in rows:
            p = cells(fam, extra, row)["p"]
            f = sp.lambdify(x, parse(p), "math")
            mine = [table_of(f, s) for s in SHIFTS]
            for name, other in others:
                if any(proportional(m, other) for m in mine):
                    print(f"{name_}: {p} is the integrand of {name}")
                    found += 1
                    break
            others.append((f"{name_}: {p}", mine[0]))
    print(f"{found} duplicates")
    return found


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--check", action="store_true")
    ap.add_argument("--duplicates", action="store_true")
    args = ap.parse_args()
    if args.duplicates:
        sys.exit(1 if duplicates() else 0)
    out = render()
    if args.check:
        if not OUT.exists() or OUT.read_text() != out:
            sys.exit(f"{OUT} is out of date: run scripts/compose.py")
        return
    OUT.write_text(out)
    print(f"{len(KINDS)} variants, {sum(len(rows) for *_, rows in KINDS)} problems")


if __name__ == "__main__":
    main()
