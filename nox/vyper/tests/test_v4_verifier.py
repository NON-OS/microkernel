# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""NoxV4Verifier with NoxV4Openings, end to end on the three attestation
proofs v4 pins: each verifies under its words and the pinned image; the
proof with any sampled byte changed, cut short or extended, another proof
words, a changed word and a changed image are each refused. The verifier
releases no funds, which its constant says."""

import os
import random

import boa
import pytest

from conftest import SRC
from test_v4_header import VEC, vector

KINDS = ["kernel", "capsule", "bootloader"]
with open(os.path.join(VEC, "attest-program.bin"), "rb") as f:
    IMAGE = f.read()


@pytest.fixture(scope="module")
def v():
    o = boa.load(os.path.join(SRC, "NoxV4Openings.vy"))
    return boa.load(os.path.join(SRC, "NoxV4Verifier.vy"), o.address)


@pytest.mark.parametrize("kind", KINDS)
def test_each_pinned_proof_verifies(v, kind):
    proof, words = vector(kind)
    assert v.verify(proof, words, IMAGE)


def test_gas_end_to_end(v):
    proof, words = vector("kernel")
    v.verify(proof, words, IMAGE)
    g = v._computation.get_gas_used()
    print(f"verify of a {len(proof)}-byte proof: {g} gas, calldata excluded; "
          f"calldata {len(proof) + len(IMAGE)} bytes more")


def test_it_releases_no_funds(v):
    assert v.RELEASES_FUNDS() is False


def test_it_needs_a_contract_for_its_openings():
    with boa.reverts("openings"):
        boa.load(os.path.join(SRC, "NoxV4Verifier.vy"), boa.env.generate_address("eoa"))


@pytest.mark.parametrize("kind", KINDS)
def test_a_changed_byte_anywhere_is_refused(v, kind):
    proof, words = vector(kind)
    rnd = random.Random(kind)
    for at in sorted(rnd.sample(range(len(proof)), 40)) + [0, 39, 40, len(proof) - 1]:
        bad = bytearray(proof)
        bad[at] ^= 1 << rnd.randrange(8)
        with boa.reverts():
            v.verify(bytes(bad), words, IMAGE)


def test_a_cut_or_extended_proof_is_refused(v):
    proof, words = vector("capsule")
    for bad in (proof[:-1], proof[:-32], proof + b"\x00"):
        with boa.reverts():
            v.verify(bad, words, IMAGE)


def test_other_words_or_another_image_are_refused(v):
    proof, words = vector("bootloader")
    with boa.reverts():
        v.verify(proof, vector("kernel")[1], IMAGE)
    for k in range(9):
        w = list(words)
        w[k] ^= 1
        with boa.reverts():
            v.verify(proof, w, IMAGE)
    img = bytearray(IMAGE)
    img[1000] ^= 1
    with boa.reverts("program"):
        v.verify(proof, words, bytes(img))
