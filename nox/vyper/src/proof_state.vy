# pragma version 0.4.3
# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""
@title proof_state
@notice The proof bounty state and money. Every NOX it holds is an open
        bounty reward and jury fee (`held`) or a credit (`totalCredit`),
        paid out by pull only. The bond, the jury, the treasury and the
        jury fee are fixed at deployment; nothing changes them.
        Specification: formal/Formal/Nox/Bounty.lean, BountyInv.lean,
        BountyRun.lean.
"""

from . import INoxBountyBond
from . import INoxBountyJury

# The jury subject kind of a proof bounty; the settlement uses 1 to 3, the
# registry 4.
SUBJECT_PROOF: constant(uint8) = 5
# One vote bit per claim, and the jury counts eight bits.
MAX_CLAIMS: constant(uint8) = 8
# The shortest reveal window, so every claimant can reveal.
MIN_REVEAL: constant(uint64) = 86400
# In a sealed-tests bounty, vote bit 7 says the seal did not open the
# tests, so such a bounty takes at most 7 claims.
SEAL_FAILED_BIT: constant(uint8) = 7
# A wrapped vault key: X25519 ephemeral key 32, ChaCha20-Poly1305
# ciphertext 32 and tag 16 (userland/nonos_nox_chunks/src/vault_wrap.rs).
WRAP_LEN: constant(uint256) = 80
PROOF_BOUNTY_TAG: constant(bytes32) = keccak256("NONOS.nox.proof.bounty.v1")
PROOF_COMMIT_TAG: constant(bytes32) = keccak256("NONOS.nox.proof.commit.v1")

UNMET_NO_PROOF: constant(uint8) = 1
UNMET_NONE_PASSED: constant(uint8) = 2
UNMET_JURY_FAILED: constant(uint8) = 3

# State: None, Open, Judging, Closed.
OPEN: constant(uint8) = 1
JUDGING: constant(uint8) = 2
CLOSED: constant(uint8) = 3
# the PanelState Drawn of jury_state.
PANEL_DRAWN: constant(uint8) = 2


struct Bounty:
    poster: address
    statement: bytes32
    reward: uint256
    juryFee: uint256
    claimLock: uint256
    commitEnd: uint64
    revealEnd: uint64
    state: uint8
    claims: uint8
    revealed: uint8
    claimants: bytes32[8]
    commits: bytes32[8]
    proofs: bytes32[8]
    sealedTests: bool
    juryId: bytes32


# Emitted when a credit is added to an account.
event Credited:
    account: indexed(address)
    amount: uint256

bond: public(immutable(INoxBountyBond))  # paired: the bond whose machines claim
jury: public(immutable(INoxBountyJury))  # paired: the jury that judges claims
treasury: public(immutable(address))
juryFee: public(immutable(uint256))

totalCredit: public(uint256)
held: public(uint256)
bounties: HashMap[bytes32, Bounty]
postNonce: public(HashMap[address, uint256])
bountyOfJury: public(HashMap[bytes32, bytes32])
credit: public(HashMap[address, uint256])
sealKey: public(HashMap[bytes32, bytes32])
sealOf: public(HashMap[bytes32, bytes32])


@deploy
def __init__(bond_: INoxBountyBond, jury_: INoxBountyJury, treasury_: address,
             jury_fee: uint256):
    assert treasury_ != empty(address), "zero address"
    assert staticcall bond_.isClient(self), "not paired"
    assert staticcall bond_.jury() == jury_.address, "not paired"
    named: bool = False
    for i: uint256 in range(4):
        if staticcall jury_.clients(i) == self:
            named = True
    assert named, "not paired"
    bond = bond_
    jury = jury_
    treasury = treasury_
    juryFee = jury_fee


@internal
def _credit(to: address, amount: uint256):
    if amount == 0:
        return
    self.credit[to] += amount
    self.totalCredit += amount
    log Credited(account=to, amount=amount)


@internal
def _close(bid: bytes32, to: address, amount: uint256):
    """Closes a bounty: `amount` of its held NOX to `to`, every claim
    lock released (Bounty.lean closeWith)."""
    self.held -= amount
    self._credit(to, amount)
    b: Bounty = self.bounties[bid]
    for i: uint256 in range(8):
        if i == convert(b.claims, uint256):
            break
        extcall bond.unlock(b.claimants[i], b.claimLock)
    self.bounties[bid].state = CLOSED


@internal
def _share(bid: bytes32, amount: uint256, to: DynArray[address, 8]):
    """Bounty.lean `shares`: `amount` of held NOX in equal shares to `to`,
    the remainder to the treasury; all of it to the treasury when `to` is
    empty."""
    self.held -= amount
    n: uint256 = len(to)
    each: uint256 = 0
    if n != 0:
        each = amount // n
    for a: address in to:
        self._credit(a, each)
    self._credit(treasury, amount - each * n)
