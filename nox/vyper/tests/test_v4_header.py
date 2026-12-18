# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""The v4 header checks (src/v4_header.vy) against the three attestation
proofs nox_verify v4 pins: provenance, acceptance, each refusal in
nox_verify order, a proof at either end of the length the header takes,
and fuzzed headers."""

import json
import os

import boa
import pytest
from eth_utils import keccak
from hypothesis import HealthCheck, given, settings, strategies as st

from conftest import HERE, load
from gas_fresh import cold

VEC = os.path.join(HERE, "vectors", "v4")
P = 2**64 - 2**32 + 1
PINNED = {
    "kernel": "c9dd904d7b5b73bf2cb74598a1839d47a37f7ae1e3b3cccb8db76dd8fb1e47f6",
    "capsule": "1cb0a2cb60ec50d2ccfe2071a2d11d3e2da43ea4f371ac3dddd82a0e9778ec60",
    "bootloader": "d61d18245d842ce8f0011aa3996ce4de6246577e5da0918c349781e10a87010b",
}
PROGRAM = "a74b431badf6a9abaa818977b89d2571d2695239aba636464cfcebf0e94b08c1"
PARAMS = bytes.fromhex("ca819110ed337eeeb9dfa3282d9c0a6c37e5e6eabb45170c2158be0c12117f89")


def vector(kind):
    with open(os.path.join(VEC, f"attest-{kind}.proof.bin"), "rb") as f:
        proof = f.read()
    with open(os.path.join(VEC, f"attest-{kind}.publics.json")) as f:
        words = json.load(f)["publics"]
    return proof, words


@pytest.fixture(scope="module")
def h():
    return load("v4_header_harness.vy")


@pytest.mark.parametrize("kind", sorted(PINNED))
def test_vectors_are_the_pinned_proofs(kind):
    proof, _ = vector(kind)
    assert keccak(proof).hex() == PINNED[kind]


def test_the_program_image_is_the_pinned_one():
    with open(os.path.join(VEC, "attest-program.bin"), "rb") as f:
        image = f.read()
    assert len(image) == 3780 and keccak(image).hex() == PROGRAM


@pytest.mark.parametrize("kind", sorted(PINNED))
def test_pinned_proofs_pass_the_header(h, kind):
    proof, words = vector(kind)
    assert h.check_attest(proof, words) == PARAMS


def test_each_refusal(h):
    proof, words = vector("kernel")
    with boa.reverts("length"):
        h.check_attest(proof[:39], words)
    for at, name in [(0, "magic"), (4, "format"), (6, "protocol"), (8, "params"), (39, "params end")]:
        bad = bytearray(proof)
        bad[at] ^= 1
        with boa.reverts("header"):
            h.check_attest(bytes(bad), words)
    with boa.reverts("publics"):
        h.check_attest(proof, words[:8])
    with boa.reverts("publics"):
        h.check_attest(proof, words + [0])
    with boa.reverts("publics"):
        h.check_attest(proof, words[:8] + [P])
    with pytest.raises(Exception):
        h.check_attest(proof + b"\x00" * (131072 - len(proof) + 1), words)



def test_the_header_takes_a_proof_of_40_bytes_and_of_131072(h):
    proof, words = vector("kernel")
    assert h.check_attest(proof[:40], words) == PARAMS
    assert h.check_attest(proof + b"\x00" * (131072 - len(proof)), words) == PARAMS

def test_gas_of_a_header_check(h):
    proof, words = vector("kernel")
    with cold():
        h.check_attest(proof, words)
    gas = h._computation.get_gas_used()
    print(f"header check with a {len(proof)}-byte proof: {gas} gas, calldata excluded")
    assert gas > 0


@settings(max_examples=400, deadline=None, suppress_health_check=[HealthCheck.function_scoped_fixture])
@given(at=st.integers(0, 39), mask=st.integers(1, 255))
def test_any_header_byte_changed_is_refused(h, at, mask):
    proof, words = vector("capsule")
    bad = bytearray(proof)
    bad[at] ^= mask
    with boa.reverts("header"):
        h.check_attest(bytes(bad), words)
