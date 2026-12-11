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
        to the prover and half to every other active bond; a lost jury takes
        it through the clients of the jury. Exit takes 21 days. No owner, pause,
        admin or setter: every value is fixed at deployment and the cap grows
        by time alone. Payouts are pulled. Slash shares use the rounding
        formal/Formal/Nox/Reward.lean proves never owes more than set aside.
"""

from ethereum.ercs import IERC20
import nox_flow
import bond_reward
import bond_draw
import bond_state
import bond_admit
import bond_exit
import bond_slash

interface JuryCount:
    def juryReady() -> bool: view

initializes: nox_flow
initializes: bond_reward[nox_flow := nox_flow]
initializes: bond_draw
initializes: bond_state[bond_reward := bond_reward, bond_draw := bond_draw]
initializes: bond_admit[bond_state := bond_state, nox_flow := nox_flow]
initializes: bond_exit[bond_state := bond_state, bond_reward := bond_reward, nox_flow := nox_flow]
initializes: bond_slash[bond_state := bond_state, bond_reward := bond_reward]

exports: (
    nox_flow.nox,
    bond_reward.totalActiveBond,
    bond_reward.accRewardPerBond,
    bond_reward.undistributed,
    bond_reward.reserved,
    bond_reward.credit,
    bond_reward.totalCredit,
    bond_state.settlement,
    bond_state.jury,
    bond_state.registry,
    bond_state.tpmChallenge,
    bond_state.quoteCheck,
    bond_state.minBond,
    bond_state.GENESIS_PERIOD,
    bond_state.genesisReleases,
    bond_state.genesis,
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
    bond_slash.settleOwing,
)


@deploy
def __init__(nox_: IERC20, settlement_: address, jury_: address,
             registry_: address, quote_check: address, clients_: DynArray[address, 3],
             genesis_releases: DynArray[bytes32, 4], min_bond: uint256, cap_start: uint256,
             cap_ceiling: uint256, tpm_challenge: address):
    nox_flow.__init__(nox_)
    bond_state.__init__(settlement_, jury_, registry_, quote_check, clients_,
                        genesis_releases, min_bond, cap_start, cap_ceiling, tpm_challenge)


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
    """
    @notice Locks `amount` more of the bond of an active machine for a client.
    @param machineId The machine whose bond is locked.
    @param amount The amount added to the locked bond of the machine.
    @dev Reverts if the caller is not the settlement or a client,
         if the machine is not active or its latest attested release no
         longer counts, or if `amount` exceeds the bond that is neither
         locked nor owed to a jury seat.
    """
    self._r_not_locker(bond_state._locker(msg.sender))
    assert self._eligible(machineId), "not active"
    assert amount <= bond_state._free_now(machineId), "bond too small"
    bond_state._touch(machineId)
    bond: uint256 = bond_state.machines[machineId].bond
    locked: uint256 = bond_state.machines[machineId].locked + amount
    bond_state.machines[machineId].locked = locked
    bond_state._sync(machineId)
    log bond_state.BondChanged(machineId=machineId, bond=bond, locked=locked)


@external
@nonreentrant
def unlock(machineId: bytes32, amount: uint256):
    """
    @notice Releases `amount` of the locked bond of a machine, which pays first
            what the machine owes its jury seats. A slash already voided
            every lock, so unlocking a slashed machine does nothing.
    @param machineId The machine whose bond is unlocked.
    @param amount The amount taken off the locked bond of the machine.
    @dev Reverts if the caller is not the settlement or a client,
         if the machine is unknown, or if `amount` exceeds its locked bond.
    """
    self._r_not_locker(bond_state._locker(msg.sender))
    status: uint8 = bond_state.machines[machineId].status
    assert status != bond_state.UNREGISTERED, "unknown machine"
    if status == bond_state.SLASHED:
        return
    bond_state._touch(machineId)
    locked: uint256 = bond_state.machines[machineId].locked - amount
    bond_state.machines[machineId].locked = locked
    bond_state._sync(machineId)
    log bond_state.BondChanged(machineId=machineId, bond=bond_state.machines[machineId].bond,
                               locked=locked)
    taken: uint256 = bond_slash._settle(machineId)
    if taken != 0:
        bond_reward._distribute(taken)


@external
@nonreentrant
def seat(machineId: bytes32, amount: uint256):
    """
    @notice Seats a machine on a jury panel (review J1): reserves `amount`
            against its bond as it stood when the epoch began, locks what is
            free of it now, and records the rest as owed, paid first from
            any bond that frees later.
    @param machineId The machine seated.
    @param amount The seat lock.
    @dev Reverts if the caller is not the jury, or if the machine may not
         take the seat in this epoch (`drawable`).
    """
    self._r_not_jury(bond_state._is_jury(msg.sender))
    assert bond_state._drawable(machineId, amount), "not drawable"
    bond_state._reserve(machineId, amount)
    held: uint256 = min(amount, bond_state._free_now(machineId))
    bond_state._set_owing(machineId, bond_state._seat_owed(machineId) + amount - held,
                          bond_state._seat_debt(machineId))
    locked: uint256 = bond_state.machines[machineId].locked + held
    bond_state.machines[machineId].locked = locked
    bond_state._sync(machineId)
    log bond_state.BondChanged(machineId=machineId, bond=bond_state.machines[machineId].bond,
                               locked=locked)


@external
@nonreentrant
def unseat(machineId: bytes32, amount: uint256):
    """
    @notice Releases a seat of `amount`: what is still owed on it first,
            then its lock; the bond that frees then pays other seats owed.
            Does nothing for a slashed machine.
    @param machineId The machine unseated.
    @param amount The seat lock.
    @dev Reverts if the caller is not the jury.
    """
    self._r_not_jury(bond_state._is_jury(msg.sender))
    status: uint8 = bond_state.machines[machineId].status
    if status == bond_state.SLASHED or status == bond_state.UNREGISTERED:
        return
    bond_state._touch(machineId)
    owed: uint256 = bond_state._seat_owed(machineId)
    from_owed: uint256 = min(owed, amount)
    bond_state._set_owing(machineId, owed - from_owed, bond_state._seat_debt(machineId))
    locked: uint256 = bond_state.machines[machineId].locked - (amount - from_owed)
    bond_state.machines[machineId].locked = locked
    bond_state._sync(machineId)
    log bond_state.BondChanged(machineId=machineId, bond=bond_state.machines[machineId].bond,
                               locked=locked)
    taken: uint256 = bond_slash._settle(machineId)
    if taken != 0:
        bond_reward._distribute(taken)


@external
@view
def drawable(machineId: bytes32, amount: uint256) -> bool:
    """
    @notice Whether the jury may seat a machine for `amount` in this epoch:
            active when the epoch began, on a release that counts, and with
            free bond at the epoch start covering this seat and the seats
            already reserved on it in the epoch.
    @param machineId The machine.
    @param amount The seat lock.
    @return True if it may be seated.
    """
    return bond_state._drawable(machineId, amount)


@external
@view
def owingOf(machineId: bytes32) -> (uint256, uint256):
    """
    @notice What a machine owes its jury seats, and its debt from seats it
            forfeited, both paid from bond as it frees.
    @param machineId The machine.
    @return The amount owed and the debt.
    """
    return bond_state._seat_owed(machineId), bond_state._seat_debt(machineId)


@external
@view
def solvent() -> bool:
    """
    @notice Reports whether the NOX balance of the contract covers everything it
            owes: bonds, credits, reserved and carried slash shares.
    @return True if the balance covers what is owed.
    """
    return bond_state._solvent(nox_flow.nox.address)


@external
@view
def machineOf(machineId: bytes32) -> bond_state.Machine:
    """
    @notice Returns the stored record of a machine, empty for an unknown machine.
    @param machineId The machine to read.
    @return the record of the machine.
    """
    return bond_state.machines[machineId]


@external
@view
def isActive(machineId: bytes32) -> bool:
    """
    @notice Reports whether a machine is active and its latest attested
            release still counts.
    @param machineId The machine to check.
    @return True if the machine may be locked and drawn.
    """
    return self._eligible(machineId)


@external
@view
def isClient(who: address) -> bool:
    """
    @notice Reports whether an address is the registry or one of the other
            clients fixed at deployment.
    @param who The address to check.
    @return True if `who` is a nonzero client.
    """
    return who != empty(address) and who in bond_state.clients


@external
@view
def freeBond(machineId: bytes32) -> uint256:
    """
    @notice Returns the part of a machine bond that is not locked.
    @param machineId The machine to read.
    @return The bond less the locked amount.
    """
    return bond_state.machines[machineId].bond - bond_state.machines[machineId].locked


@external
@view
def machineIdOf(ekHash: bytes32) -> bytes32:
    """
    @notice Returns the id the endorsement key hash `ekHash` registers under
            now: it changes each time a TPM jury finds a key registered
            under it not genuine (review B10).
    @param ekHash The endorsement key hash.
    @return The machine id.
    """
    return bond_admit._machine_id(ekHash)


@external
@view
def ownerOf(machineId: bytes32) -> address:
    """
    @notice Returns the owner of the bond of a machine.
    @param machineId The machine to read.
    @return The owner, or the zero address for an unknown machine.
    """
    return bond_state.machines[machineId].owner


@external
@view
def operatorOf(machineId: bytes32) -> address:
    """
    @notice Returns the operator that signs the statements of a machine.
    @param machineId The machine to read.
    @return The operator, or the zero address for an unknown machine.
    """
    return bond_state.machines[machineId].operator


@external
@view
def seatLock() -> uint256:
    """
    @notice Returns the amount clients lock per seat or claim.
    @return One tenth of the minimum bond, rounded down.
    """
    return bond_state.minBond // 10


@external
@view
def drawCounts() -> (uint256, uint256, uint256):
    """
    @notice Returns the words the jury counts machines from (review J2), as
            stored (bond_draw.vy): the slots with draw weight, those of them
            on a genesis release, and the slots that left each class in the
            epoch the word records.
    """
    return bond_draw.count, bond_draw.gcount, bond_draw.downs


@external
@view
def juryReady() -> bool:
    """
    @notice Whether new jury work may start, as the jury counts it
            (NoxJury.juryReady).
    """
    return staticcall JuryCount(bond_state.jury).juryReady()


@external
def prune(machineId: bytes32):
    """
    @notice Brings the draw weight of a machine, and the jury count, to what
            they should be now: zero once its release stops counting. Anyone
            may call it; the jury calls it on every machine its draw skips
            (review J2).
    @param machineId The machine.
    """
    bond_state._sync(machineId)


@external
@view
def drawWeight() -> uint256:
    """
    @notice Returns the total draw weight (warmed bond, capped per machine at
            DRAW_CAP_MULT times the minimum bond) as it stood when
            the current epoch began (bond_draw.vy).
    @return The sum of the draw weights of all machines at the epoch start.
    """
    return bond_draw._total()


@external
@view
def sample(target: uint256) -> bytes32:
    """
    @notice Returns the machine the cumulative weight range of whose slot in the
            jury draw holds `target`.
    @param target A weight below drawWeight().
    @return The machine id at the selected slot.
    @dev Reverts if `target` is not below drawWeight().
    """
    return bond_state.machineAtSlot[convert(bond_draw._find(target), uint32)]


@external
@view
def pendingRewards(machineId: bytes32) -> uint256:
    """
    @notice Returns the slash share a machine would harvest now.
    @param machineId The machine to read.
    @return The pending share, zero unless the machine is active.
    """
    m: bond_state.Machine = bond_state.machines[machineId]
    return bond_reward._pending(m.bond, m.rewardDebt, m.status == bond_state.ACTIVE)


@external
@view
def eip712Domain() -> (bytes1, String[10], String[1], uint256, address, bytes32,
                       DynArray[uint256, 1]):
    """
    @notice Returns the EIP-712 domain statements are signed under (EIP-5267):
            its name, version, this chain and this contract, with no salt
            and no extensions.
    @return The fields bitmap 0x0f, name, version, chain id, verifying
            contract, salt and extensions.
    """
    return (0x0f, bond_slash.NAME, bond_slash.VERSION, chain.id, self, empty(bytes32), [])


@internal
@pure
def _r_not_jury(ok: bool):
    """
    @dev Reverts with "not jury" unless ok.
    """
    assert ok, "not jury"


@internal
@pure
def _r_not_locker(ok: bool):
    """
    @dev Reverts with "not locker" unless ok.
    """
    assert ok, "not locker"
