# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""E11: every fee is exactly 50% work, 20% creators, 30% team, to the wei.
The Vyper split is compared with the Lean specification on fuzzed amounts
across the whole uint256 range and on every boundary."""

from hypothesis import HealthCheck, given, settings, strategies as st

import spec

U256 = st.integers(min_value=0, max_value=2**256 - 1)
# The split is pure, so one harness serves every generated input.
PURE = [HealthCheck.function_scoped_fixture]
EDGES = [0, 1, 9, 10, 11, 99, 100, 101, 10**18, 2**255, 2**256 - 10, 2**256 - 1]


def check(ledger, amount):
    fee, work, creators, team = ledger.split(amount)
    assert (fee, work, creators, team) == spec.split(amount)
    assert work + creators + team == fee
    assert 10 * fee <= amount < 10 * (fee + 1)
    assert 10 * team <= 3 * fee < 10 * team + 10
    assert 10 * creators <= 2 * fee < 10 * creators + 10
    assert 5 * fee <= 10 * work <= 5 * fee + 18
    if fee % 10 == 0:
        assert (10 * work, 10 * creators, 10 * team) == (5 * fee, 2 * fee, 3 * fee)


def test_edges(ledger):
    for amount in EDGES:
        check(ledger, amount)


@settings(max_examples=5000, deadline=None, suppress_health_check=PURE)
@given(amount=U256)
def test_split_matches_spec(ledger, amount):
    check(ledger, amount)


@settings(max_examples=2000, deadline=None, suppress_health_check=PURE)
@given(amount=st.integers(min_value=0, max_value=10**30))
def test_split_matches_spec_small(ledger, amount):
    check(ledger, amount)
