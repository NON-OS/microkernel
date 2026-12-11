import pytest

from inventory import Inventory


def test_add_and_quantity():
    inv = Inventory()
    inv.add("A1", 5, 2.0)
    inv.add("A1", 3)
    assert inv.quantity("A1") == 8
    assert inv.quantity("nope") == 0
    assert inv.total_value() == pytest.approx(16.0)


def test_price_update_and_total():
    inv = Inventory()
    inv.add("x", 2, 10)
    inv.add("y", 1, 0)
    inv.add("x", 1, 4)
    assert inv.total_value() == pytest.approx(12)


def test_remove_to_zero_stays_known():
    inv = Inventory()
    inv.add("b", 4, 1.5)
    inv.remove("b", 4)
    assert inv.quantity("b") == 0
    assert inv.low_stock(1) == ["b"]
    assert inv.total_value() == 0


def test_low_stock_sorted_strict():
    inv = Inventory()
    inv.add("zeta", 1, 1)
    inv.add("alpha", 2, 1)
    inv.add("mid", 5, 1)
    assert inv.low_stock(5) == ["alpha", "zeta"]
    assert inv.low_stock(1) == []


def test_add_errors():
    inv = Inventory()
    with pytest.raises(ValueError):
        inv.add("n", 1)
    with pytest.raises(ValueError):
        inv.add("n", 0, 1.0)
    with pytest.raises(ValueError):
        inv.add("n", 2.5, 1.0)
    with pytest.raises(ValueError):
        inv.add("n", 1, -1)
    assert inv.quantity("n") == 0
    assert inv.low_stock(100) == []


def test_remove_errors():
    inv = Inventory()
    inv.add("a", 2, 1)
    with pytest.raises(KeyError):
        inv.remove("b", 1)
    with pytest.raises(ValueError):
        inv.remove("a", 3)
    with pytest.raises(ValueError):
        inv.remove("a", -1)
    assert inv.quantity("a") == 2
