# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""The composition at z (src/v4_program.vy, src/v4_compose.vy) on the three
attestation proofs, with the program image v4 pins
(tests/vectors/v4/attest-program.bin): the value v4 computes
(tests/vectors/v4/comp_z.json), and a Python mirror of the parse of v4, eval and
compose_ext (tests/v4_compose.py) under fuzzed challenges."""

import json
import os

import boa
import pytest
from hypothesis import HealthCheck, given, settings, strategies as st

from conftest import load
from gas_fresh import cold
from test_v4_header import VEC, vector
from v4_compose import compose, parse
from v4_wire import P, decode

KINDS = ["kernel", "capsule", "bootloader"]
with open(os.path.join(VEC, "attest-program.bin"), "rb") as f:
    IMAGE = f.read()
with open(os.path.join(VEC, "comp_z.json")) as f:
    COMP_Z = json.load(f)["comp_z"]
PROG = parse(IMAGE)


@pytest.fixture(scope="module")
def h():
    return load("v4_compose_harness.vy")


@pytest.mark.parametrize("kind", KINDS)
def test_the_composition_is_v4s(h, kind):
    proof, words = vector(kind)
    assert list(h.compose_attest(proof, words, IMAGE)) == COMP_Z[kind]


def test_gas_of_the_composition(h):
    proof, words = vector("kernel")
    with cold():
        h.replay_attest(proof, words, IMAGE)
    base = h._computation.get_gas_used()
    with cold():
        h.compose_attest(proof, words, IMAGE)
    full = h._computation.get_gas_used()
    print(f"composition at z: {full - base} gas over the transcript, calldata excluded")


def test_any_other_image_is_refused(h):
    proof, words = vector("kernel")
    for at in (0, 14, 500, len(IMAGE) - 1):
        bad = bytearray(IMAGE)
        bad[at] ^= 1
        with boa.reverts("program"):
            h.compose_attest(proof, words, bytes(bad))


fp = st.integers(0, P - 1)


@settings(max_examples=40, deadline=None, suppress_health_check=[HealthCheck.function_scoped_fixture])
@given(kind=st.sampled_from(KINDS), v=st.lists(fp, min_size=8, max_size=8))
def test_the_composition_matches_the_mirror(h, kind, v):
    proof, words = vector(kind)
    L = decode(proof, 33, 8, True)
    rd = lambda at: int.from_bytes(proof[at:at + 8], "little")
    o, n = L["ood"]
    frame = [(rd(o + 4 + 16 * i), rd(o + 12 + 16 * i)) for i in range(n)]
    po, pn = L["periodic_z"]
    per = [(rd(po + 4 + 16 * i), rd(po + 12 + 16 * i)) for i in range(pn)]
    beta, gamma, alpha, z = v[0:2], v[2:4], v[4:6], v[6:8]
    want = compose(PROG, frame, per, beta, gamma, tuple(alpha), tuple(z), words)
    assert tuple(h.compose_under(proof, words, IMAGE, beta, gamma, alpha, z)) == want
