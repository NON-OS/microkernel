# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""Fixtures for the NOX Vyper suite: the local EVM of titanoboa, the modules in
src/ on the search path, a test token and the ledger harness."""

import os

import boa
import pytest

HERE = os.path.dirname(os.path.abspath(__file__))
SRC = os.path.join(HERE, "..", "src")
boa.interpret.set_search_paths([SRC, os.path.join(HERE, "harness")])

YEAR = 31536000
EPOCH = 604800
CAP_START = 10**24
CAP_CEILING = 10**27


def runs(n):
    """A stateful suite number of random sequences: n, or NOX_DEEP when
    it is larger (the deep profile, nightly: NOX_DEEP=5000)."""
    return max(n, int(os.environ.get("NOX_DEEP", "0")))


def load(name, *args):
    return boa.load(os.path.join(HERE, "harness", name), *args)


@pytest.fixture(autouse=True)
def _fresh_traces():
    """titanoboa keeps every storage write and keccak preimage of the session,
    keyed by address, to print the storage of a contract when a call reverts.
    Addresses repeat between tests, so a contract could inherit another
    writes and the printing of an expected revert crash (a nested map
    keys decoded against a flat map). Each test starts with empty traces."""
    boa.env.sha3_trace = {}
    boa.env.sstore_trace = {}
    yield


@pytest.fixture
def team():
    return boa.env.generate_address("team")


@pytest.fixture
def token():
    return load("token.vy", 0)


@pytest.fixture
def ledger(token, team):
    return load("ledger_harness.vy", token.address, team, CAP_START, CAP_CEILING)


def fund(token, ledger, who, amount):
    """Mints `amount` to `who` and approves the ledger to pull it."""
    token.mint(who, amount)
    with boa.env.prank(who):
        token.approve(ledger.address, amount)
