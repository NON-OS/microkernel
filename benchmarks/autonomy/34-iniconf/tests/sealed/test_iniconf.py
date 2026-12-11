import pytest

from iniconf.parser import parse, ParseError
from iniconf.config import Config

TEXT = """
; top comment
[server]
Host = example.org
port= 8080
debug = Yes
# another comment
tags = a, b ,, c

[client]
retries=3
name = a = b
port = 1
port = 2
"""


def test_sections_and_get():
    cfg = parse(TEXT)
    assert isinstance(cfg, Config)
    assert cfg.sections() == ["server", "client"]
    assert cfg.get("server", "host") == "example.org"
    assert cfg.get("client", "name") == "a = b"
    assert cfg.get("client", "port") == "2"


def test_typed_getters():
    cfg = parse(TEXT)
    assert cfg.get_int("server", "port") == 8080
    assert cfg.get_bool("server", "debug") is True
    assert cfg.get_list("server", "tags") == ["a", "b", "c"]
    assert cfg.get_int("client", "retries") == 3


def test_bool_values():
    cfg = parse("[f]\na=TRUE\nb=off\nc=0\nd=on\ne=maybe\n")
    assert [cfg.get_bool("f", k) for k in "abcd"] == [True, False, False, True]
    with pytest.raises(ValueError):
        cfg.get_bool("f", "e")


def test_missing_and_defaults():
    cfg = parse(TEXT)
    with pytest.raises(KeyError):
        cfg.get("server", "nope")
    with pytest.raises(KeyError):
        cfg.get("nosection", "host")
    assert cfg.get("server", "nope", default="x") == "x"
    assert cfg.get_int("server", "nope", default=5) == 5
    assert cfg.get_bool("nosection", "x", default=False) is False
    assert cfg.get_list("server", "nope", default=[]) == []
    with pytest.raises(ValueError):
        cfg.get_int("server", "host")


def test_parse_errors_have_lineno():
    with pytest.raises(ParseError) as e:
        parse("a = 1\n[s]\n")
    assert e.value.lineno == 1
    with pytest.raises(ParseError) as e:
        parse("[s]\nx = 1\n\njust words\n")
    assert e.value.lineno == 4
    assert issubclass(ParseError, ValueError)
