# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""The OS derives the id a key registers under after each not-genuine TPM
verdict, and the quote nonce bound to it, itself
(userland/nonos_nox_work/src/machine.rs); its output for one key is
userland/nonos_nox_work/tests/fixtures/machine_ids.txt. Here the compiled
bond is taken through two such verdicts on that key and must answer the
same three ids from machineIdOf, and the nonce in the file must be the one
bond_kit binds every accepted quote to. Between the verdicts the key
registers under the id read, so the nonce form is the one the bond
checks."""

import os

import boa
import pytest

from bond_kit import Kit, challenge

FIXTURE = os.path.join(os.path.dirname(__file__), "..", "..", "..", "userland", "nonos_nox_work",
                       "tests", "fixtures", "machine_ids.txt")
EK = b"\x77" * 32


@pytest.fixture
def tpm():
    return boa.env.generate_address("tpm-challenge")


def test_the_ids_and_the_nonce_of_the_os_are_those_of_the_bond(token, tpm):
    k = Kit(token, tpm_challenge=tpm)
    k.eks[0] = k.eks[1] = EK  # key 1 is a fake under the hash of TPM 0
    with open(FIXTURE) as f:
        want = dict(line.split(" ", 1) for line in f.read().splitlines())
    assert list(want) == ["machine_id_0", "machine_id_1", "machine_id_2", "quote_nonce_1"]
    prover = boa.env.generate_address("challenger")
    got = {"machine_id_0": k.b.machineIdOf(EK)}
    assert k.register(1) == got["machine_id_0"]
    with boa.env.prank(tpm):
        k.b.slashFor(got["machine_id_0"], prover)
    got["machine_id_1"] = k.b.machineIdOf(EK)
    # The quote of the real key is bound to the id read, and is accepted.
    assert k.register(0) == got["machine_id_1"]
    with boa.env.prank(tpm):
        k.b.slashFor(got["machine_id_1"], prover)
    got["machine_id_2"] = k.b.machineIdOf(EK)
    assert len(set(got.values())) == 3
    got["quote_nonce_1"] = challenge(31_337, "0x" + "5f" * 20, got["machine_id_1"],
                                     "0x" + "aa" * 20, 26_550_770, b"\xee" * 32)
    assert {name: value.hex() for name, value in got.items()} == want
