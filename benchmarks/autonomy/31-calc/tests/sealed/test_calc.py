import pytest

from calc import evaluate, CalcError
from calc.lexer import tokenize


def test_tokenize():
    assert tokenize("3 + 4.5*(2-1)") == ["3", "+", "4.5", "*", "(", "2", "-", "1", ")"]
    assert tokenize("  12/3 ") == ["12", "/", "3"]


def test_tokenize_bad_char():
    with pytest.raises(CalcError):
        tokenize("2 $ 3")


def test_precedence_and_associativity():
    assert evaluate("2+3*4") == 14.0
    assert evaluate("10-4-3") == 3.0
    assert evaluate("16/4/2") == 2.0
    assert evaluate("1.5*4") == 6.0
    assert isinstance(evaluate("7"), float)


def test_parentheses_and_unary():
    assert evaluate("(2+3)*4") == 20.0
    assert evaluate("-(2+3)") == -5.0
    assert evaluate("2*-3") == -6.0
    assert evaluate("--4") == 4.0
    assert evaluate("((1))") == 1.0


@pytest.mark.parametrize("bad", ["", "   ", "(1+2", "1+2)", "3+", "*3", "1 2", "()"])
def test_malformed(bad):
    with pytest.raises(CalcError):
        evaluate(bad)


def test_division_by_zero():
    with pytest.raises(CalcError):
        evaluate("1/(2-2)")
    assert issubclass(CalcError, ValueError)
