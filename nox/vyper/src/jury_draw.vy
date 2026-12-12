# pragma version 0.4.3
# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""
@title jury_draw
@notice Opening a panel and drawing five distinct jurors by bond weight from
        the seed of a block fixed five blocks after the panel opened: its
        RANDAO mix, proved by its header, or its hash once PROOF_BLOCKS
        pass with no proof (block_mix.vy, review J10). Past 256 blocks the
        hash is gone, so the draw block moves forward rather than let
        anyone choose a later seed. The proposer of the slot before the
        draw block can still bias the mix by withholding its block; that
        cost is the block reward, and is accepted.
"""

import jury_state
import block_mix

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
    draw_block: uint64 = jury_state._draw_block()
    jury_state.panels[jid].subjectKind = kind
    jury_state.panels[jid].subjectId = subject
    jury_state.panels[jid].state = jury_state.OPEN
    jury_state.panels[jid].drawBlock = draw_block
    for m: bytes32 in exclude:
        jury_state.panels[jid].exclude.append(m)
    jury_state._enqueue(jid)
    log jury_state.JuryOpened(juryId=jid, subjectKind=kind, subjectId=subject, drawBlock=draw_block)
    return jid


# What `_draw` did: moved its draw block, seated five, or could not.
MOVED: constant(uint8) = 0
DRAWN: constant(uint8) = 1
SHORT: constant(uint8) = 2
# Review J2: a draw seats only when at least this many machines it may
# seat can remain, so none holds more than 6 / 16 of their weight
# (Formal/Nox/DrawCap.lean, `panel_floor`); otherwise it is SHORT.
MIN_DRAWABLE: constant(uint256) = 11


@internal
def _draw(jid: bytes32, header: Bytes[block_mix.MAX_HEADER]) -> uint8:
    """Seats five jurors on the oldest panel waiting (review J1). The seed is
    that of the draw block (block_mix._seed); the draw runs in the epoch of that block,
    on the bond draw weights and eligibility as they stood when the epoch
    began, so nothing done after the seed is public moves the seats. Past
    that epoch, or once the hash is gone, the draw block moves instead."""
    assert jury_state.queueHead < jury_state.queueTail and \
        jury_state.queued[jury_state.queueHead] == jid, "not first"
    p: jury_state.Panel = jury_state._panel(jid)
    assert p.state == jury_state.OPEN, "wrong state"
    assert block.number > convert(p.drawBlock, uint256), "too early"
    seed: bytes32 = empty(bytes32)
    same_epoch: bool = (block.number // jury_state.EPOCH_BLOCKS
                        == convert(p.drawBlock, uint256) // jury_state.EPOCH_BLOCKS)
    if not same_epoch or block.number - convert(p.drawBlock, uint256) > 256:
        jury_state.panels[jid].drawBlock = jury_state._draw_block()
        return MOVED
    seed = block_mix._seed(convert(p.drawBlock, uint256), header)
    p.seat = staticcall jury_state.bond.seatLock()
    weight: uint256 = staticcall jury_state.bond.drawWeight()
    # Each exclusion removes at most one machine the count holds.
    if jury_state._draw_count() < len(p.exclude) + MIN_DRAWABLE:
        weight = 0
    seed = keccak256(abi_encode(seed, jid, p.round))
    for t: uint256 in range(jury_state.MAX_TRIES):
        if weight == 0 or p.seated == 5:
            break
        m: bytes32 = staticcall jury_state.bond.sample(convert(keccak256(abi_encode(seed, t)), uint256) % weight)
        if jury_state._excluded(p, m):
            continue
        if not staticcall jury_state.bond.drawable(m, p.seat):
            extcall jury_state.bond.prune(m)
            continue
        extcall jury_state.bond.seat(m, p.seat)
        p.jurors[convert(p.seated, uint256)] = m
        p.seated += 1
    jury_state.panels[jid] = p
    jury_state.queueHead += 1
    if p.seated < 5:
        return SHORT
    jury_state.panels[jid].state = jury_state.DRAWN
    jury_state.panels[jid].commitEnd = convert(block.timestamp + jury_state.COMMIT_WINDOW, uint64)
    jury_state.panels[jid].revealEnd = convert(block.timestamp + jury_state.COMMIT_WINDOW + jury_state.REVEAL_WINDOW, uint64)
    log JuryDrawn(juryId=jid, jurors=p.jurors)
    return DRAWN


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
    p.drawBlock = jury_state._draw_block()
    jury_state.panels[jid] = p
    jury_state._enqueue(jid)
