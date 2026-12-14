# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""Fixtures for the NOX Vyper suite: the local EVM of titanoboa, the modules in
src/ on the search path, a test token and the ledger harness."""

import os

import py_compat  # noqa: F401  (before boa: see the module)
import boa
from hypothesis import settings
from hypothesis.stateful import RuleBasedStateMachine
import pytest

HERE = os.path.dirname(os.path.abspath(__file__))
SRC = os.path.join(HERE, "..", "src")
boa.interpret.set_search_paths([SRC, os.path.join(HERE, "harness")])

YEAR = 31536000
EPOCH = 604800
CAP_START = 10**24
CAP_CEILING = 10**27

# The chain clock every session starts at. titanoboa starts it at the wall
# clock, so stored timestamps and the deadlines read from them would differ
# between two runs of one seed. Hypothesis keeps no example database for the
# same reason: a saved example would run first in the next session only.
CLOCK = 1_800_000_000
boa.env.evm.patch.timestamp = CLOCK
settings.register_profile("pinned", database=None)
settings.load_profile("pinned")


def pytest_configure(config):
    """On Python 3.14 the cached_property of py-evm warns on every call that
    asyncio.iscoroutinefunction is deprecated. pytest keeps every warning it
    catches until the session ends: 446,377 of them in three market
    sequences, so a deep slice of 1,250 runs out of memory. Only that warning
    of that module is ignored; every other warning still shows."""
    config.addinivalue_line(
        "filterwarnings",
        "ignore:'asyncio.iscoroutinefunction' is deprecated:DeprecationWarning:cached_property",
    )


def runs(n):
    """A stateful suite number of random sequences: n, or NOX_DEEP when
    it is larger (the deep profile, nightly: NOX_DEEP=5000)."""
    return max(n, int(os.environ.get("NOX_DEEP", "0")))


_DEPLOYERS = {}


def nox_load(path, *args, **kwargs):
    """boa.load with the compile kept: each source compiles once per process
    (boa.load_partial) and every later deployment reuses it, so a stateful
    run that deploys per example does not compile and keep a copy per
    example."""
    key = os.path.realpath(path)
    if key not in _DEPLOYERS:
        _DEPLOYERS[key] = boa.load_partial(path)
    return _DEPLOYERS[key].deploy(*args, **kwargs)


def load(name, *args):
    return nox_load(os.path.join(HERE, "harness", name), *args)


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

class Fresh(RuleBasedStateMachine):
    """A stateful suite whose every run starts and ends in a titanoboa anchor:
    what a run deploys and writes is dropped when it ends, so a deep run
    (NOX_DEEP) holds one run of state at a time instead of all of them."""

    # What titanoboa keeps beside the chain state: the contracts and code it
    # has seen and its hash and storage traces. A run restores them too.
    KEPT = ("_contracts", "_code_registry", "sha3_trace", "sstore_trace")

    def __init__(self):
        env = boa.env
        self._kept = {n: dict(getattr(env, n)) for n in self.KEPT
                      if isinstance(getattr(env, n, None), dict)}
        self._fresh = env.anchor()
        self._fresh.__enter__()
        super().__init__()

    def teardown(self):
        self._fresh.__exit__(None, None, None)
        for name, before in self._kept.items():
            now = getattr(boa.env, name)
            now.clear()
            now.update(before)
