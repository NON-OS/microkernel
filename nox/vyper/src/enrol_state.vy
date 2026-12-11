# pragma version 0.4.3
# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""
@title The enrolment state and credit
@notice An attestation key is admitted when a jury of five bonded machines
        finds, each off chain with the candidate, that the key lives in a
        TPM whose endorsement certificate chains to a pinned vendor root.
        Every NOX the contract holds is a pending fee (`held`) or a credit
        (`totalCredit`), paid out by pull only. The fee is fixed at
        deployment; nothing changes it.
"""

from . import INoxEnrolBond
from . import INoxJuryOpen

# The jury subject kind of an enrolment; the settlement uses 1 to 3, the
# release registry 4 and the proof bounty 5.
SUBJECT_ENROL: constant(uint8) = 6
# Bit 0 of a verdict: the key lives in a genuine TPM with that endorsement key.
GENUINE: constant(uint256) = 1
# The leaf NoxMachineBond folds an enrolment proof from (bond_admit._enrolled).
ENROL_TAG: constant(bytes32) = keccak256("NONOS.nox.enrol.v1")
# At most this many requests of one key; one more is refused.
MAX_REQUESTS: constant(uint256) = 2**32

UNASKED: constant(uint8) = 0
PENDING: constant(uint8) = 1

struct Request:
    candidate: address
    fee: uint256
    juryId: bytes32
    ekCertHash: bytes32
    state: uint8

event Credited:
    account: indexed(address)
    amount: uint256

bond: public(immutable(INoxEnrolBond))  # paired: the bond that admits on this record
jury: public(immutable(INoxJuryOpen))  # paired: the jury that checks each key
juryFee: public(immutable(uint256))

held: public(uint256)
totalCredit: public(uint256)
credit: public(HashMap[address, uint256])
requests: public(HashMap[bytes32, Request])
requestCount: public(HashMap[bytes32, uint256])
leafOfJury: public(HashMap[bytes32, bytes32])
admitted: public(HashMap[bytes32, bool])


@deploy
def __init__(bond_: INoxEnrolBond, jury_: INoxJuryOpen, jury_fee: uint256):
    assert staticcall bond_.enrolment() == self, "not paired"
    bond = bond_
    jury = jury_
    juryFee = jury_fee


@internal
@pure
def _leaf(ek_hash: bytes32, ak_x: bytes32, ak_y: bytes32) -> bytes32:
    return keccak256(keccak256(abi_encode(ENROL_TAG, ek_hash, ak_x, ak_y)))


@internal
def _credit(to: address, amount: uint256):
    if amount == 0:
        return
    self.credit[to] += amount
    self.totalCredit += amount
    log Credited(account=to, amount=amount)


@internal
def _split(amount: uint256, to: DynArray[address, 5]) -> uint256:
    """`amount` of held NOX in equal shares to `to`; returns the remainder,
    all of it when `to` is empty, for the caller to burn."""
    self.held -= amount
    n: uint256 = len(to)
    share: uint256 = 0
    if n != 0:
        share = amount // n
    for a: address in to:
        self._credit(a, share)
    return amount - share * n
