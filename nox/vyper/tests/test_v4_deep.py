# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""The DEEP consistency check (src/v4_deep.vy) on the three attestation
proofs, with the value of the composition at z v4 computes
(tests/vectors/v4/comp_z.json), against a Python mirror of v4 check
(tests/v4_deep.py) that sums term by term with inverses, as v4 does. A
FRI value off only in the second coordinate of the checked equation is
refused."""

import json
import os

import boa
import pytest
from hypothesis import HealthCheck, given, settings, strategies as st

from conftest import load
from gas_fresh import cold
from test_v4_header import VEC, vector
from v4_deep import G, check, sub
from v4_fri import N, OMEGA, mul
from v4_transcript import replay
from v4_wire import P, decode

KINDS = ["kernel", "capsule", "bootloader"]
with open(os.path.join(VEC, "comp_z.json")) as f:
    COMP_Z = json.load(f)["comp_z"]


@pytest.fixture(scope="module")
def h():
    return load("v4_deep_harness.vy")


def run(h, proof, words, comp_z):
    L = decode(proof, 33, 8, True)
    r = replay(proof, words)
    if check(proof, L, r["deep"], tuple(r["z"]), tuple(comp_z), r["positions"]):
        assert h.deep_attest(proof, words, comp_z)
        return True
    with boa.reverts("deep"):
        h.deep_attest(proof, words, comp_z)
    return False


@pytest.mark.parametrize("kind", KINDS)
def test_each_query_is_the_deep_combination(h, kind):
    proof, words = vector(kind)
    assert run(h, proof, words, COMP_Z[kind])


def test_gas_of_the_deep_check(h):
    proof, words = vector("kernel")
    with cold():
        h.replay_attest(proof, words, COMP_Z["kernel"])
    base = h._computation.get_gas_used()
    with cold():
        h.deep_attest(proof, words, COMP_Z["kernel"])
    full = h._computation.get_gas_used()
    print(f"DEEP check of a {len(proof)}-byte proof: {full - base} gas over the "
          "transcript, calldata excluded")


@pytest.mark.parametrize("kind", KINDS)
def test_another_composition_value_is_refused(h, kind):
    proof, words = vector(kind)
    for lane in range(2):
        cz = list(COMP_Z[kind])
        cz[lane] = (cz[lane] + 1) % P
        assert not run(h, proof, words, cz)


@settings(max_examples=40, deadline=None, suppress_health_check=[HealthCheck.function_scoped_fixture])
@given(kind=st.sampled_from(KINDS), section=st.sampled_from(["row", "comp", "periodic", "fri"]),
       q=st.integers(0, 25), col=st.integers(0, 64), bit=st.integers(0, 62))
def test_a_changed_opening_is_refused_as_the_mirror_refuses(h, kind, section, q, col, bit):
    proof, words = vector(kind)
    L = decode(proof, 33, 8, True)
    w = L["queries"][1]
    row = L["queries"][0] + q * (8 * w + 16)
    at = {"row": row + 8 * (col % w), "comp": row + 8 * w + 8 * (col % 2),
          "periodic": L["openings"] + 8 * (q * 22 + col % 22),
          "fri": L["fri_queries"][0] + q * L["n_layers"] * 128 + 8 * (col % 16)}[section]
    bad = bytearray(proof)
    v = int.from_bytes(bad[at:at + 8], "little") ^ (1 << bit)
    if v >= P:
        return
    bad[at:at + 8] = v.to_bytes(8, "little")
    run(h, bytes(bad), words, COMP_Z[kind])


@pytest.mark.parametrize("kind", KINDS)
def test_a_value_off_only_in_the_second_coordinate_is_refused(h, kind):
    """The check compares want * d0 * d1 with the cleared sum, both in Fp2.
    Adding (-7 D1, D0) to want, with D = d0 d1, leaves the first coordinate
    of that product as it was and moves the second by the norm of D."""
    proof, words = vector(kind)
    L = decode(proof, 33, 8, True)
    r = replay(proof, words)
    z, p = tuple(r["z"]), r["positions"][0]
    x = (7 * pow(OMEGA, p, P) % P, 0)
    d = mul(sub(x, z), sub(x, mul(z, (G, 0))))
    at = L["fri_queries"][0] + 16 * (p // (N >> 3))
    rd = lambda o: int.from_bytes(proof[o:o + 8], "little")
    shifted = ((rd(at) - 7 * d[1]) % P, (rd(at + 8) + d[0]) % P)
    bad = proof[:at] + b"".join(v.to_bytes(8, "little") for v in shifted) + proof[at + 16:]
    assert not run(h, bad, words, COMP_Z[kind])
