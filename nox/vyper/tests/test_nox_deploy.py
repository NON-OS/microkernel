# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""The four NOX contracts as they are deployed: NoxMachineBond,
NoxWorkSettlement, NoxJury and NoxReleaseRegistry at addresses fixed in
advance, each constructor checking its pairing. Machines register with
real quotes on a genesis release; three attest a new release, which the
registry accepts after the window, and a fourth moves onto it; a challenge
of another release goes through the real jury, drawn from the bond
weights, and its refutation slashes the attesters through the registry;
when the genesis period ends only machines on an accepted release stay
active. The tokens of the bond match what it owes throughout."""

import os

import boa
from eth_abi import encode
from eth_hash.auto import keccak
from eth_keys import keys

import p256
from bond_kit import (CAP_CEILING, CAP_START, DIGEST, MIN_BOND, POSTURE, Kit, leaf,
                      set_history, tree)
from conftest import SRC, load
from jury_kit import mine_with_hashes
from market import JURY_FEE, next_address
from test_bond_tpm import quote

DAY = 86400
N = 10
FEE, STAKE = 10**17, 10**18


def deploy():
    p256.install()
    set_history()
    boa.env.time_travel(blocks=300)
    k = Kit.__new__(Kit)
    k.token = load("token.vy", 0)
    k.treasury = boa.env.generate_address("treasury")
    k.keys = [p256.keypair(200 + i) for i in range(N)]
    k.eks = [keccak(b"dek%d" % i) for i in range(N)]
    k.levels = tree([leaf(e, x, y) for e, (_, x, y) in zip(k.eks, k.keys)])
    k.ops = [keys.PrivateKey(keccak(b"dop%d" % i)) for i in range(N)]
    k.q = quote(b"\x00" * 32)
    k.image = k.image_of(DIGEST)
    k.release = k.release_of(DIGEST)
    check = boa.load(os.path.join(SRC, "NoxQuoteCheck.vy"))
    eoa = str(boa.env.eoa)
    bond_at, s_at, jury_at, reg_at = (next_address(eoa, i) for i in range(4))
    team = boa.env.generate_address("team")
    k.b = boa.load(os.path.join(SRC, "NoxMachineBond.vy"), k.token.address, k.treasury, s_at,
                   jury_at, reg_at, check.address, [], [k.levels[-1][0]], [k.release], MIN_BOND, CAP_START,
                   CAP_CEILING)
    k.s = boa.load(os.path.join(SRC, "NoxWorkSettlement.vy"), k.token.address, k.b.address,
                   jury_at, team, CAP_START, CAP_CEILING, JURY_FEE)
    k.jury = boa.load(os.path.join(SRC, "NoxJury.vy"), k.b.address, k.s.address, [reg_at])
    k.reg = boa.load(os.path.join(SRC, "NoxReleaseRegistry.vy"), k.b.address, k.jury.address,
                     k.treasury, FEE, STAKE)
    assert (k.b.address, k.s.address, k.jury.address, k.reg.address) == (bond_at, s_at, jury_at, reg_at)
    return k


def op(k, i):
    return k.ops[i].public_key.to_checksum_address()


def owes(k, people):
    b = k.b
    return b.totalBonded() + sum(b.credit(a) for a in people) + b.reserved() + b.undistributed()


def test_the_four_contracts_work_together():
    k = deploy()
    zero = b"\x00" * 32
    mids = [k.register(i, 10 * MIN_BOND, anchor=zero) for i in range(N)]
    boa.env.time_travel(seconds=7 * DAY)
    for m in mids:
        k.b.warm(m)
    # Warmed weight joins the draw from the next epoch on (review J1).
    assert k.b.drawWeight() == 0
    mine_with_hashes(7200)
    assert k.b.drawWeight() == 10 * N * MIN_BOND

    # A new release, rebuilt by three machines, accepted after the window.
    r2 = k.release_of(b"\x22" * 32)
    with boa.env.prank(op(k, 9)):
        a2 = k.reg.publish(b"\x51" * 32, b"\x52" * 32, r2)
    for i in range(3):
        with boa.env.prank(op(k, i)):
            k.reg.attest(a2, mids[i], r2)
    boa.env.time_travel(seconds=7 * DAY)
    assert k.reg.reproduced(a2, r2)
    ref = boa.env.evm.patch.block_number - 1
    q, r, s = k.signed_quote(3, op(k, 3), ref, digest=b"\x22" * 32)
    with boa.env.prank(op(k, 3)):
        k.b.reattest(mids[3], k.image_of(b"\x22" * 32), a2, ref, POSTURE, q, r, s)
    assert k.b.attestedRelease(mids[3], 1) == r2

    # Another release, attested by three, challenged and refuted by the jury.
    r3 = k.release_of(b"\x33" * 32)
    with boa.env.prank(op(k, 9)):
        a3 = k.reg.publish(b"\x61" * 32, b"\x62" * 32, r3)
    for i in (4, 5, 6):
        with boa.env.prank(op(k, i)):
            k.reg.attest(a3, mids[i], r3)
    challenger = boa.env.generate_address("challenger")
    k.token.mint(challenger, FEE + STAKE)
    with boa.env.prank(challenger):
        k.token.approve(k.reg.address, FEE + STAKE)
        jid = k.reg.challenge(a3, r3)
    mine_with_hashes(6)
    k.jury.draw(jid)
    jurors = list(k.jury.panelOf(jid)[10])
    assert len(set(jurors)) == 5 and not set(jurors) & {mids[4], mids[5], mids[6]}
    salt = b"\x07" * 32
    who = {m: op(k, mids.index(m)) for m in jurors}
    for m in jurors:
        with boa.env.prank(who[m]):
            k.jury.commitVote(jid, m, keccak(encode(["bytes32", "bytes32", "uint256", "bytes32"],
                                                    [jid, m, 0, salt])))
    boa.env.time_travel(seconds=2 * DAY)
    for m in jurors:
        with boa.env.prank(who[m]):
            k.jury.revealVote(jid, m, 0, salt)
    k.jury.resolve(jid)
    boa.env.time_travel(seconds=2 * DAY)
    k.jury.finalize(jid)
    assert not k.reg.reproduced(a3, r3)
    for i in (4, 5, 6):
        assert k.b.machineOf(mids[i])[3] == 4
    assert k.b.credit(challenger) == 3 * 5 * MIN_BOND
    assert k.reg.credit(challenger) == STAKE
    people = [op(k, i) for i in range(N)] + [challenger, k.treasury]
    assert k.token.balanceOf(k.b.address) == owes(k, people)

    # The genesis period ends: only the machine on an accepted release counts.
    boa.env.time_travel(seconds=180 * DAY)
    assert not k.b.isActive(mids[0]) and k.b.isActive(mids[3])
