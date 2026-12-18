# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""The format-7 decoder (src/v4_decode.vy) against a Python mirror of
nox_verify the reader of v4 (tests/v4_wire.py) on the three attestation proofs:
the same section offsets and counts, and the same refusals under
truncation, extension, inflated counts and fuzzed bytes. A word of p is
refused wherever it stands in a field array, and a proof cut inside a
count word is refused as an encoding."""

import boa
import pytest
from hypothesis import HealthCheck, given, settings, strategies as st

from conftest import load
from gas_fresh import cold
from test_v4_header import vector
from v4_wire import P, decode

BASE = 100  # 4 selector bytes, two head words, the proof length word
KINDS = ["kernel", "capsule", "bootloader"]


@pytest.fixture(scope="module")
def h():
    return load("v4_decode_harness.vy")


def oracle(proof):
    return decode(proof, 33, 8, True)


def run(h, proof, words):
    L = h.decode_attest(proof, words)
    return {
        "perm_root": L[0] - BASE, "region_width": L[1], "trace_root": L[2] - BASE,
        # The oracle gives the count word of a counted field array; Vyper its data.
        "comp_root": L[3] - BASE, "ood": (L[4] - BASE - 4, L[5]), "roots": (L[6] - BASE, L[7]),
        "final": (L[8] - BASE - 4, L[9]), "fri_queries": (L[10] - BASE, L[11]),
        "pow": L[12] - BASE, "queries": (L[14] - BASE, L[13]),
        "periodic_z": (L[15] - BASE - 4, L[16]), "deep_nonce": L[17] - BASE,
        "openings": L[18] - BASE,
        "streams": [(L[19][s] - BASE - 4, L[20][s]) for s in range(L[7] + 4)],
        "n_layers": L[7], "n_q": L[11],
    }


@pytest.mark.parametrize("kind", KINDS)
def test_layout_matches_the_rust_reader(h, kind):
    proof, words = vector(kind)
    want = oracle(proof)
    got = run(h, proof, words)
    for key in got:
        assert got[key] == want[key], key


def test_truncated_or_extended_is_refused(h):
    proof, words = vector("kernel")
    for bad in (proof[:-1], proof[:-32], proof + b"\x00", proof[:1000]):
        assert oracle(bad) is None
        with boa.reverts("encoding"):
            h.decode_attest(bad, words)


def test_inflated_counts_and_words_are_refused(h):
    proof, words = vector("capsule")
    want = oracle(proof)
    at = want["ood"][0]  # the OOD count word
    for value in (want["ood"][1] + 1, 2**32 - 1):
        bad = bytearray(proof)
        bad[at:at + 4] = value.to_bytes(4, "little")
        assert oracle(bytes(bad)) is None
        with boa.reverts("encoding"):
            h.decode_attest(bytes(bad), words)
    bad = bytearray(proof)
    first = want["final"][0] + 4  # the first word of the final layer
    bad[first:first + 8] = P.to_bytes(8, "little")
    assert oracle(bytes(bad)) is None
    with boa.reverts("encoding"):
        h.decode_attest(bytes(bad), words)



def test_a_word_of_p_is_refused_at_any_place_in_a_field_array(h):
    proof, words = vector("capsule")
    at, n = oracle(proof)["final"]
    for k in (1, 2 * n - 1):  # the second word and the last
        bad = bytearray(proof)
        bad[at + 4 + 8 * k:at + 12 + 8 * k] = P.to_bytes(8, "little")
        assert oracle(bytes(bad)) is None
        with boa.reverts("encoding"):
            h.decode_attest(bytes(bad), words)


def test_a_proof_cut_inside_a_count_word_is_refused(h):
    proof, words = vector("kernel")
    at = oracle(proof)["final"][0]
    for cut in range(at, at + 4):
        assert oracle(proof[:cut]) is None
        with boa.reverts("encoding"):
            h.decode_attest(proof[:cut], words)

def test_gas_of_decoding(h):
    proof, words = vector("kernel")
    with cold():
        h.decode_attest(proof, words)
    print(f"header and decode of a {len(proof)}-byte proof: "
          f"{h._computation.get_gas_used()} gas, calldata excluded")


@settings(max_examples=40, deadline=None, suppress_health_check=[HealthCheck.function_scoped_fixture])
@given(at=st.integers(40, 22000), value=st.integers(0, 255), kind=st.sampled_from(KINDS))
def test_fuzzed_bytes_refused_exactly_when_rust_refuses(h, at, value, kind):
    proof, words = vector(kind)
    bad = bytearray(proof)
    bad[at] = value
    bad = bytes(bad)
    want = oracle(bad)
    if want is None:
        with boa.reverts("encoding"):
            h.decode_attest(bad, words)
    else:
        got = run(h, bad, words)
        for key in got:
            assert got[key] == want[key], key
