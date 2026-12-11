// SPDX-License-Identifier: AGPL-3.0-or-later
// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
pragma solidity 0.8.31;
import {JuryState} from "./JuryState.sol";
import {Ids} from "../lib/Ids.sol";

/// @notice Opening a panel and drawing five distinct jurors by bond weight
/// from the hash of a block fixed when the panel opened.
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
        p.drawBlock = uint64(block.number) + DRAW_DELAY;
        p.exclude = exclude;
        emit JuryOpened(juryId, subjectKind, subjectId, p.drawBlock);
    }

    /// @dev Past 256 blocks the draw block's hash is gone, so the draw block
    /// moves forward instead of letting anyone pick a later seed.
    function draw(bytes32 juryId) external {
        Panel storage p = _panel(juryId);
        if (p.state != PanelState.Open) revert WrongState();
        if (block.number <= p.drawBlock) revert TooEarly();
        bytes32 seed = blockhash(p.drawBlock);
        if (seed == bytes32(0)) {
            p.drawBlock = uint64(block.number) + DRAW_DELAY;
            return;
        }
        p.seat = bond.seatLock();
        _fill(p, keccak256(abi.encode(seed, juryId, p.round)));
        if (p.seated < SIZE) return _fail(juryId, p);
        p.state = PanelState.Drawn;
        p.commitEnd = uint64(block.timestamp) + COMMIT_WINDOW;
        p.revealEnd = p.commitEnd + REVEAL_WINDOW;
        emit JuryDrawn(juryId, p.jurors);
    }

    function _fill(Panel storage p, bytes32 seed) private {
        uint256 weight = bond.drawWeight();
        if (weight == 0) return;
        for (uint256 t; t < MAX_TRIES && p.seated < SIZE; ++t) {
            uint256 target = uint256(keccak256(abi.encode(seed, t))) % weight;
            bytes32 m = bond.sample(target);
            if (_excluded(p, m) || !bond.isActive(m) || bond.freeBond(m) < p.seat) continue;
            bond.lock(m, p.seat);
            p.jurors[p.seated++] = m;
        }
    }

    function _fail(bytes32 juryId, Panel storage p) internal virtual;
}
