# pragma version 0.4.3
# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""
@title jury_draw
@notice Opening a panel and drawing five distinct jurors by bond weight from
        the hash of a block fixed five blocks after the panel opened. Past
        256 blocks that hash is gone, so the draw block moves forward rather
        than let anyone choose a later seed. The proposer of the draw block
        can still bias its hash by withholding the block; that cost is the
        block reward, and is accepted.
"""

import jury_state

uses: jury_state

# Emitted when a panel has seated five jurors.
event JuryDrawn:
    juryId: indexed(bytes32)
    jurors: bytes32[5]


@external
def open(kind: uint8, subject: bytes32, exclude: DynArray[bytes32, 9]) -> bytes32:
    """
    @notice Opens a first panel on a subject, to be drawn DRAW_DELAY blocks
            later. The caller is the contract the verdict is reported to.
    @param kind The subject kind.
    @param subject The subject id.
    @param exclude Machines that may not sit on the panel.
    @return The panel id.
    @dev Reverts if the caller is not the settlement or a paired client, or if
         a panel on this subject was already opened.
    """
    assert jury_state._may_open(msg.sender), "not settlement"
    jid: bytes32 = jury_state._jury_id(kind, subject, 0)
    assert jury_state.panels[jid].state == 0, "wrong state"
    jury_state.clientOf[jid] = msg.sender
    # A panel never opened is all zero (state 0 is asserted above), so only
    # the fields that become non-zero are written, not the whole record.
    draw_block: uint64 = convert(block.number + jury_state.DRAW_DELAY, uint64)
    jury_state.panels[jid].subjectKind = kind
    jury_state.panels[jid].subjectId = subject
    jury_state.panels[jid].state = jury_state.OPEN
    jury_state.panels[jid].drawBlock = draw_block
    for m: bytes32 in exclude:
        jury_state.panels[jid].exclude.append(m)
    log jury_state.JuryOpened(juryId=jid, subjectKind=kind, subjectId=subject, drawBlock=draw_block)
    return jid


@internal
def _draw(jid: bytes32) -> bool:
    """Seats five jurors; False when it could not seat five."""
    p: jury_state.Panel = jury_state._panel(jid)
    assert p.state == jury_state.OPEN, "wrong state"
    assert block.number > convert(p.drawBlock, uint256), "too early"
    seed: bytes32 = empty(bytes32)
    if block.number - convert(p.drawBlock, uint256) <= 256:
        seed = blockhash(convert(p.drawBlock, uint256))
    if seed == empty(bytes32):
        jury_state.panels[jid].drawBlock = convert(block.number + jury_state.DRAW_DELAY, uint64)
        return True
    p.seat = staticcall jury_state.bond.seatLock()
    weight: uint256 = staticcall jury_state.bond.drawWeight()
    seed = keccak256(abi_encode(seed, jid, p.round))
    for t: uint256 in range(jury_state.MAX_TRIES):
        if weight == 0 or p.seated == 5:
            break
        m: bytes32 = staticcall jury_state.bond.sample(convert(keccak256(abi_encode(seed, t)), uint256) % weight)
        if jury_state._excluded(p, m) or not staticcall jury_state.bond.isActive(m):
            continue
        if staticcall jury_state.bond.freeBond(m) < p.seat:
            continue
        extcall jury_state.bond.lock(m, p.seat)
        p.jurors[convert(p.seated, uint256)] = m
        p.seated += 1
    jury_state.panels[jid] = p
    if p.seated < 5:
        return False
    jury_state.panels[jid].state = jury_state.DRAWN
    jury_state.panels[jid].commitEnd = convert(block.timestamp + jury_state.COMMIT_WINDOW, uint64)
    jury_state.panels[jid].revealEnd = convert(block.timestamp + jury_state.COMMIT_WINDOW + jury_state.REVEAL_WINDOW, uint64)
    log JuryDrawn(juryId=jid, jurors=p.jurors)
    return True


@internal
def _reopen(jid: bytes32):
    # Clears a panel settled seats and votes so round 1 starts empty.
    p: jury_state.Panel = jury_state.panels[jid]
    p.jurors = empty(bytes32[5])
    p.commits = empty(bytes32[5])
    p.votes = empty(uint256[5])
    p.seated = 0
    p.revealed = 0
    p.round = 1
    p.state = jury_state.OPEN
    p.drawBlock = convert(block.number + jury_state.DRAW_DELAY, uint64)
    jury_state.panels[jid] = p
