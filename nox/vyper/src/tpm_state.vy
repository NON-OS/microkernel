# pragma version 0.4.3
# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""
@title The TPM challenge state and credit
@notice A machine joins the bond with no list; anyone may pay a fee to ask a
        jury of five bonded machines whether its keys live in a genuine TPM.
        Every NOX the contract holds is a pending fee (`held`) or a credit
        (`totalCredit`), paid out by pull only. The fee is fixed at
        deployment; nothing changes it.
"""

from . import INoxTpmBond
from . import INoxJuryOpen

# The jury subject kind of a TPM challenge; the settlement uses 1 to 3, the
# release registry 4 and the proof bounty 5.
SUBJECT_TPM: constant(uint8) = 6
# Bit 0 of a verdict: the machine answered from a genuine TPM.
GENUINE: constant(uint256) = 1
# The jurors who must have voted not genuine, of the five, for a slash: the
# same three a GENUINE bit needs (jury_state.MAJORITY).
SLASH_VOTES: constant(uint256) = 3
# At most this many challenges of one machine; one more is refused.
MAX_CHALLENGES: constant(uint256) = 2**32

struct Challenge:
    challenger: address
    fee: uint256
    juryId: bytes32

event Credited:
    account: indexed(address)
    amount: uint256

bond: public(immutable(INoxTpmBond))  # paired: the bond whose machines are checked
jury: public(immutable(INoxJuryOpen))  # paired: the jury that checks each machine
juryFee: public(immutable(uint256))

held: public(uint256)
totalCredit: public(uint256)
credit: public(HashMap[address, uint256])
challenges: public(HashMap[bytes32, Challenge])
challengeCount: public(HashMap[bytes32, uint256])
machineOfJury: public(HashMap[bytes32, bytes32])


@deploy
def __init__(bond_: INoxTpmBond, jury_: INoxJuryOpen, jury_fee: uint256):
    assert staticcall bond_.tpmChallenge() == self, "not paired"
    bond = bond_
    jury = jury_
    juryFee = jury_fee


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
