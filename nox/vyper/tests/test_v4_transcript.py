# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""The format-7 transcript (src/v4_transcript.vy) on the three attestation
proofs, against a Python mirror (tests/v4_transcript.py) that reproduces,
state for state, the transcript v4 itself logged for each proof
(tests/vectors/v4/transcript.json): the same challenges, the same DEEP
coefficients, and the positions the verifier of v4 draws. A nonce one
bit short of its grind is refused, and so is each count of the
statement wrong alone."""

import json
import os

import boa
import pytest
from eth_utils import keccak
from hypothesis import HealthCheck, given, settings, strategies as st

from conftest import load
from gas_fresh import cold
from test_v4_header import VEC, vector
from v4_transcript import CHUNK_BITS, CHUNKS, replay
from v4_wire import decode

KINDS = ["kernel", "capsule", "bootloader"]
with open(os.path.join(VEC, "transcript.json")) as f:
    EVENTS = json.load(f)["events"]
with open(os.path.join(VEC, "positions.json")) as f:
    POS = json.load(f)["positions"]


@pytest.fixture(scope="module")
def h():
    return load("v4_transcript_harness.vy")


def flat(r):
    return [r["beta"], r["gamma"], r["alpha"], r["z"], r["deep"], r["folds"], r["positions"]]


def check(h, proof, words):
    want = replay(proof, words)
    if want is None:
        with boa.reverts("grind"):
            h.replay_attest(proof, words)
        return None
    got = h.replay_attest(proof, words)
    assert [list(map(list, x)) if x and isinstance(x[0], (list, tuple)) else list(x) for x in got] \
        == flat(want)
    return want


@pytest.mark.parametrize("kind", KINDS)
def test_the_mirror_is_v4_state_for_state(kind):
    proof, words = vector(kind)
    r = replay(proof, words)
    assert r["log"] == [(int(t, 16), bytes.fromhex(s)) for t, s in EVENTS[kind] if t != "00"]
    assert r["positions"] == POS[kind]


@pytest.mark.parametrize("kind", KINDS)
def test_the_challenges_are_v4s(h, kind):
    proof, words = vector(kind)
    assert check(h, proof, words)["positions"] == POS[kind]


def test_gas_of_the_transcript(h):
    proof, words = vector("kernel")
    with cold():
        h.decode_attest(proof, words)
    base = h._computation.get_gas_used()
    with cold():
        h.replay_attest(proof, words)
    full = h._computation.get_gas_used()
    print(f"transcript of a {len(proof)}-byte proof: {full - base} gas over decoding, "
          "calldata excluded")


@pytest.mark.parametrize("kind", KINDS)
def test_every_nonce_is_held_to_its_bits(h, kind):
    proof, words = vector(kind)
    L = decode(proof, 33, 8, True)
    for at in [L["deep_nonce"]] + [L["pow"] + 8 * k for k in range(CHUNKS + L["n_layers"])]:
        bad = bytearray(proof)
        bad[at + 7] ^= 0x80
        bad = bytes(bad)
        assert replay(bad, words) is None
        with boa.reverts("grind"):
            h.replay_attest(bad, words)


# Found by search for the kernel vector: its lane before the last chunk
# grind has 24 leading zero bits, one short of CHUNK_BITS. A later grind
# cannot catch a looser check here, so only this nonce tells them apart.
ONE_BIT_SHORT = bytes.fromhex("b967e00000000000")


def test_a_nonce_one_bit_short_of_the_last_grind_is_refused(h):
    proof, words = vector("kernel")
    at = decode(proof, 33, 8, True)["pow"] + 8 * (CHUNKS - 1)
    log = replay(proof, words)["log"]
    last = max(i for i, (tag, _) in enumerate(log) if tag == 5)
    lane = int.from_bytes(keccak(b"\x05" + log[last - 1][1] + ONE_BIT_SHORT)[:8], "little")
    assert lane.bit_length() == 64 - (CHUNK_BITS - 1)
    bad = proof[:at] + ONE_BIT_SHORT + proof[at + 8:]
    assert replay(bad, words) is None
    with boa.reverts("grind"):
        h.replay_attest(bad, words)


@pytest.mark.parametrize("field, count", [("n_ood", 66), ("n_periodic", 22), ("n_layers", 3),
                                          ("n_final", 256), ("n_q", 26)])
def test_each_statement_count_alone_is_held_to_its_value(h, field, count):
    proof, words = vector("kernel")
    want = h.replay_attest(proof, words)
    assert h.replay_with_count(proof, words, field, count) == want
    for wrong in (count - 1, count + 1):
        with boa.reverts("shape"):
            h.replay_with_count(proof, words, field, wrong)


def test_a_changed_public_word_is_refused_as_v4_refuses(h):
    proof, words = vector("capsule")
    assert check(h, proof, words[:-1] + [words[-1] + 1]) is None


@settings(max_examples=40, deadline=None, suppress_health_check=[HealthCheck.function_scoped_fixture])
@given(kind=st.sampled_from(KINDS), section=st.sampled_from(
    ["trace_root", "perm_root", "comp_root", "ood", "periodic_z", "roots", "final"]),
    off=st.integers(0, 4095), bit=st.integers(0, 7))
def test_a_changed_absorb_is_refused_as_v4_refuses(h, kind, section, off, bit):
    proof, words = vector(kind)
    L = decode(proof, 33, 8, True)
    at = L[section][0] if isinstance(L[section], tuple) else L[section]
    if section in ("ood", "periodic_z", "final"):
        at, size = at + 4, 16 * L[section][1]
    else:
        size = 32 * (L["n_layers"] if section == "roots" else 1)
    bad = bytearray(proof)
    bad[at + off % size] ^= 1 << bit
    bad = bytes(bad)
    if decode(bad, 33, 8, True) is None:
        return
    check(h, bad, words)
