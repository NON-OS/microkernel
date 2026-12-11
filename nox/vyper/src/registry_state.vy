# pragma version 0.4.3
# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""
@title The release registry state and credit
@notice Every NOX the registry holds is a challenger fee and stake
        (`held`) or a credit (`totalCredit`), paid out by pull only. The jury
        fee and the stake are fixed at deployment; nothing changes them.
"""

from . import INoxRegistryBond
from . import INoxJuryOpen

# The jury subject kind of a release claim; the settlement uses 1 to 3.
SUBJECT_RELEASE: constant(uint8) = 4
# Bit 0 of a verdict: the digest reproduces from the anchored source.
REPRODUCES: constant(uint256) = 1
# How long the lock of an attestation stays before it can be released.
WINDOW: constant(uint64) = 7 * 86400
# The jury excludes every attester of a challenged digest, at most nine.
MAX_ATTESTERS: constant(uint256) = 9
# Attesters a digest needs, unchallenged, before it counts.
QUORUM: constant(uint256) = 3
ANCHOR_TAG: constant(bytes32) = keccak256("NONOS.nox.anchor.v1")

UNCLAIMED: constant(uint8) = 0
OPEN: constant(uint8) = 1
CHALLENGED: constant(uint8) = 2
REFUTED: constant(uint8) = 3
UPHELD: constant(uint8) = 4

struct Anchor:
    publisher: address
    sourceHash: bytes32
    recipeDigest: bytes32
    digest: bytes32
    publishedAt: uint64

struct Claim:
    anchorId: bytes32
    digest: bytes32
    state: uint8
    challenger: address
    fee: uint256
    stake: uint256
    juryId: bytes32
    attesters: DynArray[bytes32, MAX_ATTESTERS]
    # The claim counted (quorum met and window over) when it was challenged:
    # it keeps counting until a refutation lands (review R1).
    counted: bool

struct Attestation:
    digest: bytes32
    until: uint64
    lock: uint256
    released: bool

event Credited:
    account: indexed(address)
    amount: uint256

# Emitted when a failed jury on a challenge burns its fee (review R1).
event FeeBurned:
    claimId: indexed(bytes32)
    amount: uint256

# Emitted when the remainder of a split that pays no one is burned (review
# T1).
event RemainderBurned:
    claimId: indexed(bytes32)
    amount: uint256

bond: public(immutable(INoxRegistryBond))  # paired: the bond whose machines attest
jury: public(immutable(INoxJuryOpen))  # paired: the jury that judges challenges
juryFee: public(immutable(uint256))
stake: public(immutable(uint256))

totalCredit: public(uint256)
held: public(uint256)
anchors: public(HashMap[bytes32, Anchor])
claims: public(HashMap[bytes32, Claim])
attestations: public(HashMap[bytes32, HashMap[bytes32, Attestation]])
windowEnd: public(HashMap[bytes32, uint64])
claimOfJury: public(HashMap[bytes32, bytes32])
# Challenges opened on each claim (review R2). Each jury is opened on its
# own subject, keccak256(abi_encode(claimId, n)), so a claim whose jury
# failed can be challenged again; claimOfJury maps each back to the claim.
challenges: public(HashMap[bytes32, uint256])
# At most this many challenges of one claim; one more is refused.
MAX_CHALLENGES: constant(uint256) = 2**32
credit: public(HashMap[address, uint256])


@deploy
def __init__(bond_: INoxRegistryBond, jury_: INoxJuryOpen, jury_fee: uint256, stake_: uint256):
    assert staticcall bond_.isClient(self), "not paired"
    bond = bond_
    jury = jury_
    juryFee = jury_fee
    stake = stake_


@internal
@pure
def _claim_id(anchor_id: bytes32, digest: bytes32) -> bytes32:
    return keccak256(abi_encode(anchor_id, digest))


@internal
def _credit(to: address, amount: uint256):
    if amount == 0:
        return
    self.credit[to] += amount
    self.totalCredit += amount
    log Credited(account=to, amount=amount)


@internal
def _split(amount: uint256, to: DynArray[address, MAX_ATTESTERS]) -> uint256:
    """`amount` of held NOX in equal shares to `to`; returns the remainder,
    all of it when `to` is empty, for the caller to burn (review T1)."""
    self.held -= amount
    n: uint256 = len(to)
    share: uint256 = 0
    if n != 0:
        share = amount // n
    for a: address in to:
        self._credit(a, share)
    return amount - share * n
