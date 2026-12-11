import pytest
from rle import encode, decode


def test_encode():
    assert encode("aaabcc") == "3a1b2c"
    assert encode("a") == "1a"
    assert encode("abab") == "1a1b1a1b"


def test_encode_long_run_and_spaces():
    assert encode("a" * 12 + "  ") == "12a2 "


def test_decode():
    assert decode("3a1b2c") == "aaabcc"
    assert decode("12a2 ") == "a" * 12 + "  "


def test_empty():
    assert encode("") == ""
    assert decode("") == ""


def test_round_trip():
    for s in ["hello world", "zzzzzzzzzzzzzzzzzzzz!", "x", "AAAbbbAAA"]:
        assert decode(encode(s)) == s


@pytest.mark.parametrize("bad", ["a", "3", "3a2", "2ab"])
def test_decode_malformed(bad):
    with pytest.raises(ValueError):
        decode(bad)
