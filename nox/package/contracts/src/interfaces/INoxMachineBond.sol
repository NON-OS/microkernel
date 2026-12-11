// SPDX-License-Identifier: AGPL-3.0-or-later
// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
pragma solidity 0.8.31;
import {IERC20} from "@openzeppelin/contracts/token/ERC20/IERC20.sol";
import {Statements} from "../lib/Statements.sol";
import {INoxMachineBondTypes} from "./INoxMachineBondTypes.sol";

/// @notice NoxMachineBond's interface (abi/NOX_WORK_V1.md section 6).
interface INoxMachineBond is INoxMachineBondTypes {
    function register(
        Registration calldata r,
        bytes calldata quoteInfo,
        bytes32 sigR,
        bytes32 sigS,
        bytes32[] calldata enrolProof,
        uint256 amount
    ) external returns (bytes32 machineId);
    function reattest(
        bytes32 machineId,
        bytes32 release,
        uint64 refBlock,
        bytes calldata quoteInfo,
        bytes32 sigR,
        bytes32 sigS
    ) external;
    function registerBound(
        Registration calldata r,
        Posture calldata p,
        bytes calldata quoteInfo,
        bytes32 sigR,
        bytes32 sigS,
        bytes32[] calldata enrolProof,
        uint256 amount
    ) external returns (bytes32 machineId);
    function reattestBound(
        bytes32 machineId,
        bytes32 release,
        uint64 refBlock,
        Posture calldata p,
        bytes calldata quoteInfo,
        bytes32 sigR,
        bytes32 sigS
    ) external;
    function topUpBond(bytes32 machineId, uint256 amount) external;
    function requestExit(bytes32 machineId) external;
    function withdrawBond(bytes32 machineId) external;
    function claimRewards(bytes32 machineId) external;
    function withdrawCredit(address to) external;
    function proveEquivocation(
        Statements.Statement calldata a,
        bytes calldata sigA,
        Statements.Statement calldata b,
        bytes calldata sigB
    ) external;
    function proveContradiction(Statements.Statement calldata s, bytes calldata sig) external;

    function lock(bytes32 machineId, uint256 amount) external;
    function unlock(bytes32 machineId, uint256 amount) external;
    function seat(bytes32 machineId, uint256 amount) external;
    function unseat(bytes32 machineId, uint256 amount) external;
    function settleOwing(bytes32 machineId) external;
    function drawable(bytes32 machineId, uint256 amount) external view returns (bool);
    function owingOf(bytes32 machineId) external view returns (uint256 owed, uint256 debt);
    function slashFor(bytes32 machineId, address prover) external returns (uint256 amount);

    function machineOf(bytes32 machineId) external view returns (Machine memory);
    function isActive(bytes32 machineId) external view returns (bool);
    function freeBond(bytes32 machineId) external view returns (uint256);
    function seatLock() external view returns (uint256);
    function drawWeight() external view returns (uint256);
    /// @return The machines a draw in this epoch can count on (J2).
    function drawCount() external view returns (uint256);
    /// @notice Brings the draw weight of a machine to what it should be now.
    function prune(bytes32 machineId) external;
    /// @return Whether new jury work may start (J2).
    function juryReady() external view returns (bool);
    function sample(uint256 target) external view returns (bytes32 machineId);
    function verifyStatement(Statements.Statement calldata s, bytes calldata sig)
        external
        view
        returns (bool);
    function ownerOf(bytes32 machineId) external view returns (address);
    function operatorOf(bytes32 machineId) external view returns (address);
    function settlement() external view returns (address);
    function jury() external view returns (address);
    function nox() external view returns (IERC20);
    function isClient(address who) external view returns (bool);
    function warm(bytes32 machineId) external;
    function warming(bytes32 machineId) external view returns (uint256);
    function warmAt(bytes32 machineId) external view returns (uint64);
    function forfeit(bytes32[] calldata losers, uint256 each, address[] calldata winners)
        external
        returns (uint256 taken);
}
