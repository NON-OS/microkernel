// SPDX-License-Identifier: AGPL-3.0-or-later
// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
pragma solidity 0.8.31;
import {Test} from "forge-std/Test.sol";
import {NoxMachineBond} from "../../src/NoxMachineBond.sol";
import {MockNox} from "../helpers/MockNox.sol";

/// @notice Drives the bond's warm-up with bounded random top-ups, warms,
/// exits and time; each call either succeeds or is skipped.
contract BondHandler is Test {
    NoxMachineBond internal bond;
    MockNox internal nox;
    bytes32[] public machineIds;
    address[] internal owners;

    constructor(NoxMachineBond bond_, MockNox nox_, bytes32[] memory ids, address[] memory own) {
        (bond, nox, machineIds, owners) = (bond_, nox_, ids, own);
        nox.mint(address(this), 1e30);
        nox.approve(address(bond), type(uint256).max);
    }

    function count() external view returns (uint256) {
        return machineIds.length;
    }

    function topUp(uint256 which, uint96 amount) external {
        bytes32 id = machineIds[which % machineIds.length];
        amount = uint96(bound(amount, 1, 1e22));
        (bool ok,) = address(bond).call(abi.encodeCall(bond.topUpBond, (id, amount)));
        ok;
    }

    function warm(uint256 which) external {
        bytes32 id = machineIds[which % machineIds.length];
        if (bond.warming(id) == 0 || block.timestamp < bond.warmAt(id)) return;
        bond.warm(id);
    }

    function exit(uint256 which) external {
        uint256 i = which % machineIds.length;
        vm.prank(owners[i]);
        (bool ok,) = address(bond).call(abi.encodeCall(bond.requestExit, (machineIds[i])));
        ok;
    }

    function wait(uint32 dt) external {
        vm.warp(block.timestamp + bound(dt, 1, 10 days));
    }
}
