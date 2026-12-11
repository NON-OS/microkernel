# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""tests/fork.py runs a fork test once more after a transport fault and
never after an assertion."""

import pytest
from boa.rpc import RPCError

from fork import rpc_retry


def counted(fail):
    calls = []

    @rpc_retry
    def test():
        calls.append(1)
        if len(calls) == 1:
            raise fail
    return test, calls


def test_a_transport_fault_runs_once_more():
    test, calls = counted(RPCError("header not found", -32000))
    test()
    assert len(calls) == 2


def test_an_assertion_fails_at_once():
    test, calls = counted(AssertionError("wrong balance"))
    with pytest.raises(AssertionError):
        test()
    assert len(calls) == 1


def test_a_second_transport_fault_fails():
    calls = []

    @rpc_retry
    def test():
        calls.append(1)
        raise ConnectionError("reset")
    with pytest.raises(ConnectionError):
        test()
    assert len(calls) == 2
