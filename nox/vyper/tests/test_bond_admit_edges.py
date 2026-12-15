# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""NoxMachineBond registration at its edges: a reference block exactly 256
blocks back, a zero owner or a zero operator alone, the slot each machine
takes, the fields a new machine starts with, and the attestation number
its first posture is logged under."""

import boa
import pytest

from bond_kit import MIN_BOND, POSTURE, ZERO_ADDRESS, Kit


@pytest.fixture
def k(token):
    return Kit(token)


def send(k, i, ref, operator=None, owner=None):
    op = k.ops[i].public_key.to_checksum_address()
    operator = op if operator is None else operator
    owner = op if owner is None else owner
    k.token.mint(op, MIN_BOND)
    with boa.env.prank(op):
        k.token.approve(k.b.address, MIN_BOND)
    q, r, s = k.signed_quote(i, operator, ref)
    with boa.env.prank(op):
        return k.b.register(k.registration(i, operator, owner, ref), POSTURE, q, r, s, MIN_BOND)


def test_a_reference_block_256_back_is_taken(k):
    mid = send(k, 0, boa.env.evm.patch.block_number - 256)
    assert k.b.machineOf(mid)[3] == 1


@pytest.mark.parametrize("field", ["operator", "owner"])
def test_a_zero_operator_or_owner_alone_is_refused(k, field):
    with boa.reverts("zero address"):
        send(k, 0, boa.env.evm.patch.block_number - 1, **{field: ZERO_ADDRESS})


def test_each_machine_takes_the_next_slot_and_starts_clear(k):
    a = k.register(0)
    logs = [x for x in k.b.get_logs() if type(x).__name__ == "PostureAttested"]
    b = k.register(1)
    assert [x.attestation for x in logs] == [0]
    assert (k.b.machineOf(a)[1], k.b.machineOf(b)[1]) == (1, 2)
    m = k.b.machineOf(a)
    assert (m[4], m[10]) == (0, 0)
