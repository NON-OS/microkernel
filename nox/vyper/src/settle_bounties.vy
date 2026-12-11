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

event BountyPosted:
    bountyId: indexed(bytes32)
    poster: indexed(address)
    reward: uint256
    claimEnd: uint64
    revealEnd: uint64

event BountyClaimed:
    bountyId: indexed(bytes32)
    machineId: indexed(bytes32)
    index: uint8
    solution: bytes32

event VaultOpened:
    bountyId: indexed(bytes32)
    vaultHash: bytes32
    vaultKey: bytes32

event BountyClosed:
    bountyId: indexed(bytes32)
    outcome: uint8
    winner: bytes32


@external
@nonreentrant
def post(vault_commit: bytes32, reward: uint256, claim_end: uint64, reveal_end: uint64) -> bytes32:
    assert convert(claim_end, uint256) > block.timestamp, "bad windows"
    assert convert(reveal_end, uint256) >= convert(claim_end, uint256) + REVEAL_MIN, "bad windows"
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
    b: Bounty = self.bounties[bid]
    assert b.state == B_OPEN, "wrong state"
    assert block.timestamp < convert(b.claimEnd, uint256), "too late"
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
    b: Bounty = self.bounties[bid]
    assert msg.sender == b.poster, "not poster"
    assert b.state == B_OPEN, "wrong state"
    assert block.timestamp >= convert(b.claimEnd, uint256), "too early"
    assert block.timestamp < convert(b.revealEnd, uint256), "too late"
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
