// SPDX-License-Identifier: AGPL-3.0-or-later
// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
pragma solidity 0.8.31;
import {JuryState} from "./JuryState.sol";
import {Ids} from "../lib/Ids.sol";

/// @notice Opening a panel and drawing five distinct jurors by bond weight
/// from the hash of a block fixed when the panel opened. Panels are drawn
/// in the order they opened, each in the epoch of its draw block, on the
/// bond as it stood when that epoch began (review J1).
abstract contract JuryDraw is JuryState {
    function open(uint8 subjectKind, bytes32 subjectId, bytes32[] calldata exclude)
        external
        returns (bytes32 juryId)
    {
        if (msg.sender != settlement && !isClient[msg.sender]) revert NotSettlement();
        if (exclude.length > MAX_EXCLUDE) revert WrongState();
        juryId = Ids.jury(address(this), subjectKind, subjectId, 0);
        Panel storage p = panels[juryId];
        if (p.state != PanelState.None) revert WrongState();
        clientOf[juryId] = msg.sender;
        p.subjectKind = subjectKind;
        p.subjectId = subjectId;
        p.state = PanelState.Open;
        p.drawBlock = _drawBlock();
        p.exclude = exclude;
        _enqueue(juryId);
        emit JuryOpened(juryId, subjectKind, subjectId, p.drawBlock);
    }

    /// @dev Only the oldest panel waiting. Past the epoch of its draw block,
    /// or once the hash of that block is gone, the draw block moves forward
    /// instead of letting anyone pick a later seed. A panel that cannot
    /// seat five fails, and the next panel waiting may then be drawn.
    function draw(bytes32 juryId) external {
        if (queueHead >= queueTail || queued[queueHead] != juryId) revert NotFirst();
        Panel storage p = _panel(juryId);
        if (p.state != PanelState.Open) revert WrongState();
        if (block.number <= p.drawBlock) revert TooEarly();
        bytes32 hash = bytes32(0);
        if (block.number / EPOCH_BLOCKS == p.drawBlock / EPOCH_BLOCKS) {
            hash = blockhash(p.drawBlock);
        }
        if (hash == bytes32(0)) {
            p.drawBlock = _drawBlock();
            return;
        }
        // The head moves on before the bond is called, as it does whatever
        // the draw seats.
        ++queueHead;
        p.seat = bond.seatLock();
        _fill(p, _seed(juryId, p, hash));
        if (p.seated < SIZE) return _fail(juryId, p);
        p.state = PanelState.Drawn;
        p.commitEnd = uint64(block.timestamp) + COMMIT_WINDOW;
        p.revealEnd = p.commitEnd + REVEAL_WINDOW;
        emit JuryDrawn(juryId, p.jurors);
    }

    /// @dev The draw seed from the hash of the draw block.
    function _seed(bytes32 juryId, Panel storage p, bytes32 hash)
        internal
        view
        virtual
        returns (bytes32)
    {
        return keccak256(abi.encode(hash, juryId, p.round));
    }

    function _fill(Panel storage p, bytes32 seed) private {
        uint256 weight = bond.drawWeight();
        if (weight == 0) return;
        // J2: each exclusion removes at most one counted machine.
        if (bond.drawCount() < p.exclude.length + MIN_DRAWABLE) return;
        for (uint256 t = 0; t < MAX_TRIES && p.seated < SIZE; ++t) {
            uint256 target = uint256(keccak256(abi.encode(seed, t))) % weight;
            bytes32 m = bond.sample(target);
            if (_excluded(p, m)) continue;
            if (!bond.drawable(m, p.seat)) {
                bond.prune(m);
                continue;
            }
            bond.seat(m, p.seat);
            p.jurors[p.seated++] = m;
        }
    }

    function _fail(bytes32 juryId, Panel storage p) internal virtual;
}
