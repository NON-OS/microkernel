# pragma version 0.4.3
# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""
@title settle_disputes
@notice Contested deliveries and challenged scores. Whoever opens a dispute
        pays the jury fee, fixed at construction; the jurors who voted with
        the verdict share it, each also earning one unit of the work pool,
        and the side the jury rules against loses its stake or bond. A jury
        that fails refunds the disputer.
"""

import nox_flow
import settle_ledger
import settle_listings
import settle_orders
from . import INoxJuryOpen

uses: nox_flow
uses: settle_ledger
uses: settle_listings
uses: settle_orders

SUBJECT_BOUNTY: constant(uint8) = 1
SUBJECT_ORDER: constant(uint8) = 2
SUBJECT_SCORE: constant(uint8) = 3
# Bit 0 of an order or score verdict: the claim of the machine holds.
HOLDS: constant(uint256) = 1


struct Dispute:
    kind: uint8
    subjectId: bytes32
    disputer: address
    fee: uint256
    deposit: uint256


jury: public(immutable(INoxJuryOpen))  # paired: the jury the bond names
juryFee: public(immutable(uint256))
disputes: HashMap[bytes32, Dispute]
# Score challenges opened on each listing, and whether one is open (review
# S1): each jury is opened on its own subject, keccak256(abi_encode(
# listingId, n)), so a listing whose score jury failed can be challenged
# again, one jury at a time.
scoreChallenges: public(HashMap[bytes32, uint256])
scoreOpen: HashMap[bytes32, bool]
MAX_CHALLENGES: constant(uint256) = 2**32

# Emitted when the score of a listing is challenged.
# Review T1b: what a settlement jury fee has left over is sent here, an
# address no key controls; the tokens leave the set but the $NOX supply
# does not drop, unlike the burns of review T1.
DEAD: constant(address) = 0x000000000000000000000000000000000000dEaD
# Why: the verdict had no winning juror, or the split left a remainder.
DEAD_NO_WINNER: constant(uint8) = 1
DEAD_REMAINDER: constant(uint8) = 2


# Emitted when a jury fee, or the remainder of its split, is sent to DEAD.
event SentToDead:
    amount: uint256
    reason: uint8


event ScoreChallenged:
    listingId: indexed(bytes32)
    challenger: indexed(address)
    juryId: bytes32


@deploy
def __init__(jury_: INoxJuryOpen, jury_fee: uint256):
    assert jury_.address != empty(address), "zero address"
    jury = jury_
    juryFee = jury_fee


@external
@nonreentrant
def contest(oid: bytes32):
    """
    @notice Contests a held order within its delivery window and opens a jury
            on it. The buyer pays the jury fee.
    @param oid The order id.
    @dev Reverts if the caller is not the buyer, the order is not held, the
         delivery window has passed, held funds would exceed the cap, or the
         token pull fails.
    """
    o: settle_orders.Order = settle_orders.orders[oid]
    assert msg.sender == o.buyer, "not buyer"
    self._r_wrong_state(o.state == settle_orders.HELD)
    assert block.timestamp < convert(o.heldUntil, uint256), "too late"
    settle_orders.orders[oid].state = settle_orders.CONTESTED
    m: bytes32 = settle_listings.listings[o.listingId].machineId
    self._open_dispute(SUBJECT_ORDER, oid, m, 0, oid)


@external
@nonreentrant
def challengeScore(lid: bytes32) -> bytes32:
    """
    @notice Opens a jury on a listing claimed score. The caller pays the jury
            fee and a deposit equal to the stake of the listing.
    @param lid The listing id.
    @return The jury id.
    @dev Reverts if the listing is unknown, inactive or has no claim hash, held
         funds would exceed the cap, the token pull fails, or too few machines
         have draw weight (review J2).
    """
    settle_listings._jury_ready()
    e: settle_listings.Entry = settle_listings._entry(lid)
    self._r_wrong_state(e.active and e.listing.claimHash != empty(bytes32))
    assert not self.scoreOpen[lid], "challenge open"
    n: uint256 = self.scoreChallenges[lid]
    assert n < MAX_CHALLENGES, "too many challenges"
    self.scoreChallenges[lid] = n + 1
    self.scoreOpen[lid] = True
    settle_listings._open(lid)
    jid: bytes32 = self._open_dispute(SUBJECT_SCORE, lid, e.machineId, e.listing.stake,
                                      keccak256(abi_encode(lid, n)))
    log ScoreChallenged(listingId=lid, challenger=msg.sender, juryId=jid)
    return jid


@internal
def _open_dispute(kind: uint8, subject: bytes32, m: bytes32, deposit: uint256,
                  jury_subject: bytes32) -> bytes32:
    jid: bytes32 = extcall jury.open(kind, jury_subject, [m])
    self.disputes[jid] = Dispute(kind=kind, subjectId=subject, disputer=msg.sender, fee=juryFee, deposit=deposit)
    total: uint256 = juryFee + deposit
    if total != 0:
        settle_ledger._hold(total)
        nox_flow.pull(msg.sender, total)
    return jid


@internal
def _pay_jurors(fee: uint256, winners: DynArray[address, 5]):
    # jury_fee_conserved: each winner fee // n and one work unit; the
    # remainder, or the whole fee with no winner, leaves the set for the
    # unspendable DEAD address (review T1b; the supply is not reduced).
    settle_ledger.held -= fee
    n: uint256 = len(winners)
    rest: uint256 = fee
    reason: uint8 = DEAD_NO_WINNER
    if n != 0:
        share: uint256 = fee // n
        e: uint256 = settle_ledger._epoch_now()
        for w: address in winners:
            settle_ledger._credit(w, share)
            settle_ledger._weigh(e, settle_ledger.POOL_WORK, w, 1)
        rest = fee - share * n
        reason = DEAD_REMAINDER
    if rest != 0:
        nox_flow.send(DEAD, rest)
        log SentToDead(amount=rest, reason=reason)


@internal
def _dispute_verdict(jid: bytes32, outcome: uint256, failed: bool, winners: DynArray[address, 5]):
    d: Dispute = self.disputes[jid]
    if failed:
        settle_ledger._refund(d.disputer, d.fee + d.deposit)
    else:
        self._pay_jurors(d.fee, winners)
    holds: bool = outcome & HOLDS != 0
    if d.kind == SUBJECT_ORDER:
        if failed or not holds:
            if not failed:
                self._slash(settle_listings.listings[settle_orders.orders[d.subjectId].listingId].machineId,
                    settle_orders.orders[d.subjectId].buyer)
            settle_orders._refund_order(d.subjectId)
        else:
            settle_orders._pay_order(d.subjectId)
    else:
        self.scoreOpen[d.subjectId] = False
        if failed:
            settle_listings._settle_open(d.subjectId)
        elif holds:
            if d.deposit != 0:
                settle_ledger._refund(settle_listings.listings[d.subjectId].listing.payout, d.deposit)
            settle_listings._settle_open(d.subjectId)
        else:
            if d.deposit != 0:
                settle_ledger._refund(d.disputer, d.deposit)
            self._slash(settle_listings.listings[d.subjectId].machineId, d.disputer)
            settle_listings._forfeit_listing(d.subjectId)
    self.disputes[jid] = empty(Dispute)


@internal
def _slash(m: bytes32, prover: address):
    # A machine already slashed for something else has nothing left; the
    # verdict still stands for the order or listing.
    if (staticcall settle_listings.bond.machineOf(m)).bond != 0:
        extcall settle_listings.bond.slashFor(m, prover)


@internal
@pure
def _r_wrong_state(ok: bool):
    """
    @dev Reverts with "wrong state" unless ok.
    """
    assert ok, "wrong state"
