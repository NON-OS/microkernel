# pragma version 0.4.3
# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""
@notice Test bond only: machines enrolled directly by the test, statements
        checked by ecrecover over keccak256(abi_encode(statement)) against
        the machine operator, and locked stake counted. Never deployed.
"""

struct Statement:
    machineId: bytes32
    kind: uint8
    subject: bytes32
    seq: uint64
    body: bytes32
    release: bytes32
    attestation: uint32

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

settlement: public(address)
jury: public(address)
seatLock: public(uint256)
machines: HashMap[bytes32, Machine]


@deploy
def __init__(settlement_: address, seat_lock: uint256):
    self.settlement = settlement_
    self.seatLock = seat_lock


@external
def enrol(machine_id: bytes32, operator: address, release: bytes32, bond: uint256):
    self.machines[machine_id] = Machine(operator=operator, slot=0, attestations=1, status=1, exitAt=0,
        owner=operator, akX=empty(bytes32), akY=empty(bytes32), release=release, bond=bond, locked=0, rewardDebt=0)


@external
def set_status(machine_id: bytes32, status: uint8):
    self.machines[machine_id].status = status


@external
@view
def isActive(machine_id: bytes32) -> bool:
    return self.machines[machine_id].status == 1


@external
@view
def machineOf(machine_id: bytes32) -> Machine:
    return self.machines[machine_id]


@external
@view
def operatorOf(machine_id: bytes32) -> address:
    return self.machines[machine_id].operator


@external
@view
def verifyStatement(s: Statement, sig: Bytes[96]) -> bool:
    if len(sig) != 65:
        return False
    r: uint256 = extract32(sig, 0, output_type=uint256)
    t: uint256 = extract32(sig, 32, output_type=uint256)
    v: uint256 = convert(slice(sig, 64, 1), uint256)
    signer: address = ecrecover(keccak256(abi_encode(s)), v, r, t)
    return signer != empty(address) and signer == self.machines[s.machineId].operator


@external
def lock(machine_id: bytes32, amount: uint256):
    assert msg.sender == self.settlement
    m: Machine = self.machines[machine_id]
    assert m.bond - m.locked >= amount, "bond too small"
    self.machines[machine_id].locked += amount


@external
def unlock(machine_id: bytes32, amount: uint256):
    assert msg.sender == self.settlement
    self.machines[machine_id].locked -= amount
