import pytest

from tokenizer import TokenizeError, tokenize


def test_simple_expression():
    assert tokenize("1+2") == [("NUM", 1), ("OP", "+"), ("NUM", 2)]


def test_whitespace_parens_and_floats():
    toks = tokenize(" (3.25 *\t40)\n/ 7 ")
    assert toks == [
        ("LPAREN", "("),
        ("NUM", 3.25),
        ("OP", "*"),
        ("NUM", 40),
        ("RPAREN", ")"),
        ("OP", "/"),
        ("NUM", 7),
    ]
    assert type(toks[1][1]) is float
    assert type(toks[3][1]) is int


def test_minus_is_operator():
    assert tokenize("-5--2") == [
        ("OP", "-"), ("NUM", 5), ("OP", "-"), ("OP", "-"), ("NUM", 2)
    ]


def test_empty_input():
    assert tokenize("") == []
    assert tokenize("  \n\t") == []


def test_invalid_character_position():
    assert issubclass(TokenizeError, ValueError)
    with pytest.raises(TokenizeError) as e:
        tokenize("12 + x")
    assert e.value.position == 5


def test_bad_dots():
    with pytest.raises(TokenizeError) as e:
        tokenize("1.")
    assert e.value.position == 1
    with pytest.raises(TokenizeError) as e:
        tokenize("1.2.3")
    assert e.value.position == 3
    with pytest.raises(TokenizeError) as e:
        tokenize(".5")
    assert e.value.position == 0
