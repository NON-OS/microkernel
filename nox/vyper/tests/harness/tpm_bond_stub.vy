# pragma version 0.4.3
# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""
@notice Test only: what NoxTpmChallenge reads from the bond, and the slash it
        asks for, recorded. The test names the challenge it pairs with
        before deploying it, gives machines a bond, and says whether a jury
        can be drawn. Never deployed.
"""

struct Machine:
    operator: address
    slot: uint32
    attestations: uint32
    status: uint8
    exitAt: uint64
    owner: address
    akX: bytes32
    akY: bytes32
    release: bytes32
    bond: uint256
    locked: uint256
    rewardDebt: uint256

nox: public(address)
tpmChallenge: public(address)
juryReady: public(bool)
bonds: public(HashMap[bytes32, uint256])
slashedTo: public(HashMap[bytes32, address])
drawWeight: public(uint256)
drawn: public(bytes32)


@deploy
def __init__(token: address):
    self.nox = token
    self.juryReady = True


@external
def pair(challenge: address):
    self.tpmChallenge = challenge


@external
def set_ready(ready: bool):
    self.juryReady = ready


@external
def set_bond(machineId: bytes32, amount: uint256):
    self.bonds[machineId] = amount


@external
@view
def machineOf(machineId: bytes32) -> Machine:
    m: Machine = empty(Machine)
    m.bond = self.bonds[machineId]
    return m


@external
def slashFor(machineId: bytes32, prover: address) -> uint256:
    assert msg.sender == self.tpmChallenge, "not slasher"
    amount: uint256 = self.bonds[machineId]
    self.bonds[machineId] = 0
    self.slashedTo[machineId] = prover
    return amount


@external
def set_draw(weight: uint256, machineId: bytes32):
    self.drawWeight = weight
    self.drawn = machineId


@external
@view
def sample(target: uint256) -> bytes32:
    assert target < self.drawWeight, "target"
    return self.drawn
