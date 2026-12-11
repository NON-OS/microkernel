// SPDX-License-Identifier: AGPL-3.0-or-later
// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
pragma solidity 0.8.31;
import {INoxJury, IVerdictSink} from "../interfaces/INoxJury.sol";
import {INoxMachineBond} from "../interfaces/INoxMachineBond.sol";

/// @notice Storage and pairing of NoxJury. Panels are keyed by the id fixed
/// when the settlement or a client opens them; a redraw reuses the id with
/// round 1.
abstract contract JuryState is INoxJury {
    uint8 internal constant SIZE = 5;
    uint8 internal constant MAJORITY = 3;
    uint8 internal constant MAX_TRIES = 64;
    uint8 internal constant MAX_EXCLUDE = 9;
    uint8 internal constant BITS = 8;
    uint64 internal constant DRAW_DELAY = 5;
    uint64 internal constant COMMIT_WINDOW = 2 days;
    uint64 internal constant REVEAL_WINDOW = 2 days;

    INoxMachineBond public immutable bond;
    address public immutable settlement;

    mapping(bytes32 => Panel) internal panels;
    /// Contracts besides the settlement that may open panels, fixed at
    /// construction; each must be a client of the bond too.
    mapping(address => bool) public isClient;
    /// Who opened each panel, and is told its verdict.
    mapping(bytes32 => address) public clientOf;

    constructor(INoxMachineBond bond_, address settlement_, address[] memory clients_) {
        if (bond_.jury() != address(this) || bond_.settlement() != settlement_) revert NotPaired();
        if (IVerdictSink(settlement_).jury() != address(this)) revert NotPaired();
        bond = bond_;
        settlement = settlement_;
        for (uint256 i; i < clients_.length; ++i) {
            if (!bond_.isClient(clients_[i])) revert NotPaired();
            isClient[clients_[i]] = true;
        }
    }

    function panelOf(bytes32 juryId) external view returns (Panel memory) {
        return panels[juryId];
    }

    function _panel(bytes32 juryId) internal view returns (Panel storage p) {
        p = panels[juryId];
        if (p.state == PanelState.None) revert UnknownJury(juryId);
    }

    function _seatOf(Panel storage p, bytes32 machineId) internal view returns (uint256) {
        for (uint256 i; i < p.seated; ++i) {
            if (p.jurors[i] == machineId) return i;
        }
        revert NotJuror();
    }

    function _excluded(Panel storage p, bytes32 machineId) internal view returns (bool) {
        for (uint256 i; i < p.exclude.length; ++i) {
            if (p.exclude[i] == machineId) return true;
        }
        for (uint256 i; i < p.seated; ++i) {
            if (p.jurors[i] == machineId) return true;
        }
        return false;
    }

    function _unseat(Panel storage p) internal {
        for (uint256 i; i < p.seated; ++i) {
            bond.unlock(p.jurors[i], p.seat);
        }
    }

    /// @dev Clears a panel's seats and votes so round 1 starts empty.
    function _reopen(Panel storage p) internal {
        _unseat(p);
        delete p.jurors;
        delete p.commits;
        delete p.votes;
        p.seated = 0;
        p.revealed = 0;
        p.round = 1;
        p.state = PanelState.Open;
        p.drawBlock = uint64(block.number) + DRAW_DELAY;
    }
}
