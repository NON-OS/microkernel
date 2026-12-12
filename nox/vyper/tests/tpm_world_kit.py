# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""The real NoxMachineBond, NoxJury and NoxTpmChallenge deployed together
(no stubs), machines registered with real quotes, warmed into the draw,
and helpers to run a TPM jury to its verdict."""

import os

import boa
from eth_abi import encode
from eth_utils import keccak

import p256
from bond_kit import (ANCHOR, CAP_CEILING, CAP_START, MIN_BOND, RELEASE_SET, Kit, release_id,
                      set_history)
from conftest import SRC, load, nox_load
from market import next_address
from test_bond_tpm import quote
from mix_kit import draw as mix_draw

FEE = MIN_BOND // 20
DAY = 86400
EPOCH = 7200
ACTIVE, EXITING, CLOSED, SLASHED = 1, 2, 3, 4
GENUINE, NOT_GENUINE = 1, 0


def hash_of(n):
    return keccak(b"tpm-world-block" + str(n).encode())


def sync_hashes(override=None):
    """Every one of the last 256 blocks gets a hash fixed by its number, so a
    hash read twice, in two blocks, is the same; `override` maps a block
    number to the hash its builder chose."""
    n = boa.env.evm.patch.block_number
    hs = []
    for i in range(256):
        b = n - 1 - i
        hs.append((override or {}).get(b, hash_of(b)))
    boa.env.evm.patch.prev_hashes = hs


class World(Kit):
    """Kit, with the real jury and TPM challenge paired to the bond."""

    def __init__(self, token, n=28, fee=FEE):
        from eth_keys import keys
        p256.install()
        set_history()
        if boa.env.evm.patch.block_number < 300:
            boa.env.time_travel(blocks=300)
        self.override = {}
        self.token = token
        self.reg = load("registry_stub.vy")
        self.settlement = boa.env.generate_address("settlement")
        self.outside = boa.env.generate_address("outside")
        self.keys = [p256.keypair(100 + i) for i in range(n)]
        self.eks = [keccak(b"ek%d" % i) for i in range(n)]
        self.q = quote(b"\x00" * 32)
        from bond_kit import DIGEST
        self.image = self.image_of(DIGEST)
        self.release = release_id(self.image, RELEASE_SET)
        self.check = nox_load(os.path.join(SRC, "NoxQuoteCheck.vy"))
        eoa = str(boa.env.eoa)
        planned_jury = next_address(eoa, 1)
        planned_tpm = next_address(eoa, 2)
        self.b = nox_load(os.path.join(SRC, "NoxMachineBond.vy"), token.address,
                          self.settlement, planned_jury, self.reg.address, self.check.address, [],
                          [], MIN_BOND, CAP_START, CAP_CEILING, planned_tpm)
        self.j = nox_load(os.path.join(SRC, "NoxJury.vy"), self.b.address, self.settlement,
                          [planned_tpm])
        assert self.j.address == planned_jury
        self.tc = nox_load(os.path.join(SRC, "NoxTpmChallenge.vy"), self.b.address,
                           self.j.address, fee)
        assert self.tc.address == planned_tpm
        self.fee = fee
        self.jury = self.j.address
        self.reg.set_live(ANCHOR, self.release, True)
        self.ops = [keys.PrivateKey(keccak(b"op%d" % i)) for i in range(n)]
        self.op_of = {}

    def travel(self, blocks=0, seconds=0):
        if seconds:
            boa.env.time_travel(seconds=seconds, block_delta=max(1, seconds // 12))
        else:
            boa.env.time_travel(blocks=blocks)
        sync_hashes(self.override)

    def op(self, i):
        return self.ops[i].public_key.to_checksum_address()

    def join(self, i, amount=MIN_BOND, who=None):
        sync_hashes(self.override)
        mid = self.register(i, amount, who)
        self.op_of[bytes(mid)] = self.op(i)
        return mid

    def populate(self, ids):
        """Registers machines `ids`, warms them, and moves to the next
        epoch so that their weight is in the draw."""
        mids = [self.join(i) for i in ids]
        self.travel(seconds=7 * DAY + 1)
        for m in mids:
            self.b.warm(m)
        self.next_epoch()
        return mids

    def next_epoch(self, offset=1):
        n = boa.env.evm.patch.block_number
        self.travel(blocks=(n // EPOCH + 1) * EPOCH + offset - n)

    def room(self, blocks=40):
        """Moves to the next epoch when fewer than `blocks` are left in this
        one, so a panel opened now is drawn in the epoch it opened in."""
        n = boa.env.evm.patch.block_number
        if n % EPOCH > EPOCH - blocks:
            self.next_epoch()

    def pay_challenge(self, who, mid):
        self.token.mint(who, self.fee)
        with boa.env.prank(who):
            self.token.approve(self.tc.address, self.fee)
            return self.tc.challenge(mid)

    def draw(self, jid):
        self.travel(blocks=7)
        mix_draw(self.j, jid)
        p = self.j.panelOf(jid)
        if p[2] != 2:  # the draw block moved to the next epoch
            self.travel(blocks=7)
            mix_draw(self.j, jid)
            p = self.j.panelOf(jid)
        assert p[2] == 2, "not drawn"
        return [bytes(m) for m in p[10]]

    def vote(self, jid, votes):
        """votes: one entry per seat; None commits nothing (a silent juror)."""
        jurors = [bytes(m) for m in self.j.panelOf(jid)[10]]
        salts = [keccak(b"salt" + bytes([i])) for i in range(5)]
        for i, m in enumerate(jurors):
            if votes[i] is None:
                continue
            c = keccak(encode(["bytes32", "bytes32", "uint256", "bytes32"],
                              [jid, m, votes[i], salts[i]]))
            with boa.env.prank(self.op_of[m]):
                self.j.commitVote(jid, m, c)
        self.travel(seconds=2 * DAY)
        for i, m in enumerate(jurors):
            if votes[i] is None:
                continue
            with boa.env.prank(self.op_of[m]):
                self.j.revealVote(jid, m, votes[i], salts[i])
        if any(v is None for v in votes):
            self.travel(seconds=2 * DAY)
        self.j.resolve(jid)

    def finalize(self, jid):
        self.travel(seconds=2 * DAY)
        self.j.finalize(jid)

    def judge(self, jid, votes):
        self.draw(jid)
        self.vote(jid, votes)
        self.finalize(jid)

    def status(self, mid):
        return self.b.machineOf(mid)[3]

    def bond_of(self, mid):
        return self.b.machineOf(mid)[9]

    def books_hold(self):
        """Every NOX the TPM challenge holds is a held fee or a credit, and
        the bond is solvent."""
        assert self.token.balanceOf(self.tc.address) == self.tc.held() + self.tc.totalCredit()
        assert self.b.solvent()
