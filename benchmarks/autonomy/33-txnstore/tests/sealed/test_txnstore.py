import pytest

from kvtx import Store, NoTransaction
from kvtx.errors import NoTransaction as NT2
from kvtx.store import Store as S2


def test_basic_ops():
    assert NT2 is NoTransaction and S2 is Store
    s = Store()
    assert s.get("a") is None
    s.set("a", 1)
    s.set("b", 1)
    assert s.get("a") == 1
    assert s.count(1) == 2
    s.delete("a")
    s.delete("missing")
    assert s.get("a") is None
    assert s.count(1) == 1
    assert s.depth() == 0


def test_rollback_restores():
    s = Store()
    s.set("a", 10)
    s.begin()
    s.set("a", 20)
    s.set("b", 5)
    s.delete("a")
    assert s.get("a") is None
    s.rollback()
    assert s.get("a") == 10
    assert s.get("b") is None
    assert s.depth() == 0


def test_nested_rollback_inner_only():
    s = Store()
    s.begin()
    s.set("x", 1)
    s.begin()
    s.set("x", 2)
    s.set("y", 3)
    assert s.depth() == 2
    s.rollback()
    assert s.get("x") == 1 and s.get("y") is None
    assert s.depth() == 1
    s.rollback()
    assert s.get("x") is None


def test_commit_into_parent_then_rollback_parent():
    s = Store()
    s.set("k", "v0")
    s.begin()
    s.set("k", "v1")
    s.begin()
    s.set("k", "v2")
    s.commit()
    assert s.get("k") == "v2" and s.depth() == 1
    s.rollback()
    assert s.get("k") == "v0"
    assert s.count("v2") == 0 and s.count("v0") == 1


def test_commit_permanent():
    s = Store()
    s.begin()
    s.set("a", 1)
    s.begin()
    s.delete("a")
    s.set("b", 2)
    s.commit()
    s.commit()
    assert s.depth() == 0
    assert s.get("a") is None and s.get("b") == 2
    with pytest.raises(NoTransaction):
        s.rollback()


def test_no_transaction_errors():
    s = Store()
    with pytest.raises(NoTransaction):
        s.commit()
    with pytest.raises(NoTransaction):
        s.rollback()
    s.begin()
    s.commit()
    with pytest.raises(NoTransaction):
        s.commit()
