import pytest

from minire import search, find, PatternError
from minire.compiler import compile as mcompile
from minire.matcher import find as find2


def test_compile():
    assert mcompile("a.b*") == [("lit", "a", False), ("any", None, False), ("lit", "b", True)]
    assert mcompile("^.*x$") == [("any", None, True), ("lit", "x", False)]
    assert mcompile("") == []


def test_compile_errors():
    for bad in ["*a", "a**", "^*"]:
        with pytest.raises(PatternError):
            mcompile(bad)
    with pytest.raises(PatternError):
        search("**", "x")
    assert issubclass(PatternError, ValueError)


def test_search_basic():
    assert search("abc", "xxabcxx")
    assert not search("abd", "xxabcxx")
    assert search("a.c", "abc")
    assert search("ab*c", "ac") and search("ab*c", "abbbbc")
    assert not search("ab*c", "abxc")
    assert search("", "")


def test_anchors():
    assert search("^ab", "abc")
    assert not search("^bc", "abc")
    assert search("bc$", "abc")
    assert not search("ab$", "abc")
    assert search("^a.*c$", "abbbc")
    assert not search("^a.*c$", "abbbcd")
    assert search("^$", "")
    assert not search("^$", "x")


def test_find_leftmost_greedy():
    assert find2 is find
    assert find("a*", "baaa") == (0, 0)
    assert find("ba*", "xbaaay") == (1, 5)
    assert find("a.*b", "xa1b2b3") == (1, 6)
    assert find("x.*y", "x123") is None
    assert find("o$", "foo") == (2, 3)
    assert find("^.", "") is None


def test_star_backtracking():
    assert find(".*c", "abcabc") == (0, 6)
    assert find("a*ab", "aaab") == (0, 4)
    assert search("^.*.*x$", "abcx")
