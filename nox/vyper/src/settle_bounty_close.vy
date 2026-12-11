# pragma version 0.4.3
# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""
@title settle_bounty_close
@notice How a bounty ends, and the verdict callback of the jury. A verdict pays
        the reward to the owner of the earliest passing claim with the fixed
        split; with no passing claim, or a failed jury, the pot returns to
        the poster. A poster who never opened the vault loses the pot to the
        claimants in equal parts, the remainder to the first.
"""

import settle_ledger
import settle_listings
import settle_disputes
import settle_bounties

uses: settle_ledger
uses: settle_listings
uses: settle_disputes
uses: settle_bounties


@external
@nonreentrant
def lapseBounty(bid: bytes32):
    """
    @notice Closes an open bounty whose reveal window ended without the vault
            opened. The reward and jury fee are credited in equal parts to the
            owners of the claimant machines, the first taking the remainder;
            with no claims they go to the poster. Anyone can call it.
    @param bid The bounty id.
    @dev Reverts if the bounty is not open or the reveal window has not ended.
    """
    b: settle_bounties.Bounty = settle_bounties.bounties[bid]
    assert b.state == settle_bounties.B_OPEN, "wrong state"
    assert block.timestamp >= convert(b.revealEnd, uint256), "too early"
    if b.claims == 0:
        settle_bounties._close(bid, b.poster, settle_bounties.VOID, empty(bytes32))
        return
    pot: uint256 = b.reward + b.juryFee
    n: uint256 = convert(b.claims, uint256)
    share: uint256 = pot // n
    for i: uint256 in range(settle_bounties.MAX_CLAIMS):
        if i < n:
            amount: uint256 = share
            if i == 0:
                amount = pot - share * (n - 1)
            settle_ledger._refund(staticcall settle_listings.bond.ownerOf(b.claimants[i]), amount)
    settle_bounties._release_claims(bid)
    settle_bounties.bounties[bid].state = settle_bounties.B_CLOSED
    log settle_bounties.BountyClosed(bountyId=bid, outcome=settle_bounties.LAPSED, winner=empty(bytes32))


@external
@nonreentrant
def onVerdict(jid: bytes32, outcome: uint256, failed: bool, winners: DynArray[address, 5]):
    """
    @notice the verdict callback of the jury. Order and score disputes are resolved
            by settle_disputes. For a bounty, a failed jury returns the pot to
            the poster; otherwise the jurors are paid the jury fee and the owner
            of the earliest claim marked in outcome is paid the reward less the
            fee, or the poster is credited the reward if no claim is marked.
    @param jid The jury id.
    @param outcome The verdict: bit 0 for an order or score means the claim
                   holds; for a bounty, bit i marks claim i as passing.
    @param failed True if the jury failed.
    @param winners The jurors who voted with the verdict.
    @dev Reverts if the caller is not the jury or jid has no open dispute.
    """
    assert msg.sender == settle_disputes.jury.address, "not jury"
    d: settle_disputes.Dispute = settle_disputes.disputes[jid]
    assert d.kind != 0, "unknown dispute"
    if d.kind != settle_disputes.SUBJECT_BOUNTY:
        settle_disputes._dispute_verdict(jid, outcome, failed, winners)
        return
    bid: bytes32 = d.subjectId
    settle_disputes.disputes[jid] = empty(settle_disputes.Dispute)
    # The fields the verdict uses, not the whole record of the bounty.
    poster: address = settle_bounties.bounties[bid].poster
    if failed:
        settle_bounties._close(bid, poster, settle_bounties.VOID, empty(bytes32))
        return
    settle_disputes._pay_jurors(settle_bounties.bounties[bid].juryFee, winners)
    settle_bounties.bounties[bid].juryFee = 0
    claims: uint256 = convert(settle_bounties.bounties[bid].claims, uint256)
    for i: uint256 in range(settle_bounties.MAX_CLAIMS):
        if i < claims and (outcome >> i) & 1 != 0:
            winner: bytes32 = settle_bounties.bounties[bid].claimants[i]
            settle_bounties._release_claims(bid)
            settle_bounties.bounties[bid].state = settle_bounties.B_CLOSED
            settle_ledger._settle(bid, settle_bounties.bounties[bid].reward,
                                  staticcall settle_listings.bond.ownerOf(winner), empty(address),
                                  empty(address))
            log settle_bounties.BountyClosed(bountyId=bid, outcome=settle_bounties.WON, winner=winner)
            return
    settle_bounties._close(bid, poster, settle_bounties.UNMET, empty(bytes32))
