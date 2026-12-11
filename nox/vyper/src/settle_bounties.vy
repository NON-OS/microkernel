# pragma version 0.4.3
# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""
@title settle_bounties
@notice Bounties with a hidden test vault. A poster escrows a reward and the
        jury fee and commits to the vault; bonded machines claim before the
        claim window ends, each locking stake; the poster opens the vault in
        the reveal window and five machines re-run the tests on every claim.
        The earliest passing claim wins. A poster who never opens the vault
        loses the pot to the claimants.
"""

import nox_flow
import settle_ledger
import settle_listings
import settle_disputes

uses: nox_flow
uses: settle_ledger
uses: settle_listings
uses: settle_disputes

TAG_BOUNTY: constant(bytes32) = keccak256("NONOS.nox.bounty.v1")
TAG_VAULT: constant(bytes32) = keccak256("NONOS.nox.vault.v1")
STATEMENT_CLAIM: constant(uint8) = 4
MAX_CLAIMS: constant(uint256) = 8
REVEAL_MIN: constant(uint256) = 86400
# BountyState: None, Open, Judging, Closed. Outcomes: won, unmet, lapsed, void.
B_OPEN: constant(uint8) = 1
B_JUDGING: constant(uint8) = 2
B_CLOSED: constant(uint8) = 3
WON: constant(uint8) = 1
UNMET: constant(uint8) = 2
LAPSED: constant(uint8) = 3
VOID: constant(uint8) = 4


struct Bounty:
    poster: address
    claimEnd: uint64
    revealEnd: uint64
    state: uint8
    claims: uint8
    vaultCommit: bytes32
    reward: uint256
    juryFee: uint256
    claimLock: uint256
    claimants: bytes32[8]


bounties: HashMap[bytes32, Bounty]
postNonce: HashMap[address, uint256]

# Emitted when a bounty is posted.
event BountyPosted:
    bountyId: indexed(bytes32)
    poster: indexed(address)
    reward: uint256
    claimEnd: uint64
    revealEnd: uint64

# Emitted when a machine claims a bounty.
event BountyClaimed:
    bountyId: indexed(bytes32)
    machineId: indexed(bytes32)
    index: uint8
    solution: bytes32

# Emitted when a poster reveals the vault of a bounty.
event VaultOpened:
    bountyId: indexed(bytes32)
    vaultHash: bytes32
    vaultKey: bytes32

# Emitted when a bounty closes, with its outcome.
event BountyClosed:
    bountyId: indexed(bytes32)
    outcome: uint8
    winner: bytes32


@external
@nonreentrant
def post(vault_commit: bytes32, reward: uint256, claim_end: uint64, reveal_end: uint64) -> bytes32:
    """
    @notice Posts a bounty. Pulls the reward and the jury fee into escrow and
            sets the stake lock of each claim to the current seat lock of the bond.
    @param vault_commit keccak256 of the vault tag, bounty id, vault hash and
                        vault key.
    @param reward The reward.
    @param claim_end The end of the claim window.
    @param reveal_end The end of the reveal window.
    @return The bounty id.
    @dev Reverts if claim_end is not in the future, reveal_end is less than one
         day after claim_end, reward is zero, held funds would exceed the cap,
         the token pull fails, or too few machines have draw weight
         (review J2).
    """
    settle_listings._jury_ready()
    self._r_bad_windows(convert(claim_end, uint256) > block.timestamp)
    self._r_bad_windows(convert(reveal_end, uint256) >= convert(claim_end, uint256) + REVEAL_MIN)
    assert reward != 0, "zero amount"
    nonce: uint256 = self.postNonce[msg.sender]
    self.postNonce[msg.sender] = nonce + 1
    bid: bytes32 = keccak256(abi_encode(TAG_BOUNTY, chain.id, self, msg.sender, nonce))
    fee: uint256 = settle_disputes.juryFee
    b: Bounty = empty(Bounty)
    b.poster = msg.sender
    b.claimEnd = claim_end
    b.revealEnd = reveal_end
    b.state = B_OPEN
    b.vaultCommit = vault_commit
    b.reward = reward
    b.juryFee = fee
    b.claimLock = staticcall settle_listings.bond.seatLock()
    self.bounties[bid] = b
    settle_ledger._hold(reward + fee)
    nox_flow.pull(msg.sender, reward + fee)
    log BountyPosted(bountyId=bid, poster=msg.sender, reward=reward, claimEnd=claim_end, revealEnd=reveal_end)
    return bid


@external
@nonreentrant
def claimBounty(bid: bytes32, s: settle_listings.INoxMachineBond.Statement, sig: Bytes[96]):
    """
    @notice Records the claim of a bonded machine on an open bounty and locks the
            claim stake in its bond. The statement body is the solution.
    @param bid The bounty id.
    @param s A CLAIM statement whose subject is bid.
    @param sig The signature over s, checked by the bond.
    @dev Reverts if the bounty is not open, the claim window has ended, it
         already has eight claims, the machine has already claimed it, or the
         statement is invalid.
    """
    b: Bounty = self.bounties[bid]
    self._r_wrong_state(b.state == B_OPEN)
    self._r_too_late(block.timestamp < convert(b.claimEnd, uint256))
    n: uint256 = convert(b.claims, uint256)
    assert n < MAX_CLAIMS, "too many claims"
    for i: uint256 in range(MAX_CLAIMS):
        if i < n:
            assert b.claimants[i] != s.machineId, "already claimed"
    settle_listings._check_statement(s, sig, STATEMENT_CLAIM, bid, s.body)
    extcall settle_listings.bond.lock(s.machineId, b.claimLock)
    self.bounties[bid].claimants[n] = s.machineId
    self.bounties[bid].claims = b.claims + 1
    log BountyClaimed(bountyId=bid, machineId=s.machineId, index=b.claims, solution=s.body)


@external
@nonreentrant
def openVault(bid: bytes32, vault_hash: bytes32, vault_key: bytes32):
    """
    @notice Reveals the vault of a bounty in the reveal window. With no claims the
            bounty closes and the poster is credited the pot; otherwise a jury
            is opened that excludes the claimant machines.
    @param bid The bounty id.
    @param vault_hash the hash of the vault.
    @param vault_key the key of the vault.
    @dev Reverts if the caller is not the poster, the bounty is not open, the
         claim window has not ended, the reveal window has ended, or the reveal
         does not match the commitment.
    """
    b: Bounty = self.bounties[bid]
    assert msg.sender == b.poster, "not poster"
    self._r_wrong_state(b.state == B_OPEN)
    assert block.timestamp >= convert(b.claimEnd, uint256), "too early"
    self._r_too_late(block.timestamp < convert(b.revealEnd, uint256))
    assert keccak256(abi_encode(TAG_VAULT, bid, vault_hash, vault_key)) == b.vaultCommit, "vault mismatch"
    log VaultOpened(bountyId=bid, vaultHash=vault_hash, vaultKey=vault_key)
    if b.claims == 0:
        self._close(bid, b.poster, VOID, empty(bytes32))
        return
    self.bounties[bid].state = B_JUDGING
    exclude: DynArray[bytes32, 9] = []
    for i: uint256 in range(MAX_CLAIMS):
        if i < convert(b.claims, uint256):
            exclude.append(b.claimants[i])
    jid: bytes32 = extcall settle_disputes.jury.open(settle_disputes.SUBJECT_BOUNTY, bid, exclude)
    settle_disputes.disputes[jid] = settle_disputes.Dispute(kind=settle_disputes.SUBJECT_BOUNTY,
        subjectId=bid, disputer=b.poster, fee=b.juryFee, deposit=0)


@external
@view
def bountyOf(bid: bytes32) -> Bounty:
    """
    @notice The stored bounty, empty if unknown.
    @param bid The bounty id.
    @return The bounty.
    """
    return self.bounties[bid]


@internal
def _release_claims(bid: bytes32):
    b: Bounty = self.bounties[bid]
    for i: uint256 in range(MAX_CLAIMS):
        if i < convert(b.claims, uint256):
            extcall settle_listings.bond.unlock(b.claimants[i], b.claimLock)


@internal
def _close(bid: bytes32, to: address, outcome: uint8, winner: bytes32):
    b: Bounty = self.bounties[bid]
    settle_ledger._refund(to, b.reward + b.juryFee)
    self._release_claims(bid)
    self.bounties[bid].state = B_CLOSED
    log BountyClosed(bountyId=bid, outcome=outcome, winner=winner)


@internal
@pure
def _r_bad_windows(ok: bool):
    """
    @dev Reverts with "bad windows" unless ok.
    """
    assert ok, "bad windows"


@internal
@pure
def _r_too_late(ok: bool):
    """
    @dev Reverts with "too late" unless ok.
    """
    assert ok, "too late"


@internal
@pure
def _r_wrong_state(ok: bool):
    """
    @dev Reverts with "wrong state" unless ok.
    """
    assert ok, "wrong state"
