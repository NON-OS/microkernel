# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""NoxV4Verifier with NoxV4Openings, end to end on the three attestation
proofs v4 pins: each verifies under its words and the pinned image; the
proof with any sampled byte changed, cut short or extended, another proof
words, a changed word and a changed image are each refused. A proof under
40 bytes or an image of another length is refused as a length; a proof
of exactly 40 bytes passes that check and is refused as an encoding. The
verifier releases no funds, which its constant says."""

import os
import random
import re
import subprocess

import boa
import pytest
from eth_hash.auto import keccak

from conftest import SRC, nox_load
from gas_fresh import cold
from test_v4_header import VEC, vector

KINDS = ["kernel", "capsule", "bootloader"]
with open(os.path.join(VEC, "attest-program.bin"), "rb") as f:
    IMAGE = f.read()


@pytest.fixture(scope="module")
def v():
    o = nox_load(os.path.join(SRC, "NoxV4Openings.vy"))
    return nox_load(os.path.join(SRC, "NoxV4Verifier.vy"), o.address)


@pytest.mark.parametrize("kind", KINDS)
def test_each_pinned_proof_verifies(v, kind):
    proof, words = vector(kind)
    assert v.verify(proof, words, IMAGE)


def test_gas_end_to_end(v):
    proof, words = vector("kernel")
    with cold():
        v.verify(proof, words, IMAGE)
    g = v._computation.get_gas_used()
    print(f"verify of a {len(proof)}-byte proof: {g} gas, calldata excluded; "
          f"calldata {len(proof) + len(IMAGE)} bytes more")


def test_it_releases_no_funds(v):
    """The funds gate follows from the provable bits of the point, 78, below the
    100 the release requires; nothing can switch it."""
    assert v.PROVABLE_BITS() == 78 and v.FUNDS_THRESHOLD_BITS() == 100
    assert v.RELEASES_FUNDS() is False


def test_it_needs_a_contract_for_its_openings():
    with boa.reverts("openings"):
        nox_load(os.path.join(SRC, "NoxV4Verifier.vy"), boa.env.generate_address("eoa"))


def test_it_takes_only_the_pinned_openings_code():
    """The pinned hash is that of NoxV4Openings as compiled here; any other
    contract at the address, even one answering True to every check, is
    refused at deployment."""
    out = subprocess.run(["vyper", "-p", SRC, "-f", "bytecode_runtime",
                          os.path.join(SRC, "NoxV4Openings.vy")],
                         capture_output=True, text=True, check=True).stdout.strip()
    with open(os.path.join(SRC, "NoxV4Verifier.vy")) as f:
        pinned = re.search(r"OPENINGS_CODEHASH: constant\(bytes32\) = 0x([0-9a-f]{64})", f.read())
    assert keccak(bytes.fromhex(out[2:])).hex() == pinned.group(1)
    yes = boa.loads(
        "@external\n@view\ndef check(proof: Bytes[131072], L: uint256[43], b: uint256,"
        " f: uint256[2][3], p: uint256[26]) -> bool:\n    return True\n")
    with boa.reverts("openings"):
        nox_load(os.path.join(SRC, "NoxV4Verifier.vy"), yes.address)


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


def test_the_length_check_holds_the_proof_and_the_image(v):
    proof, words = vector("kernel")
    with boa.reverts("length"):
        v.verify(proof[:39], words, IMAGE)
    with boa.reverts("encoding"):
        v.verify(proof[:40], words, IMAGE)
    for img in (IMAGE[:-1], IMAGE + b"\x00"):
        with boa.reverts("length"):
            v.verify(proof, words, img)
