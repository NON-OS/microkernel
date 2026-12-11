import pytest

from bank import Account, InsufficientFunds


def test_deposit_and_withdraw():
    a = Account("ann", 100)
    assert a.owner == "ann"
    assert a.deposit(50) == 150
    assert a.withdraw(30) == 120
    assert a.balance == 120
    assert a.history() == [("deposit", 50), ("withdraw", 30)]


def test_default_balance_and_negative_initial():
    assert Account("bob").balance == 0
    with pytest.raises(ValueError):
        Account("bob", -1)


def test_invalid_amounts():
    a = Account("c", 10)
    for bad in (0, -5):
        with pytest.raises(ValueError):
            a.deposit(bad)
        with pytest.raises(ValueError):
            a.withdraw(bad)
    assert a.balance == 10
    assert a.history() == []


def test_insufficient_funds():
    assert issubclass(InsufficientFunds, ValueError)
    a = Account("d", 20)
    with pytest.raises(InsufficientFunds):
        a.withdraw(21)
    assert a.balance == 20
    assert a.withdraw(20) == 0


def test_transfer():
    a = Account("a", 100)
    b = Account("b", 5)
    a.transfer(b, 40)
    assert a.balance == 60
    assert b.balance == 45
    assert a.history() == [("transfer_out", 40)]
    assert b.history() == [("transfer_in", 40)]


def test_failed_transfer_changes_nothing():
    a = Account("a", 10)
    b = Account("b", 0)
    with pytest.raises(InsufficientFunds):
        a.transfer(b, 11)
    with pytest.raises(ValueError):
        a.transfer(b, 0)
    assert (a.balance, b.balance) == (10, 0)
    assert a.history() == [] and b.history() == []
