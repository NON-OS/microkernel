# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""The edges of the slash paths in src/bond_slash.vy: the reason each path
logs, the state a slash leaves, a second slash of one machine, and the two
lies about an attestation a contradiction proves."""

import boa
import pytest

from bond_kit import MIN_BOND, Kit

SLASHED = 4
ZERO32 = b"\x00" * 32


@pytest.fixture
def k(token):
    return Kit(token)


def _slashes(k):
    return [(x.machineId, x.reason, x.prover, x.amount) for x in k.b.get_logs()
            if type(x).__name__ == "Slashed"]


def _changes(k):
    return [(x.machineId, x.bond, x.locked) for x in k.b.get_logs()
            if type(x).__name__ == "BondChanged"]


def test_an_equivocation_logs_reason_one_and_leaves_nothing(k):
    mid = k.register(0)
    s1, g1 = k.statement(0, body=b"\x01" * 32)
    s2, g2 = k.statement(0, body=b"\x02" * 32)
    with boa.env.prank(k.outside):
        k.b.proveEquivocation(s1, g1, s2, g2)
    assert _slashes(k) == [(mid, 1, k.outside, MIN_BOND)]
    assert _changes(k) == [(mid, 0, 0)]
    m = k.b.machineOf(mid)
    assert (m[3], m[9], m[10], m[11]) == (SLASHED, 0, 0, 0)
    with boa.reverts("nothing to slash"):
        k.b.proveEquivocation(s1, g1, s2, g2)


def test_a_contradiction_logs_reason_two(k):
    mid = k.register(0)
    st, sig = k.statement(0, attestation=5)
    with boa.env.prank(k.outside):
        k.b.proveContradiction(st, sig)
    assert _slashes(k) == [(mid, 2, k.outside, MIN_BOND)]


def test_a_slash_for_a_verdict_logs_reason_three_and_only_once(k):
    mid = k.register(0)
    with boa.env.prank(k.settlement):
        assert k.b.slashFor(mid, k.outside) == MIN_BOND
        assert _slashes(k) == [(mid, 3, k.outside, MIN_BOND)]
        with boa.reverts("nothing to slash"):
            k.b.slashFor(mid, k.outside)


def test_a_made_attestation_named_with_another_release_is_a_lie(k):
    mid = k.register(0)
    st, sig = k.statement(0, attestation=0, release=b"\x07" * 32)
    k.b.proveContradiction(st, sig)
    assert k.b.machineOf(mid)[3] == SLASHED


def test_the_next_attestation_is_not_made_even_with_an_empty_release(k):
    mid = k.register(0)
    st, sig = k.statement(0, attestation=k.b.machineOf(mid)[2], release=ZERO32)
    k.b.proveContradiction(st, sig)
    assert k.b.machineOf(mid)[3] == SLASHED
