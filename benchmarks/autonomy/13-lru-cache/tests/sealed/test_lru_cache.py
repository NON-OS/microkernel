import pytest

from lru import LRUCache


def test_basic_put_get():
    c = LRUCache(2)
    c.put("a", 1)
    c.put("b", 2)
    assert c.get("a") == 1
    assert c.get("zz") is None
    assert c.get("zz", 7) == 7
    assert len(c) == 2


def test_eviction_respects_get():
    c = LRUCache(2)
    c.put("a", 1)
    c.put("b", 2)
    c.get("a")
    c.put("c", 3)
    assert "b" not in c
    assert c.keys() == ["a", "c"]


def test_update_refreshes_recency():
    c = LRUCache(2)
    c.put("a", 1)
    c.put("b", 2)
    c.put("a", 10)
    c.put("c", 3)
    assert c.keys() == ["a", "c"]
    assert c.get("a") == 10
    assert len(c) == 2


def test_contains_does_not_touch_recency():
    c = LRUCache(2)
    c.put("a", 1)
    c.put("b", 2)
    assert "a" in c
    c.put("c", 3)
    assert "a" not in c
    assert c.keys() == ["b", "c"]


def test_delete():
    c = LRUCache(3)
    c.put(1, "x")
    c.put(2, "y")
    c.delete(1)
    assert c.keys() == [2]
    with pytest.raises(KeyError):
        c.delete(1)


def test_invalid_capacity():
    for bad in (0, -1, 1.5, "3"):
        with pytest.raises(ValueError):
            LRUCache(bad)
    c = LRUCache(1)
    c.put("a", 1)
    c.put("b", 2)
    assert c.keys() == ["b"]
