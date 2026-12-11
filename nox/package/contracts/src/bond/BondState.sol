// SPDX-License-Identifier: AGPL-3.0-or-later
// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
pragma solidity 0.8.31;
import {IERC20} from "@openzeppelin/contracts/token/ERC20/IERC20.sol";
import {ReentrancyGuard} from "@openzeppelin/contracts/utils/ReentrancyGuard.sol";
import {INoxMachineBond} from "../interfaces/INoxMachineBond.sol";
import {DrawTree} from "../lib/DrawTree.sol";
import {Guarded} from "../common/Guarded.sol";

/// @notice Storage, immutables and the shared helpers of NoxMachineBond. Every
/// other bond module reads and writes machines only through this contract.
abstract contract BondState is INoxMachineBond, Guarded, ReentrancyGuard {
    using DrawTree for DrawTree.Tree;

    uint64 public constant EXIT_DELAY = 21 days;
    /// How long new bond waits before it weighs in the jury draw.
    uint64 public constant WARMUP = 7 days;
    uint256 internal constant ACC = 1e18;

    IERC20 public immutable nox;
    address public immutable treasury;
    address public immutable settlement;
    address public immutable jury;

    uint256 public minBond;
    uint256 public cap;
    uint256 public totalBonded;
    uint256 public totalActiveBond;
    uint256 public accRewardPerBond;
    uint256 public undistributed;
    uint32 internal slots;

    mapping(bytes32 => Machine) internal machines;
    mapping(uint32 => bytes32) internal machineAtSlot;
    mapping(bytes32 => mapping(uint32 => bytes32)) public attestedRelease;
    mapping(bytes32 => Release) public releases;
    mapping(bytes32 => bool) public enrolRoots;
    mapping(address => uint256) public credit;
    /// Contracts besides the settlement and the jury that may lock and
    /// slash, fixed at construction (abi/NOX_WORK_V1_2.md).
    mapping(address => bool) public isClient;
    /// Bond added but not yet in the draw tree, and when it may enter.
    mapping(bytes32 => uint256) public warming;
    mapping(bytes32 => uint64) public warmAt;
    DrawTree.Tree internal tree;

    constructor(
        IERC20 nox_,
        address treasury_,
        address settlement_,
        address jury_,
        address[] memory clients_
    ) {
        if (address(nox_) == address(0) || treasury_ == address(0)) {
            revert ZeroAddress();
        }
        if (settlement_ == address(0) || jury_ == address(0)) revert ZeroAddress();
        nox = nox_;
        treasury = treasury_;
        settlement = settlement_;
        jury = jury_;
        for (uint256 i; i < clients_.length; ++i) {
            if (clients_[i] == address(0)) revert ZeroAddress();
            isClient[clients_[i]] = true;
        }
    }

    /// @dev The settlement, the jury, or a client fixed at construction.
    function _locker(address who) internal view returns (bool) {
        return who == settlement || who == jury || isClient[who];
    }

    function _machine(bytes32 machineId) internal view returns (Machine storage m) {
        m = machines[machineId];
        if (m.status == Status.None) revert UnknownMachine(machineId);
    }

    function _live(bytes32 release) internal view returns (bool) {
        Release storage r = releases[release];
        return r.published && !r.revoked;
    }

    function _pending(Machine storage m) internal view returns (uint256) {
        if (m.status != Status.Active) return 0;
        return m.bond * accRewardPerBond / ACC - m.rewardDebt;
    }

    /// @dev Moves a machine's accrued slash share into its owner's credit.
    /// Call before any change to its bond or status, then _rebase after.
    function _harvest(Machine storage m) internal {
        uint256 due = _pending(m);
        if (due != 0) credit[m.owner] += due;
    }

    function _rebase(Machine storage m) internal {
        m.rewardDebt = m.status == Status.Active ? m.bond * accRewardPerBond / ACC : 0;
    }

    /// @dev New bond joins the slash-share base at once and the draw tree
    /// only after WARMUP (warm), so a bond added just before a draw buys no
    /// seat. Adding more restarts the wait for all of it still warming.
    function _weighIn(bytes32 machineId, uint256 amount) internal {
        totalActiveBond += amount;
        uint256 w = warming[machineId] + amount;
        uint64 at = uint64(block.timestamp) + WARMUP;
        (warming[machineId], warmAt[machineId]) = (w, at);
        emit Warming(machineId, w, at);
    }

    /// @dev Takes all of an active machine's bond out, warm or not.
    function _weighOut(bytes32 machineId, Machine storage m) internal {
        tree.sub(m.slot, m.bond - warming[machineId]);
        totalActiveBond -= m.bond;
        warming[machineId] = 0;
    }

    function _distribute(uint256 amount) internal {
        uint256 pot = amount + undistributed;
        if (totalActiveBond == 0) {
            undistributed = 0;
            credit[treasury] += pot;
            return;
        }
        uint256 perBond = pot * ACC / totalActiveBond;
        accRewardPerBond += perBond;
        undistributed = pot - perBond * totalActiveBond / ACC;
    }

    function _withinCap(uint256 added) internal view {
        uint256 total = totalBonded + added;
        if (total > cap) revert OverCap(total, cap);
    }
}
