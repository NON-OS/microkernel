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

uses: (bond_state, bond_reward, nox_flow)
import bond_state
import bond_reward
import nox_flow

interface ITpmHold:
    # The first word of challengeOf: the challenger, zero when none is open.
    def challengeOf(machineId: bytes32) -> address: view

# Emitted when an owner starts the exit of a machine.
event ExitRequested:
    machineId: indexed(bytes32)
    exitAt: uint64

# Emitted when the bond of an exited machine is credited to its owner.
event BondWithdrawn:
    machineId: indexed(bytes32)
    owner: indexed(address)
    amount: uint256

# Emitted when the credit of an account is paid out in NOX.
event CreditWithdrawn:
    account: indexed(address)
    to: indexed(address)
    amount: uint256


@external
@nonreentrant
def topUpBond(machineId: bytes32, amount: uint256):
    """
    @notice Adds `amount` of NOX, pulled from the caller, to the bond of an
            active machine after harvesting its pending share to the owner.
            The added bond weighs in the draw only after WARMUP. Only the
            owner or the operator may add: a top up restarts the warmup of
            bond still warming, which no stranger may do to a machine.
    @param machineId The machine whose bond grows.
    @param amount The amount pulled from the caller.
    @dev Reverts if the machine is unknown or not active, if the caller is
         neither its owner nor its operator, if the total bonded would
         exceed the cap, or if the contract is insolvent.
    """
    m: bond_state.Machine = bond_state._machine(machineId)
    self._r_not_owner(msg.sender == m.owner or msg.sender == m.operator)
    self._r_not_active(m.status == bond_state.ACTIVE)
    bond_state._within_cap(amount)
    assert bond_state._solvent(nox_flow.nox.address), "insolvent"
    bond_state._touch(machineId)
    bond_state._harvest(machineId)
    bond_state.machines[machineId].bond = m.bond + amount
    bond_state.totalBonded += amount
    bond_state._weigh_in(machineId, amount)
    bond_state._rebase(machineId)
    bond_state._sync(machineId)
    nox_flow.pull(msg.sender, amount)
    log bond_state.BondChanged(machineId=machineId, bond=m.bond + amount, locked=m.locked)


@external
def warm(machineId: bytes32):
    """
    @notice Moves the warming bond of a machine into the jury draw once WARMUP has
            passed. Anyone may call it.
    @param machineId The machine whose bond is warmed.
    @dev Reverts if the machine is unknown or not active, if nothing is
         warming, or if the warmup has not passed.
    """
    m: bond_state.Machine = bond_state._machine(machineId)
    self._r_not_active(m.status == bond_state.ACTIVE)
    w: uint256 = bond_state.warming[machineId]
    assert w != 0, "nothing warming"
    assert block.timestamp >= convert(bond_state.warmAt[machineId], uint256), "not warm"
    bond_state.warming[machineId] = 0
    bond_state._sync(machineId)


@external
def requestExit(machineId: bytes32):
    """
    @notice Starts the exit of a machine: harvests its pending share, takes its
            bond out of the draw and the slash-share base, and sets the time
            EXIT_DELAY from now after which the bond can be withdrawn.
    @param machineId The machine exiting.
    @dev Reverts if the machine is unknown, if the caller is not its owner,
         or if it is not active.
    """
    m: bond_state.Machine = bond_state._machine(machineId)
    self._r_not_owner(msg.sender == m.owner)
    self._r_not_active(m.status == bond_state.ACTIVE)
    bond_state._touch(machineId)
    bond_state._harvest(machineId)
    bond_state._weigh_out(machineId)
    exit_at: uint64 = convert(block.timestamp, uint64) + bond_state.EXIT_DELAY
    bond_state.machines[machineId].status = bond_state.EXITING
    bond_state.machines[machineId].exitAt = exit_at
    bond_state._sync(machineId)
    bond_state._rebase(machineId)
    log ExitRequested(machineId=machineId, exitAt=exit_at)


@external
def withdrawBond(machineId: bytes32):
    """
    @notice Closes an exited machine for good and credits its whole bond to
            the owner, to be pulled with withdrawCredit.
    @param machineId The machine closed.
    @dev Reverts if the machine is unknown, if the caller is not its owner,
         if it is not exiting, if its exit time has not come, if any of
         its bond is still locked, if it still owes a jury seat
         (`settleOwing` pays it from free bond), or while a TPM challenge
         of the machine is open, so its verdict finds the bond (review B13).
         The endorsement key then registers under a fresh id.
    """
    m: bond_state.Machine = bond_state._machine(machineId)
    self._r_not_owner(msg.sender == m.owner)
    assert m.status == bond_state.EXITING, "not exiting"
    assert block.timestamp >= convert(m.exitAt, uint256), "exit pending"
    assert m.locked == 0, "still locked"
    assert bond_state.owing[machineId] == 0, "still owed"
    tpm: address = bond_state.tpmChallenge
    if tpm != empty(address):
        held: address = staticcall ITpmHold(tpm).challengeOf(machineId, default_return_value=empty(address))
        assert held == empty(address), "challenged"
    bond_state._touch(machineId)
    bond_state.machines[machineId].bond = 0
    bond_state.machines[machineId].status = bond_state.CLOSED
    bond_state._free_key(machineId)
    bond_state.totalBonded -= m.bond
    bond_reward._credit(m.owner, m.bond)
    log BondWithdrawn(machineId=machineId, owner=m.owner, amount=m.bond)


@external
def claimRewards(machineId: bytes32):
    """
    @notice Moves the pending slash share of a machine to the credit of its owner.
            Anyone may call it.
    @param machineId The machine harvested.
    @dev Reverts if the machine is unknown.
    """
    m: bond_state.Machine = bond_state._machine(machineId)
    bond_state._harvest(machineId)
    bond_state._rebase(machineId)


@external
@nonreentrant
def withdrawCredit(to: address):
    """
    @notice Sends all of the credit of the caller to `to` in NOX.
    @param to The recipient.
    @dev Reverts if `to` is the zero address or the caller has no credit.
    """
    assert to != empty(address), "zero address"
    amount: uint256 = bond_reward._take_credit(msg.sender)
    assert amount != 0, "nothing to withdraw"
    nox_flow.send(to, amount)
    log CreditWithdrawn(account=msg.sender, to=to, amount=amount)


@internal
@pure
def _r_not_active(ok: bool):
    """
    @dev Reverts with "not active" unless ok.
    """
    assert ok, "not active"


@internal
@pure
def _r_not_owner(ok: bool):
    """
    @dev Reverts with "not owner" unless ok.
    """
    assert ok, "not owner"
