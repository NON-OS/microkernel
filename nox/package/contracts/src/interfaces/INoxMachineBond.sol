// SPDX-License-Identifier: AGPL-3.0-or-later
// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
pragma solidity 0.8.31;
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
    function slashFor(bytes32 machineId, address prover) external returns (uint256 amount);

    function machineOf(bytes32 machineId) external view returns (Machine memory);
    function isActive(bytes32 machineId) external view returns (bool);
    function freeBond(bytes32 machineId) external view returns (uint256);
    function seatLock() external view returns (uint256);
    function drawWeight() external view returns (uint256);
    function sample(uint256 target) external view returns (bytes32 machineId);
    function verifyStatement(Statements.Statement calldata s, bytes calldata sig)
        external
        view
        returns (bool);
    function ownerOf(bytes32 machineId) external view returns (address);
    function operatorOf(bytes32 machineId) external view returns (address);
    function settlement() external view returns (address);
    function jury() external view returns (address);
    function isClient(address who) external view returns (bool);
    function warm(bytes32 machineId) external;
    function warming(bytes32 machineId) external view returns (uint256);
    function warmAt(bytes32 machineId) external view returns (uint64);
}
