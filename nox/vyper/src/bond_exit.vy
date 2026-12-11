# pragma version 0.4.3
# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""
@title Topping up, warming, exiting and withdrawing
the owner of @notice A machine adds bond, asks to exit, and after EXIT_DELAY with
        nothing locked takes its bond back as credit; the machine is closed
        for good, so its attestation history is never reused. Anyone may
        move warmed bond into the draw. Every payout is a credit its holder
        pulls; nothing here can be stopped.
"""

uses: (bond_state, bond_reward, bond_draw, nox_flow)
import bond_state
import bond_reward
import bond_draw
import nox_flow

event ExitRequested:
    machineId: indexed(bytes32)
    exitAt: uint64

event BondWithdrawn:
    machineId: indexed(bytes32)
    owner: indexed(address)
    amount: uint256

event CreditWithdrawn:
    account: indexed(address)
    to: indexed(address)
    amount: uint256


@external
@nonreentrant
def topUpBond(machineId: bytes32, amount: uint256):
    m: bond_state.Machine = bond_state._machine(machineId)
    assert m.status == bond_state.ACTIVE, "not active"
    bond_state._within_cap(amount)
    assert bond_state._solvent(nox_flow.nox.address), "insolvent"
    bond_state._harvest(machineId)
    bond_state.machines[machineId].bond = m.bond + amount
    bond_state.totalBonded += amount
    bond_state._weigh_in(machineId, amount)
    bond_state._rebase(machineId)
    nox_flow.pull(msg.sender, amount)
    log bond_state.BondChanged(machineId=machineId, bond=m.bond + amount, locked=m.locked)


@external
def warm(machineId: bytes32):
    m: bond_state.Machine = bond_state._machine(machineId)
    assert m.status == bond_state.ACTIVE, "not active"
    w: uint256 = bond_state.warming[machineId]
    assert w != 0, "nothing warming"
    assert block.timestamp >= convert(bond_state.warmAt[machineId], uint256), "not warm"
    bond_state.warming[machineId] = 0
    bond_draw._add(convert(m.slot, uint256), w)


@external
def requestExit(machineId: bytes32):
    m: bond_state.Machine = bond_state._machine(machineId)
    assert msg.sender == m.owner, "not owner"
    assert m.status == bond_state.ACTIVE, "not active"
    bond_state._harvest(machineId)
    bond_state._weigh_out(machineId)
    exit_at: uint64 = convert(block.timestamp, uint64) + bond_state.EXIT_DELAY
    bond_state.machines[machineId].status = bond_state.EXITING
    bond_state.machines[machineId].exitAt = exit_at
    bond_state._rebase(machineId)
    log ExitRequested(machineId=machineId, exitAt=exit_at)


@external
def withdrawBond(machineId: bytes32):
    m: bond_state.Machine = bond_state._machine(machineId)
    assert msg.sender == m.owner, "not owner"
    assert m.status == bond_state.EXITING, "not exiting"
    assert block.timestamp >= convert(m.exitAt, uint256), "exit pending"
    assert m.locked == 0, "still locked"
    bond_state.machines[machineId].bond = 0
    bond_state.machines[machineId].status = bond_state.CLOSED
    bond_state.totalBonded -= m.bond
    bond_reward._credit(m.owner, m.bond)
    log BondWithdrawn(machineId=machineId, owner=m.owner, amount=m.bond)


@external
def claimRewards(machineId: bytes32):
    m: bond_state.Machine = bond_state._machine(machineId)
    bond_state._harvest(machineId)
    bond_state._rebase(machineId)


@external
@nonreentrant
def withdrawCredit(to: address):
    assert to != empty(address), "zero address"
    amount: uint256 = bond_reward._take_credit(msg.sender)
    assert amount != 0, "nothing to withdraw"
    nox_flow.send(to, amount)
    log CreditWithdrawn(account=msg.sender, to=to, amount=amount)
