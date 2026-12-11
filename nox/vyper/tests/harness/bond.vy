# pragma version 0.4.3
# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""
@notice Test bond only: machines enrolled directly by the test, statements
        checked by ecrecover over keccak256(abi_encode(statement)) against
        the operator of the machine, locked stake counted, jurors sampled by bond
        weight in enrolment order, and forfeits moved to winners' credit.
        Never deployed.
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
nox: public(address)
seatLock: public(uint256)
machines: HashMap[bytes32, Machine]
order: DynArray[bytes32, 64]
isClient: public(HashMap[address, bool])
credit: public(HashMap[address, uint256])


@deploy
def __init__(settlement_: address, seat_lock: uint256):
    self.settlement = settlement_
    self.seatLock = seat_lock


@external
def enrol(machine_id: bytes32, operator: address, release: bytes32, bond: uint256):
    if self.machines[machine_id].operator == empty(address):
        self.order.append(machine_id)
    self.machines[machine_id] = Machine(operator=operator, slot=0, attestations=1, status=1, exitAt=0,
        owner=operator, akX=empty(bytes32), akY=empty(bytes32), release=release, bond=bond, locked=0, rewardDebt=0)


@external
def pair_jury(jury_: address, nox_: address):
    self.jury = jury_
    self.nox = nox_


@external
def set_client(who: address, yes: bool):
    self.isClient[who] = yes


# Review J2: the jury minimum holds unless a test marks it short.
short: public(bool)


@external
def set_short(yes: bool):
    self.short = yes


@external
@view
def drawCounts() -> (uint256, uint256, uint256):
    # Count words with an old tag, so the jury reads their live value:
    # enough for any draw floor unless set short.
    if self.short:
        return 0, 0, 0
    return 1000, 0, 0


@external
@view
def drawCount() -> uint256:
    # The reference jury reads the count from its bond (JuryDraw.sol).
    if self.short:
        return 0
    return 1000


@external
@view
def genesis() -> uint256:
    return 0


@external
@view
def GENESIS_PERIOD() -> uint256:
    return 0


# The machines the jury asked to prune.
pruned: public(HashMap[bytes32, bool])


@external
def prune(machine_id: bytes32):
    self.pruned[machine_id] = True


@external
@view
def juryReady() -> bool:
    return not self.short


@external
@view
def drawWeight() -> uint256:
    w: uint256 = 0
    for m: bytes32 in self.order:
        if self.machines[m].status == 1:
            w += self.machines[m].bond
    return w


@external
@view
def sample(target: uint256) -> bytes32:
    acc: uint256 = 0
    for m: bytes32 in self.order:
        if self.machines[m].status == 1:
            acc += self.machines[m].bond
            if target < acc:
                return m
    return empty(bytes32)


@external
@view
def freeBond(machine_id: bytes32) -> uint256:
    return self.machines[machine_id].bond - self.machines[machine_id].locked


@external
@view
def ownerOf(machine_id: bytes32) -> address:
    return self.machines[machine_id].owner


@external
def forfeit(losers: DynArray[bytes32, 5], each: uint256, winners: DynArray[address, 5]) -> uint256:
    assert msg.sender == self.jury
    taken: uint256 = 0
    for m: bytes32 in losers:
        # The seat of the loser is released here, as the real bond does.
        self.machines[m].locked -= min(each, self.machines[m].locked)
        free: uint256 = self.machines[m].bond - self.machines[m].locked
        amount: uint256 = min(each, free)
        self.machines[m].bond -= amount
        taken += amount
    if taken != 0 and len(winners) != 0:
        share: uint256 = taken // len(winners)
        for w: address in winners:
            self.credit[w] += share
    return taken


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
    assert msg.sender == self.settlement or msg.sender == self.jury or self.isClient[msg.sender]
    m: Machine = self.machines[machine_id]
    assert m.bond - m.locked >= amount, "bond too small"
    self.machines[machine_id].locked += amount


@external
def unlock(machine_id: bytes32, amount: uint256):
    assert msg.sender == self.settlement or msg.sender == self.jury or self.isClient[msg.sender]
    self.machines[machine_id].locked -= amount


@external
def slashFor(machine_id: bytes32, prover: address) -> uint256:
    assert msg.sender == self.settlement or msg.sender == self.jury or self.isClient[msg.sender]
    amount: uint256 = self.machines[machine_id].bond
    self.machines[machine_id].bond = 0
    self.machines[machine_id].locked = 0
    self.machines[machine_id].status = 4
    self.credit[prover] += amount // 2
    return amount


@external
@view
def drawable(machine_id: bytes32, amount: uint256) -> bool:
    m: Machine = self.machines[machine_id]
    return m.status == 1 and m.bond - m.locked >= amount


@external
def seat(machine_id: bytes32, amount: uint256):
    assert msg.sender == self.jury
    m: Machine = self.machines[machine_id]
    assert m.bond - m.locked >= amount, "bond too small"
    self.machines[machine_id].locked += amount


@external
def unseat(machine_id: bytes32, amount: uint256):
    assert msg.sender == self.jury
    self.machines[machine_id].locked -= amount
