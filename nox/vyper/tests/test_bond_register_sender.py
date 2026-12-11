# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""Only the operator the quote binds sends a registration (review B1). A
watcher who copies a pending registration and sends it first under another
owner is refused, and the operator then registers its machine for the
owner it chose. Before this rule the copy landed, owned the machine, and
after its exit the machine id was CLOSED for good."""

import boa
import pytest

from bond_kit import MIN_BOND, POSTURE, Kit, proof


@pytest.fixture
def k(token):
    return Kit(token)


def test_a_copied_registration_under_another_owner_is_refused(k):
    op = k.ops[0].public_key.to_checksum_address()
    owner = boa.env.generate_address("owner")
    watcher = boa.env.generate_address("watcher")
    ref = boa.env.evm.patch.block_number - 1
    q, r, s = k.signed_quote(0, op, ref)
    for who in (op, watcher):
        k.token.mint(who, MIN_BOND)
        with boa.env.prank(who):
            k.token.approve(k.b.address, MIN_BOND)
    copied = k.registration(0, op, watcher, ref)
    with boa.env.prank(watcher):
        with boa.reverts("not operator"):
            k.b.register(copied, POSTURE, q, r, s, proof(k.levels, 0), MIN_BOND)
    with boa.env.prank(owner):
        with boa.reverts("not operator"):
            k.b.register(k.registration(0, op, owner, ref), POSTURE, q, r, s,
                         proof(k.levels, 0), MIN_BOND)
    with boa.env.prank(op):
        mid = k.b.register(k.registration(0, op, owner, ref), POSTURE, q, r, s,
                           proof(k.levels, 0), MIN_BOND)
    assert k.b.ownerOf(mid) == owner and k.b.operatorOf(mid) == op
    assert k.token.balanceOf(watcher) == MIN_BOND, "the watcher paid nothing"
