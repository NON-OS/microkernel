# pragma version 0.4.3
# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""
@title Challenging a claimed release digest
@notice The challenger pays the jury fee and the stake; a jury of five
        bonded machines, none of them an attester of the digest, rebuilds the
        release. If the digest reproduces, the stake goes to its attesters'
        owners; if not, the stake comes back and every attester still bonded
        is slashed, half its bond to the challenger. The jurors who voted
        with the outcome share the fee. A jury that fails refunds both.
"""

uses: (registry_state, nox_flow)
import registry_state
import nox_flow

event Challenged:
    claimId: indexed(bytes32)
    challenger: indexed(address)
    juryId: bytes32

event Upheld:
    claimId: indexed(bytes32)

event Refuted:
    claimId: indexed(bytes32)

event ChallengeFailed:
    claimId: indexed(bytes32)

event AttesterSlashed:
    claimId: indexed(bytes32)
    machineId: indexed(bytes32)
    amount: uint256

event AttesterGone:
    claimId: indexed(bytes32)
    machineId: indexed(bytes32)


@external
@nonreentrant
def challenge(anchorId: bytes32, digest: bytes32) -> bytes32:
    cid: bytes32 = registry_state._claim_id(anchorId, digest)
    c: registry_state.Claim = registry_state.claims[cid]
    assert c.state == registry_state.OPEN, "wrong claim state"
    assert len(c.attesters) != 0, "no attesters"
    fee: uint256 = registry_state.juryFee
    s: uint256 = registry_state.stake
    jid: bytes32 = extcall registry_state.jury.open(registry_state.SUBJECT_RELEASE, cid, c.attesters)
    registry_state.claims[cid].state = registry_state.CHALLENGED
    registry_state.claims[cid].challenger = msg.sender
    registry_state.claims[cid].fee = fee
    registry_state.claims[cid].stake = s
    registry_state.claims[cid].juryId = jid
    registry_state.claimOfJury[jid] = cid
    if fee + s != 0:
        registry_state.held += fee + s
        nox_flow.pull(msg.sender, fee + s)
    log Challenged(claimId=cid, challenger=msg.sender, juryId=jid)
    return jid


@external
@nonreentrant
def onVerdict(juryId: bytes32, outcome: uint256, failed: bool, winners: DynArray[address, 5]):
    assert msg.sender == registry_state.jury.address, "not jury"
    cid: bytes32 = registry_state.claimOfJury[juryId]
    assert cid != empty(bytes32), "unknown jury"
    registry_state.claimOfJury[juryId] = empty(bytes32)
    c: registry_state.Claim = registry_state.claims[cid]
    if failed:
        registry_state.claims[cid].state = registry_state.OPEN
        registry_state.held -= c.fee + c.stake
        registry_state._credit(c.challenger, c.fee + c.stake)
        log ChallengeFailed(claimId=cid)
        return
    w: DynArray[address, registry_state.MAX_ATTESTERS] = []
    for a: address in winners:
        w.append(a)
    registry_state._split(c.fee, w)
    if outcome & registry_state.REPRODUCES != 0:
        registry_state.claims[cid].state = registry_state.UPHELD
        owners: DynArray[address, registry_state.MAX_ATTESTERS] = []
        for m: bytes32 in c.attesters:
            owners.append(staticcall registry_state.bond.ownerOf(m))
        registry_state._split(c.stake, owners)
        log Upheld(claimId=cid)
        return
    registry_state.claims[cid].state = registry_state.REFUTED
    registry_state.held -= c.stake
    registry_state._credit(c.challenger, c.stake)
    log Refuted(claimId=cid)
    for m: bytes32 in c.attesters:
        # A machine already slashed or gone has no bond left to take; it is
        # named, and the verdict stands.
        if (staticcall registry_state.bond.machineOf(m)).bond != 0:
            amount: uint256 = extcall registry_state.bond.slashFor(m, c.challenger)
            log AttesterSlashed(claimId=cid, machineId=m, amount=amount)
        else:
            log AttesterGone(claimId=cid, machineId=m)
