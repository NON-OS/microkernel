# pragma version 0.4.3
# pragma optimize codesize
# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""
@title NoxMachineBond
@notice A machine registers once with a TPM quote checked on chain while
        running a release the registry reports reproduced, and locks NOX
        behind everything it signs. Provable lying takes the whole bond, half
        to the prover and half to every other active bond, and a lost jury
        takes it through the clients of the jury. Exit takes 21 days. There is no
        owner, no pause, no release admin and no parameter setter: every
        value is fixed at deployment, and the cap grows by time alone. Pull
        payouts only. The slash share is kept with the rounding
        formal/Formal/Nox/Reward.lean proves never owes more than it set
        aside.
"""

from ethereum.ercs import IERC20
import nox_flow
import bond_reward
import bond_draw
import bond_state
import bond_admit
import bond_exit
import bond_slash

initializes: nox_flow
initializes: bond_reward
initializes: bond_draw
initializes: bond_state[bond_reward := bond_reward, bond_draw := bond_draw]
initializes: bond_admit[bond_state := bond_state, nox_flow := nox_flow]
initializes: bond_exit[bond_state := bond_state, bond_reward := bond_reward, bond_draw := bond_draw, nox_flow := nox_flow]
initializes: bond_slash[bond_state := bond_state, bond_reward := bond_reward, bond_draw := bond_draw]

exports: (
    nox_flow.nox,
    bond_reward.totalActiveBond,
    bond_reward.accRewardPerBond,
    bond_reward.undistributed,
    bond_reward.reserved,
    bond_reward.credit,
    bond_reward.totalCredit,
    bond_state.treasury,
    bond_state.settlement,
    bond_state.jury,
    bond_state.registry,
    bond_state.quoteCheck,
    bond_state.minBond,
    bond_state.genesisReleases,
    bond_state.totalBonded,
    bond_state.attestedRelease,
    bond_state.anchorOf,
    bond_state.warming,
    bond_state.warmAt,
    bond_admit.register,
    bond_admit.reattest,
    bond_exit.topUpBond,
    bond_exit.warm,
    bond_exit.requestExit,
    bond_exit.withdrawBond,
    bond_exit.claimRewards,
    bond_exit.withdrawCredit,
    bond_slash.verifyStatement,
    bond_slash.proveEquivocation,
    bond_slash.proveContradiction,
    bond_slash.slashFor,
    bond_slash.forfeit,
)


@deploy
def __init__(nox_: IERC20, treasury_: address, settlement_: address, jury_: address,
             registry_: address, quote_check: address, clients_: DynArray[address, 3],
             roots: DynArray[bytes32, 4],
             genesis_releases: DynArray[bytes32, 4], min_bond: uint256, cap_start: uint256,
             cap_ceiling: uint256):
    nox_flow.__init__(nox_)
    bond_state.__init__(treasury_, settlement_, jury_, registry_, quote_check, clients_, roots,
                        genesis_releases, min_bond, cap_start, cap_ceiling)


@internal
@view
def _eligible(mid: bytes32) -> bool:
    # Two fields of the machine, not its whole record: the jury asks this of
    # every juror it draws.
    if bond_state.machines[mid].status != bond_state.ACTIVE:
        return False
    return bond_state._live(mid, bond_state.machines[mid].attestations - 1)


@external
@nonreentrant
def lock(machineId: bytes32, amount: uint256):
    assert bond_state._locker(msg.sender), "not locker"
    assert self._eligible(machineId), "not active"
    bond: uint256 = bond_state.machines[machineId].bond
    locked: uint256 = bond_state.machines[machineId].locked + amount
    assert locked <= bond, "bond too small"
    bond_state.machines[machineId].locked = locked
    log bond_state.BondChanged(machineId=machineId, bond=bond, locked=locked)


@external
@nonreentrant
def unlock(machineId: bytes32, amount: uint256):
    """A slash already voided every lock, so unlocking after one does
    nothing rather than fail."""
    assert bond_state._locker(msg.sender), "not locker"
    status: uint8 = bond_state.machines[machineId].status
    assert status != bond_state.UNREGISTERED, "unknown machine"
    if status == bond_state.SLASHED:
        return
    locked: uint256 = bond_state.machines[machineId].locked - amount
    bond_state.machines[machineId].locked = locked
    log bond_state.BondChanged(machineId=machineId, bond=bond_state.machines[machineId].bond,
                               locked=locked)


@external
@view
def solvent() -> bool:
    """The token balance of the bond covers bonds, credits, reserved and carried."""
    return bond_state._solvent(nox_flow.nox.address)


@external
@view
def machineOf(machineId: bytes32) -> bond_state.Machine:
    return bond_state.machines[machineId]


@external
@view
def isActive(machineId: bytes32) -> bool:
    return self._eligible(machineId)


@external
@view
def isClient(who: address) -> bool:
    return who != empty(address) and who in bond_state.clients


@external
@view
def freeBond(machineId: bytes32) -> uint256:
    return bond_state.machines[machineId].bond - bond_state.machines[machineId].locked


@external
@view
def ownerOf(machineId: bytes32) -> address:
    return bond_state.machines[machineId].owner


@external
@view
def operatorOf(machineId: bytes32) -> address:
    return bond_state.machines[machineId].operator


@external
@view
def seatLock() -> uint256:
    return bond_state.minBond // 10


@external
@view
def drawWeight() -> uint256:
    return bond_draw.drawTotal


@external
@view
def sample(target: uint256) -> bytes32:
    return bond_state.machineAtSlot[convert(bond_draw._find(target), uint32)]


@external
@view
def pendingRewards(machineId: bytes32) -> uint256:
    m: bond_state.Machine = bond_state.machines[machineId]
    return bond_reward._pending(m.bond, m.rewardDebt, m.status == bond_state.ACTIVE)
