# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""Repeated challenges against a release most machines run (review R1). A
claim that counted when it was challenged keeps counting until a
refutation lands, so a challenge alone never stops its machines; and a
failed jury burns the challenger fee and returns only the stake, so each
challenge costs its fee. Here nine machines attest the release, which
leaves one machine for a jury that excludes them: every draw fails."""

import boa
from eth_abi import encode
from eth_hash.auto import keccak

from bond_kit import MIN_BOND, POSTURE
from jury_kit import mine_with_hashes
from test_nox_deploy import DAY, FEE, JN, STAKE, deploy, feed, op, starve
from mix_kit import draw as mix_draw

ZERO = b"\x00" * 32
NEW = b"\x22" * 32


def majority_release():
    k = deploy(JN)
    mids = [k.register(i, 10 * MIN_BOND, anchor=ZERO) for i in range(JN)]
    boa.env.time_travel(seconds=7 * DAY)
    for m in mids:
        k.b.warm(m)
    release = k.release_of(NEW)
    with boa.env.prank(op(k, JN - 1)):
        anchor = k.reg.publish(b"\x51" * 32, b"\x52" * 32, release)
    for i in range(9):
        with boa.env.prank(op(k, i)):
            k.reg.attest(anchor, mids[i], release)
    boa.env.time_travel(seconds=7 * DAY + 1)
    assert k.reg.reproduced(anchor, release)
    for i in range(9):
        ref = boa.env.evm.patch.block_number - 1
        q, r, s = k.signed_quote(i, op(k, i), ref, digest=NEW)
        with boa.env.prank(op(k, i)):
            k.b.reattest(mids[i], k.image_of(NEW), anchor, ref, POSTURE, q, r, s)
    return k, mids, anchor, release


def test_a_release_rollout_of_nine_reattests_in_one_epoch_keeps_the_jury_ready():
    """Nine machines move off the genesis release onto a new one within one
    epoch: a move off a genesis release is no loss, so the count stays 25
    and new jury work is still taken (review J2)."""
    k, mids, _, release = majority_release()
    assert all(k.b.machineOf(m)[8] == release for m in mids[:9])
    assert k.jury.drawCount() == 25 and k.jury.juryReady() and k.b.juryReady()


def test_repeated_challenges_keep_the_machines_active_and_each_costs_its_fee():
    k, mids, anchor, release = majority_release()
    challenger = boa.env.generate_address("challenger")
    k.token.mint(challenger, 3 * (FEE + STAKE))
    with boa.env.prank(challenger):
        k.token.approve(k.reg.address, 3 * (FEE + STAKE))
    supply = k.token.totalSupply()
    for n in range(1, 4):
        with boa.env.prank(challenger):
            jid = k.reg.challenge(anchor, release)
        assert k.reg.reproduced(anchor, release), "a challenge alone stops nothing"
        assert all(k.b.isActive(m) for m in mids[:9])
        locked = starve(k, mids[9:15])
        mine_with_hashes(6)
        mix_draw(k.jury, jid)
        feed(k, locked)
        cid = keccak(encode(["bytes32", "bytes32"], [anchor, release]))
        assert k.reg.claimOf(cid)[2] == 1, "the failed jury reopened the claim"
        assert k.reg.credit(challenger) == n * STAKE, "the stake comes back, the fee does not"
        assert k.token.totalSupply() == supply - n * FEE, "the fee is burned"
    assert all(k.b.isActive(m) for m in mids[:9])
