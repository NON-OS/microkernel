# pragma version 0.4.3
# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""
@title proof_claims
@notice Posting a proof bounty and claiming it. A claim is a commitment to
        the hash of a proof before the commit deadline, revealed after it, so a
        proof seen in the open cannot be claimed by a machine that did not
        commit to it first. Each claim locks one seat lock of the machine
        bond until the bounty closes.
"""

uses: (proof_state, nox_flow)
import proof_state
import nox_flow

# Emitted when a bounty is posted, its reward and jury fee pulled.
event Posted:
    bountyId: indexed(bytes32)
    poster: indexed(address)
    statement: bytes32
    reward: uint256
    commitEnd: uint64
    revealEnd: uint64

# Emitted when a machine commits to a proof.
event Committed:
    bountyId: indexed(bytes32)
    machineId: indexed(bytes32)
    index: uint8
    commit: bytes32

# Emitted when a machine opens its commitment.
event Revealed:
    bountyId: indexed(bytes32)
    machineId: indexed(bytes32)
    index: uint8
    proofHash: bytes32


@internal
def _post(statement: bytes32, reward: uint256, commit_end: uint64, reveal_end: uint64,
          sealed_tests: bool) -> bytes32:
    # Bounty.lean `post`: a future commit deadline, a reveal window of at
    # least MIN_REVEAL, a nonzero reward; reward and fee held. Review J2:
    # refused while too few machines have draw weight.
    assert staticcall proof_state.bond.juryReady(), "too few machines"
    assert convert(commit_end, uint256) > block.timestamp, "bad windows"
    assert convert(reveal_end, uint256) >= convert(commit_end, uint256) + convert(proof_state.MIN_REVEAL, uint256), "bad windows"
    assert reward != 0, "zero reward"
    nonce: uint256 = proof_state.postNonce[msg.sender]
    bid: bytes32 = keccak256(abi_encode(proof_state.PROOF_BOUNTY_TAG, chain.id, self, msg.sender, nonce))
    proof_state.postNonce[msg.sender] = nonce + 1
    fee: uint256 = proof_state.juryFee
    b: proof_state.Bounty = empty(proof_state.Bounty)
    b.poster = msg.sender
    b.statement = statement
    b.reward = reward
    b.juryFee = fee
    b.claimLock = staticcall proof_state.bond.seatLock()
    b.commitEnd = commit_end
    b.revealEnd = reveal_end
    b.state = proof_state.OPEN
    b.sealedTests = sealed_tests
    proof_state.bounties[bid] = b
    proof_state.held += reward + fee
    nox_flow.pull(msg.sender, reward + fee)
    log Posted(bountyId=bid, poster=msg.sender, statement=statement, reward=reward,
               commitEnd=commit_end, revealEnd=reveal_end)
    return bid


@external
@nonreentrant
def post(statement: bytes32, reward: uint256, commitEnd: uint64, revealEnd: uint64) -> bytes32:
    """
    @notice Posts a bounty for a proof of a sealed Lean statement and pulls
            the reward and the jury fee whole.
    @param statement The hash of the sealed statement bundle.
    @param reward The reward.
    @param commitEnd The commit deadline.
    @param revealEnd The reveal deadline, at least MIN_REVEAL after it.
    @return The bounty id, keccak256(abi_encode(PROOF_BOUNTY_TAG, chain id,
            this contract, the poster, its post count)).
    @dev Reverts if commitEnd is not in the future, revealEnd is less than
         MIN_REVEAL after it, the reward is zero, the pull fails, or too few
         machines have draw weight (review J2).
    """
    return self._post(statement, reward, commitEnd, revealEnd, False)


@external
@nonreentrant
def postSealed(vaultCommit: bytes32, reward: uint256, commitEnd: uint64,
               revealEnd: uint64) -> bytes32:
    """
    @notice Posts a bounty whose tests are sealed to the drawn jurors, and
            pulls the reward and the jury fee whole.
    @param vaultCommit keccak256(abi_encode(VAULT_TAG, bountyId, vaultHash,
           vaultKey)), made with the id this call returns.
    @param reward The reward.
    @param commitEnd The commit deadline.
    @param revealEnd The reveal deadline, at least MIN_REVEAL after it.
    @return The bounty id.
    @dev Reverts as `post` does.
    """
    return self._post(vaultCommit, reward, commitEnd, revealEnd, True)


@external
@nonreentrant
def commit(bountyId: bytes32, machineId: bytes32, commit_: bytes32):
    """
    @notice Commits a machine to a proof before the commit deadline and
            locks one claim lock of its bond.
    @param bountyId The bounty.
    @param machineId The claiming machine; the caller is its operator.
    @param commit_ keccak256(abi_encode(PROOF_COMMIT_TAG, bountyId,
           machineId, proofHash, salt)).
    @dev Reverts if the bounty is not open, the deadline has passed, the
         bounty is full (8 claims, 7 with sealed tests), the caller is not
         the operator of the machine, the machine has claimed already, or the
         bond refuses the lock.
    """
    b: proof_state.Bounty = proof_state.bounties[bountyId]
    assert b.state == proof_state.OPEN, "wrong state"
    assert block.timestamp < convert(b.commitEnd, uint256), "too late"
    limit: uint8 = proof_state.MAX_CLAIMS
    if b.sealedTests:
        limit = proof_state.SEAL_FAILED_BIT
    assert b.claims < limit, "too many claims"
    assert staticcall proof_state.bond.operatorOf(machineId) == msg.sender, "not operator"
    n: uint256 = convert(b.claims, uint256)
    for i: uint256 in range(8):
        if i == n:
            break
        assert b.claimants[i] != machineId, "already claimed"
    proof_state.bounties[bountyId].claimants[n] = machineId
    proof_state.bounties[bountyId].commits[n] = commit_
    proof_state.bounties[bountyId].claims = b.claims + 1
    extcall proof_state.bond.lock(machineId, b.claimLock)
    log Committed(bountyId=bountyId, machineId=machineId, index=b.claims, commit=commit_)


@external
def reveal(bountyId: bytes32, machineId: bytes32, proofHash: bytes32, salt: bytes32):
    """
    @notice Opens the commitment of a machine between the deadlines, once.
    @param bountyId The bounty.
    @param machineId The machine; the caller is its operator.
    @param proofHash the hash of the proof.
    @param salt the salt of the commitment.
    @dev Reverts if the bounty is not open, the commit deadline has not
         passed or the reveal deadline has, the caller is not the machine
         operator, the machine did not claim, it revealed already, or the
         hash and salt do not open its commitment.
    """
    b: proof_state.Bounty = proof_state.bounties[bountyId]
    assert b.state == proof_state.OPEN, "wrong state"
    assert block.timestamp >= convert(b.commitEnd, uint256), "too early"
    assert block.timestamp < convert(b.revealEnd, uint256), "too late"
    assert staticcall proof_state.bond.operatorOf(machineId) == msg.sender, "not operator"
    n: uint256 = convert(b.claims, uint256)
    at: uint256 = 8
    for i: uint256 in range(8):
        if i == n:
            break
        if b.claimants[i] == machineId:
            at = i
            break
    assert at < 8, "not claimant"
    bit: uint8 = convert(1 << at, uint8)
    assert b.revealed & bit == 0, "already revealed"
    opened: bytes32 = keccak256(abi_encode(proof_state.PROOF_COMMIT_TAG, bountyId, machineId,
                                           proofHash, salt))
    assert opened == b.commits[at], "commit mismatch"
    proof_state.bounties[bountyId].proofs[at] = proofHash
    proof_state.bounties[bountyId].revealed = b.revealed | bit
    log Revealed(bountyId=bountyId, machineId=machineId, index=convert(at, uint8), proofHash=proofHash)
