import pytest

from ledger.accounts import Ledger, UnknownAccount, InsufficientFunds
from ledger.report import balance_report


def make():
    lg = Ledger()
    lg.open("bob", 1000)
    lg.open("alice")
    return lg


def test_open_and_deposit_withdraw():
    lg = make()
    assert lg.balance("bob") == 1000 and lg.balance("alice") == 0
    lg.deposit("alice", 250)
    lg.withdraw("bob", 100)
    assert lg.balance("alice") == 250 and lg.balance("bob") == 900
    assert lg.history() == [("deposit", "alice", 250), ("withdraw", "bob", 100)]
    with pytest.raises(ValueError):
        lg.open("bob")
    with pytest.raises(ValueError):
        lg.open("carol", -5)


def test_transfer():
    lg = make()
    lg.transfer("bob", "alice", 400)
    assert lg.balance("bob") == 600 and lg.balance("alice") == 400
    assert lg.history() == [("transfer", "bob", "alice", 400)]


def test_failures_change_nothing():
    lg = make()
    with pytest.raises(InsufficientFunds):
        lg.transfer("bob", "alice", 1001)
    with pytest.raises(InsufficientFunds):
        lg.withdraw("alice", 1)
    with pytest.raises(UnknownAccount):
        lg.transfer("bob", "zed", 10)
    with pytest.raises(UnknownAccount):
        lg.deposit("zed", 10)
    with pytest.raises(UnknownAccount):
        lg.balance("zed")
    for bad in [0, -3, 1.5]:
        with pytest.raises(ValueError):
            lg.deposit("bob", bad)
    assert lg.balance("bob") == 1000 and lg.balance("alice") == 0
    assert lg.history() == []
    assert issubclass(UnknownAccount, KeyError)
    assert issubclass(InsufficientFunds, ValueError)


def test_report():
    lg = make()
    lg.open("carol", 5)
    lg.transfer("bob", "alice", 1)
    assert balance_report(lg) == "alice 0.01\nbob 9.99\ncarol 0.05\nTOTAL 10.05"


def test_report_empty_and_large():
    assert balance_report(Ledger()) == "TOTAL 0.00"
    lg = Ledger()
    lg.open("z", 123456)
    assert balance_report(lg) == "z 1234.56\nTOTAL 1234.56"
