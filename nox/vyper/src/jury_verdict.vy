# pragma version 0.4.3
# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""
@title jury_verdict
@notice Drawing, resolving and reporting. A panel with at least three
        reveals decides; with fewer, a first panel is drawn again and an
        appeal panel fails. The decision of a first panel waits for the appeal
        window; an appeal panel is final at once. The contract that
        opened the panel is told the final verdict.
"""

import jury_state
import jury_draw
import block_mix
import jury_seats
from . import IVerdictSink

uses: jury_state
uses: jury_draw
uses: jury_seats

# Emitted when a panel with at least three reveals resolves.
event Verdict:
    juryId: indexed(bytes32)
    outcome: uint256
    majority: uint8

# Emitted when a panel fails.
event JuryFailed:
    juryId: indexed(bytes32)

# Emitted when a first panel decides and its appeal window opens.
event Decided:
    juryId: indexed(bytes32)
    outcome: uint256
    appealEnd: uint64


@external
@nonreentrant
def draw(jid: bytes32, header: Bytes[block_mix.MAX_HEADER] = b""):
    """
    @notice Draws five jurors for the oldest panel waiting, after its draw
            block and in the epoch of that block, on the draw weights of the
            epoch start. The seed is the mix of the draw block, proved by its
            header, for PROOF_BLOCKS after it, and its hash, with no header,
            after that. Past that epoch, or once the block hash is gone, the
            draw block moves forward instead. A panel that cannot seat five
            jurors fails, and the next panel waiting may then be drawn.
    @param jid The panel id.
    @param header The RLP header of the draw block, or empty after
           PROOF_BLOCKS.
    @dev Reverts if the panel is not the oldest waiting, is unknown or not
         open, if its draw block has not passed, if the header is missing or
         wrong up to PROOF_BLOCKS, or is given after.
    """
    if jury_draw._draw(jid, header) == jury_draw.SHORT:
        self._fail(jid)


@external
@nonreentrant
def resolve(jid: bytes32):
    """
    @notice Resolves a drawn panel after its reveal window, or once all five
            jurors have revealed. With fewer than three reveals the seats are
            settled and a round 0 panel reopens for a new draw, while any other
            panel fails. Otherwise the majority outcome is decided: final at
            once for an appeal panel, appealable for a first panel.
    @param jid The panel id.
    @dev Reverts if the panel is unknown or not drawn, or if the reveal window
         is open and fewer than five votes are revealed.
    """
    p: jury_state.Panel = jury_state._panel(jid)
    assert p.state == jury_state.DRAWN, "wrong state"
    count: uint256 = jury_seats._popcount(p.revealed)
    assert block.timestamp >= convert(p.revealEnd, uint256) or count == jury_state.SIZE, "too early"
    if count < jury_state.MAJORITY:
        jury_seats._settle_seats(jid, False, 0)
        if p.round == 0:
            jury_draw._reopen(jid)
            return
        self._fail(jid)
        return
    outcome: uint256 = jury_seats._outcome(p)
    jury_state.panels[jid].state = jury_state.RESOLVED
    winners: DynArray[address, 5] = []
    losers: DynArray[bytes32, 5] = []
    winners, losers = jury_seats._split(p, True, outcome)
    log Verdict(juryId=jid, outcome=outcome, majority=convert(len(winners), uint8))
    self._decide(jid, outcome, winners)


@internal
def _fail(jid: bytes32):
    # Seats are already settled when a drawn panel fails; a panel that could
    # not seat five releases the seats it took.
    if jury_state.panels[jid].state == jury_state.OPEN:
        jury_state._unseat(jid)
    jury_state.panels[jid].state = jury_state.FAILED
    log JuryFailed(juryId=jid)
    origin: bytes32 = jury_state.appealOf[jid]
    if origin != empty(bytes32):
        self._close_appeal(origin, 0, True, [])
        return
    extcall IVerdictSink(jury_state.clientOf[jid]).onVerdict(jid, 0, True, [])


@internal
def _decide(jid: bytes32, outcome: uint256, winners: DynArray[address, 5]):
    origin: bytes32 = jury_state.appealOf[jid]
    if origin != empty(bytes32):
        jury_seats._settle_seats(jid, True, outcome)
        self._close_appeal(origin, outcome, False, winners)
        return
    end: uint64 = convert(block.timestamp + jury_state.APPEAL_WINDOW, uint64)
    jury_state.decisions[jid].outcome = outcome
    jury_state.decisions[jid].winners = winners
    jury_state.decisions[jid].state = jury_state.APPEALABLE
    jury_state.decisions[jid].appealEnd = end
    log Decided(juryId=jid, outcome=outcome, appealEnd=end)


@internal
def _close_appeal(jid: bytes32, outcome: uint256, failed: bool, winners: DynArray[address, 5]):
    # A reversal or a failed appeal refunds the deposit; an upheld verdict
    # pays it to the appeal majority, the remainder to its first member.
    d: jury_state.Decision = jury_state.decisions[jid]
    jury_state.decisions[jid].state = jury_state.FINAL
    jury_state.held -= d.deposit
    reversed: bool = not failed and outcome != d.outcome
    if failed or reversed or len(winners) == 0:
        jury_state._credit(d.appellant, d.deposit)
    else:
        share: uint256 = d.deposit // len(winners)
        for w: address in winners:
            jury_state._credit(w, share)
        jury_state._credit(winners[0], d.deposit - share * len(winners))
    final: uint256 = d.outcome
    final_winners: DynArray[address, 5] = d.winners
    if reversed:
        final = outcome
        final_winners = winners
        jury_state.decisions[jid].outcome = outcome
        jury_state.decisions[jid].winners = winners
    jury_seats._settle_seats(jid, True, final)
    log jury_state.VerdictFinal(juryId=jid, outcome=final, reversed=reversed)
    extcall IVerdictSink(jury_state.clientOf[jid]).onVerdict(jid, final, False, final_winners)
