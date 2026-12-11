# pragma version 0.4.3
# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""
@title NoxJury
@notice Juries of five bonded machines drawn by bond weight, voting by
        commit-reveal on whether a result reproduces. Seats are bond locked
        through the machine bond, and the contract that opened a panel pays
        from the verdict it is told. No owner, admin, pause, proxy or
        upgrade path; the bond, settlement and clients are fixed here, once.
"""

import nox_flow
import jury_state
import jury_draw
import jury_votes
import jury_seats
import jury_verdict
import jury_appeal
from . import INoxJuryBond

initializes: nox_flow
initializes: jury_state
initializes: jury_draw[jury_state := jury_state]
initializes: jury_votes[jury_state := jury_state]
initializes: jury_seats[jury_state := jury_state]
initializes: jury_verdict[jury_state := jury_state, jury_draw := jury_draw, jury_seats := jury_seats]
initializes: jury_appeal[jury_state := jury_state, jury_seats := jury_seats, nox_flow := nox_flow]

exports: (
    nox_flow.nox,
    jury_state.bond,
    jury_state.settlement,
    jury_state.clients,
    jury_state.genesisEnd,
    jury_state.clientOf,
    jury_state.appealOf,
    jury_state.credit,
    jury_state.held,
    jury_state.totalCredit,
    jury_state.queued,
    jury_state.queueHead,
    jury_state.queueTail,
    jury_draw.open,
    jury_votes.commitVote,
    jury_votes.revealVote,
    jury_verdict.draw,
    jury_verdict.resolve,
    jury_appeal.appeal,
    jury_appeal.finalize,
    jury_appeal.withdrawCredit,
    jury_appeal.panelOf,
    jury_appeal.decisionOf,
)


# Review J2: jury work starts only while at least this many machines have
# draw weight; a constant, with no function that changes it.
MIN_JURY_MACHINES: public(constant(uint256)) = 25


@external
@view
def juryReady() -> bool:
    """
    @notice Whether new jury work may start: drawCount() is at least
            MIN_JURY_MACHINES. Panels already open are drawn whatever the
            count; one that cannot seat five fails.
    """
    return jury_state._draw_count() >= MIN_JURY_MACHINES


@external
@view
def drawCount() -> uint256:
    """
    @notice Returns the machines a draw in this epoch can count on: those
            with draw weight when it began, less every one that lost it
            since, the genesis ones only while the genesis period of the
            bond lasts (review J2).
    """
    return jury_state._draw_count()


@deploy
def __init__(bond_: INoxJuryBond, settlement_: address, clients_: DynArray[address, 4]):
    nox_flow.__init__(staticcall bond_.nox())
    jury_state.__init__(bond_, settlement_, clients_)
