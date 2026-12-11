import pytest

from dotpath import get_path, set_path

DATA = {"a": {"b": [{"c": 1}, {"c": 2}], "n": None}, "x": 5}


def test_get_nested_and_list_index():
    assert get_path(DATA, "x") == 5
    assert get_path(DATA, "a.b.1.c") == 2
    assert get_path(DATA, "a.b.0") == {"c": 1}
    assert get_path(DATA, "a.n", "dflt") is None


def test_get_missing_returns_default():
    assert get_path(DATA, "a.zz") is None
    assert get_path(DATA, "a.zz", 42) == 42
    assert get_path(DATA, "a.b.5.c", "d") == "d"
    assert get_path(DATA, "a.b.-1", "d") == "d"
    assert get_path(DATA, "a.b.first", "d") == "d"
    assert get_path(DATA, "x.y", "d") == "d"


def test_set_creates_intermediates():
    d = {}
    set_path(d, "a.b.c", 3)
    assert d == {"a": {"b": {"c": 3}}}
    set_path(d, "a.d", [1])
    assert d == {"a": {"b": {"c": 3}, "d": [1]}}
    set_path(d, "a.b.c", 4)
    assert d["a"]["b"]["c"] == 4


def test_set_type_errors():
    d = {"a": 1, "l": [1, 2]}
    with pytest.raises(TypeError):
        set_path(d, "a.b", 2)
    with pytest.raises(TypeError):
        set_path(d, "l.0", 9)
    assert d == {"a": 1, "l": [1, 2]}


def test_bad_paths():
    for bad in ("", "a..b", "a.", ".a"):
        with pytest.raises(ValueError):
            get_path(DATA, bad)
        with pytest.raises(ValueError):
            set_path({}, bad, 1)
