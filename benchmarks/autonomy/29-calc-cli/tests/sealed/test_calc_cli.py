import subprocess
import sys

import pytest


def run(expr):
    return subprocess.run([sys.executable, "-m", "calc", expr],
                          capture_output=True, text=True)


@pytest.mark.parametrize("expr,out", [
    ("1 + 2 * 3", "7"),
    ("(1 + 2) * 3", "9"),
    ("10 - 4 - 3", "3"),
    ("2 * 3 / 4", "1.5"),
    ("100 / 10 / 5", "2"),
    ("7/2", "3.5"),
])
def test_precedence_and_associativity(expr, out):
    r = run(expr)
    assert r.returncode == 0, r.stderr
    assert r.stdout == out + "\n"


def test_unary_and_decimals():
    assert run("-3 + 5").stdout == "2\n"
    assert run("2 * -(1.5 + 0.5)").stdout == "-4\n"
    assert run("--4").stdout == "4\n"
    assert run("+2.25*2").stdout == "4.5\n"


def test_rounding():
    assert run("0.1 + 0.2").stdout == "0.3\n"
    assert run("1 / 3").stdout == "0.3333333333\n"
    assert run("-2 / 3").stdout == "-0.6666666667\n"


def test_division_by_zero():
    r = run("5 / (2 - 2)")
    assert r.returncode == 2
    assert r.stdout == ""
    assert "error: division by zero" in r.stderr


@pytest.mark.parametrize("expr", [
    "", "1 +", "(1 + 2", "1 + 2)", "2 ** 3", "abc", "__import__('os')", "1 2", "3 % 2",
])
def test_invalid(expr):
    r = run(expr)
    assert r.returncode == 2
    assert r.stdout == ""
    assert "error: invalid expression" in r.stderr
