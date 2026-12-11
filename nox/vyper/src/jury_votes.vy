# pragma version 0.4.3
# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""
@title jury_votes
@notice Commit-reveal votes, sent by the operator of each juror: a commit in the
        first window and its reveal in the second, so no juror sees another
        the vote of the juror before committing.
"""

import jury_state

uses: jury_state

# Emitted when the operator of a juror commits a vote.
event VoteCommitted:
    juryId: indexed(bytes32)
    machineId: indexed(bytes32)

# Emitted when the operator of a juror reveals a vote.
event VoteRevealed:
    juryId: indexed(bytes32)
    machineId: indexed(bytes32)
    vote: uint256


@external
def commitVote(jid: bytes32, m: bytes32, commit: bytes32):
    """
    @notice Records the vote commitment of a juror during the commit window. Sent
            by the operator of the juror machine.
    @param jid The panel id.
    @param m The juror machine id.
    @param commit keccak256(abi_encode(jid, m, vote, salt)).
    @dev Reverts if the panel is unknown or not drawn, the caller is not the
         the operator of the machine, the commit window has closed, the machine is not
         seated on the panel, `commit` is zero, or the juror already committed.
    """
    p: jury_state.Panel = self._drawn_by(jid, m)
    assert block.timestamp < convert(p.commitEnd, uint256), "too late"
    i: uint256 = jury_state._seat_of(p, m)
    assert p.commits[i] == empty(bytes32) and commit != empty(bytes32), "already voted"
    jury_state.panels[jid].commits[i] = commit
    log VoteCommitted(juryId=jid, machineId=m)


@external
def revealVote(jid: bytes32, m: bytes32, vote: uint256, salt: bytes32):
    """
    @notice Reveals the committed vote of a juror during the reveal window. Sent by
            the operator of the juror machine.
    @param jid The panel id.
    @param m The juror machine id.
    @param vote The committed vote; bit b votes for bit b of the outcome.
    @param salt The salt used in the commitment.
    @dev Reverts if the panel is unknown or not drawn, the caller is not the
         the operator of the machine, the reveal window is not open, the machine is not
         seated on the panel, the vote is already revealed, or it does not
         match the commitment.
    """
    p: jury_state.Panel = self._drawn_by(jid, m)
    assert block.timestamp >= convert(p.commitEnd, uint256), "too early"
    assert block.timestamp < convert(p.revealEnd, uint256), "too late"
    i: uint256 = jury_state._seat_of(p, m)
    bit: uint8 = convert(1 << i, uint8)
    assert p.revealed & bit == 0, "already voted"
    assert keccak256(abi_encode(jid, m, vote, salt)) == p.commits[i], "bad reveal"
    jury_state.panels[jid].votes[i] = vote
    jury_state.panels[jid].revealed = p.revealed | bit
    log VoteRevealed(juryId=jid, machineId=m, vote=vote)


@internal
@view
def _drawn_by(jid: bytes32, m: bytes32) -> jury_state.Panel:
    # The operator of the juror is a role in the seat of this panel, not a privilege.
    p: jury_state.Panel = jury_state._panel(jid)
    assert p.state == jury_state.DRAWN, "wrong state"
    assert msg.sender == staticcall jury_state.bond.operatorOf(m), "not operator"
    return p
