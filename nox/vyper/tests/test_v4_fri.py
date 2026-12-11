# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""The radix-8 FRI query checks (src/v4_fri.vy) on the three attestation
proofs, against a Python mirror of the fold check of v4 (tests/v4_fri.py): the
proofs pass under the challenges v4 draws; a changed fold challenge, a
changed position, and a changed value in a fold group or the final layer
are refused exactly where the mirror refuses."""

import boa
import pytest
from hypothesis import HealthCheck, given, settings, strategies as st

from conftest import load
from gas_fresh import cold
from test_v4_header import vector
from v4_fri import check
from v4_transcript import replay
from v4_wire import P, decode

KINDS = ["kernel", "capsule", "bootloader"]


@pytest.fixture(scope="module")
def h():
    return load("v4_fri_harness.vy")


def under(h, proof, words, folds, positions):
    L = decode(proof, 33, 8, True)
    if check(proof, L, folds, positions):
        assert h.fri_under(proof, words, [list(f) for f in folds], positions)
        return True
    with boa.reverts("fri"):
        h.fri_under(proof, words, [list(f) for f in folds], positions)
    return False


@pytest.mark.parametrize("kind", KINDS)
def test_the_proofs_fold_to_their_final_layer(h, kind):
    proof, words = vector(kind)
    assert h.fri_attest(proof, words)
    r = replay(proof, words)
    assert under(h, proof, words, r["folds"], r["positions"])


def test_gas_of_the_folds(h):
    proof, words = vector("kernel")
    with cold():
        h.replay_attest(proof, words)
    base = h._computation.get_gas_used()
    with cold():
        h.fri_attest(proof, words)
    full = h._computation.get_gas_used()
    print(f"FRI query checks of a {len(proof)}-byte proof: {full - base} gas over the "
          "transcript, calldata excluded")


@pytest.mark.parametrize("kind", KINDS)
def test_a_changed_challenge_or_position_is_refused(h, kind):
    proof, words = vector(kind)
    r = replay(proof, words)
    for m in range(3):
        for lane in range(2):
            folds = [list(f) for f in r["folds"]]
            folds[m][lane] = (folds[m][lane] + 1) % P
            assert not under(h, proof, words, folds, r["positions"])
    pos = list(r["positions"])
    pos[7] ^= 1
    assert not under(h, proof, words, r["folds"], pos)


@settings(max_examples=40, deadline=None, suppress_health_check=[HealthCheck.function_scoped_fixture])
@given(kind=st.sampled_from(KINDS), final=st.booleans(), off=st.integers(0, 10**6), bit=st.integers(0, 62))
def test_a_changed_value_is_refused_as_the_mirror_refuses(h, kind, final, off, bit):
    proof, words = vector(kind)
    L = decode(proof, 33, 8, True)
    r = replay(proof, words)
    if final:
        at = L["final"][0] + 4 + 8 * (off % (2 * L["final"][1]))
    else:
        at = L["fri_queries"][0] + 8 * (off % (L["n_q"] * L["n_layers"] * 16))
    bad = bytearray(proof)
    w = int.from_bytes(bad[at:at + 8], "little") ^ (1 << bit)
    if w >= P:
        return
    bad[at:at + 8] = w.to_bytes(8, "little")
    bad = bytes(bad)
    under(h, bad, words, r["folds"], r["positions"])
