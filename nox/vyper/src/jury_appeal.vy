# pragma version 0.4.3
# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""
@title jury_appeal
@notice Within the appeal window anyone may deposit five seat locks to have
        five fresh jurors, none from the first panel, judge the subject
        again; their verdict is final. With no appeal, anyone finalises the
        first verdict once the window has passed.
"""

import jury_state
import jury_seats
import nox_flow
from . import IVerdictSink

uses: jury_state
uses: jury_seats
uses: nox_flow

event Appealed:
    juryId: indexed(bytes32)
    appealId: indexed(bytes32)
    appellant: address
    deposit: uint256


@external
@nonreentrant
def appeal(jid: bytes32) -> bytes32:
    d: jury_state.Decision = jury_state.decisions[jid]
    assert d.state == jury_state.APPEALABLE, "wrong state"
    assert block.timestamp < convert(d.appealEnd, uint256), "too late"
    p: jury_state.Panel = jury_state.panels[jid]
    deposit: uint256 = jury_state.APPEAL_SEATS * staticcall jury_state.bond.seatLock()
    aid: bytes32 = jury_state._jury_id(p.subjectKind, p.subjectId, jury_state.ROUND_APPEAL)
    jury_state.decisions[jid].state = jury_state.APPEALED
    jury_state.decisions[jid].appellant = msg.sender
    jury_state.decisions[jid].deposit = deposit
    jury_state.decisions[jid].appealId = aid
    jury_state.held += deposit
    jury_state.appealOf[aid] = jid
    a: jury_state.Panel = empty(jury_state.Panel)
    a.subjectKind = p.subjectKind
    a.subjectId = p.subjectId
    a.round = jury_state.ROUND_APPEAL
    a.state = jury_state.OPEN
    a.drawBlock = convert(block.number + jury_state.DRAW_DELAY, uint64)
    a.exclude = p.exclude
    for i: uint256 in range(jury_state.SIZE):
        a.exclude.append(p.jurors[i])
    jury_state.panels[aid] = a
    nox_flow.pull(msg.sender, deposit)
    log Appealed(juryId=jid, appealId=aid, appellant=msg.sender, deposit=deposit)
    log jury_state.JuryOpened(juryId=aid, subjectKind=a.subjectKind, subjectId=a.subjectId, drawBlock=a.drawBlock)
    return aid


@external
@nonreentrant
def finalize(jid: bytes32):
    d: jury_state.Decision = jury_state.decisions[jid]
    assert d.state == jury_state.APPEALABLE, "wrong state"
    assert block.timestamp >= convert(d.appealEnd, uint256), "too early"
    jury_state.decisions[jid].state = jury_state.FINAL
    jury_seats._settle_seats(jid, True, d.outcome)
    log jury_state.VerdictFinal(juryId=jid, outcome=d.outcome, reversed=False)
    extcall IVerdictSink(jury_state.clientOf[jid]).onVerdict(jid, d.outcome, False, d.winners)


@external
@nonreentrant
def withdrawCredit(to: address):
    assert to != empty(address), "zero address"
    amount: uint256 = jury_state.credit[msg.sender]
    assert amount != 0, "nothing to withdraw"
    jury_state.credit[msg.sender] = 0
    jury_state.totalCredit -= amount
    nox_flow.send(to, amount)


@external
@view
def panelOf(jid: bytes32) -> jury_state.Panel:
    return jury_state.panels[jid]


@external
@view
def decisionOf(jid: bytes32) -> jury_state.Decision:
    return jury_state.decisions[jid]
