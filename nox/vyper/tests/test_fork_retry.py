# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""tests/fork.py runs a fork test once more after a transport fault, again
after each 429 answer with a wait, and never after an assertion."""

import pytest
import requests
from boa.rpc import RPCError

import fork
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


def http(status):
    response = requests.Response()
    response.status_code = status
    return requests.exceptions.HTTPError(f"{status}", response=response)


def test_a_429_answer_waits_and_runs_again(monkeypatch):
    waits = []
    monkeypatch.setattr(fork.time, "sleep", waits.append)
    calls = []

    @rpc_retry
    def test():
        calls.append(1)
        if len(calls) < 3:
            raise http(429)
    test()
    assert len(calls) == 3 and waits == [5, 15]


def test_another_http_error_fails_at_once(monkeypatch):
    monkeypatch.setattr(fork.time, "sleep", lambda s: None)
    test, calls = counted(http(500))
    with pytest.raises(requests.exceptions.HTTPError):
        test()
    assert len(calls) == 1
