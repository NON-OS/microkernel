// SPDX-License-Identifier: AGPL-3.0-or-later
// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
pragma solidity 0.8.31;
import {IERC20} from "@openzeppelin/contracts/token/ERC20/IERC20.sol";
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
    /// J2: a draw seats only when this many machines it may seat remain.
    uint256 internal constant MIN_DRAWABLE = 11;
    uint8 internal constant BITS = 8;
    uint64 internal constant DRAW_DELAY = 5;
    uint64 internal constant COMMIT_WINDOW = 2 days;
    uint64 internal constant REVEAL_WINDOW = 2 days;
    uint64 public constant APPEAL_WINDOW = 2 days;
    /// An appeal deposits this many seat locks.
    uint256 public constant APPEAL_SEATS = 5;
    uint8 internal constant ROUND_APPEAL = 2;
    /// The bond epoch (DrawTree.EPOCH_BLOCKS): a panel is drawn in the epoch
    /// of its draw block, on the bond as it stood when that epoch began.
    uint256 internal constant EPOCH_BLOCKS = 7200;

    INoxMachineBond public immutable bond;
    address public immutable settlement;
    IERC20 public immutable nox;

    mapping(bytes32 => Panel) internal panels;
    /// Contracts besides the settlement that may open panels, fixed at
    /// construction; each must be a client of the bond too.
    mapping(address => bool) public isClient;
    /// Who opened each panel, and is told its verdict.
    mapping(bytes32 => address) public clientOf;
    mapping(bytes32 => Decision) internal decisions;
    /// The first panel each appeal panel re-judges.
    mapping(bytes32 => bytes32) public appealOf;
    mapping(address => uint256) public credit;
    /// NOX held as appeal deposits, and owed as credit (I21).
    uint256 public held;
    uint256 public totalCredit;
    /// Panels waiting for a draw, in the order they opened (review J1):
    /// only the one at the head may be drawn.
    mapping(uint256 => bytes32) public queued;
    uint256 public queueHead;
    uint256 public queueTail;

    constructor(INoxMachineBond bond_, address settlement_, address[] memory clients_) {
        if (bond_.jury() != address(this) || bond_.settlement() != settlement_) revert NotPaired();
        if (IVerdictSink(settlement_).jury() != address(this)) revert NotPaired();
        bond = bond_;
        settlement = settlement_;
        nox = bond_.nox();
        for (uint256 i; i < clients_.length; ++i) {
            if (!bond_.isClient(clients_[i])) revert NotPaired();
            isClient[clients_[i]] = true;
        }
    }

    function panelOf(bytes32 juryId) external view returns (Panel memory) {
        return panels[juryId];
    }

    function decisionOf(bytes32 juryId) external view returns (Decision memory) {
        return decisions[juryId];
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
            bond.unseat(p.jurors[i], p.seat);
        }
    }

    function _enqueue(bytes32 juryId) internal {
        queued[queueTail++] = juryId;
    }

    /// @dev A draw block DRAW_DELAY ahead, inside the current epoch, or the
    /// same delay into the next epoch when the current one ends first.
    function _drawBlock() internal view returns (uint64) {
        uint256 b = block.number + DRAW_DELAY;
        if (b / EPOCH_BLOCKS != block.number / EPOCH_BLOCKS) {
            b = (block.number / EPOCH_BLOCKS + 1) * EPOCH_BLOCKS + DRAW_DELAY;
        }
        return uint64(b);
    }

    /// @dev Clears the settled seats and votes of a panel so round 1 starts
    /// empty, and queues it for a new draw.
    function _reopen(bytes32 juryId, Panel storage p) internal {
        delete p.jurors;
        delete p.commits;
        delete p.votes;
        p.seated = 0;
        p.revealed = 0;
        p.round = 1;
        p.state = PanelState.Open;
        p.drawBlock = _drawBlock();
        _enqueue(juryId);
    }
}
