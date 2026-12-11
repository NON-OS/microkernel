// SPDX-License-Identifier: AGPL-3.0-or-later
// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
pragma solidity 0.8.31;
import {Guarded} from "../../src/common/Guarded.sol";
import {INoxMachineBondTypes} from "../../src/interfaces/INoxMachineBondTypes.sol";
import {BondFixture} from "../helpers/BondFixture.sol";

contract BondAttestTest is BondFixture {
    function test_pauseStopsRegistrationOnlyTheTimelockLiftsIt() public {
        vm.prank(guardian);
        bond.pause();
        Rig memory g = newRig();
        enrol(g);
        (bytes memory q, bytes32 r, bytes32 s) = quoteFor(g, DIGEST);
        vm.expectRevert(Guarded.IsPaused.selector);
        bond.register(registration(g), q, r, s, new bytes32[](0), MIN_BOND);
        vm.prank(guardian);
        vm.expectRevert(Guarded.NotTimelock.selector);
        bond.unpause();
        vm.prank(timelock);
        bond.unpause();
        register(g, MIN_BOND);
    }

    function test_reattestsOntoANewRelease() public {
        Rig memory g = registered(MIN_BOND);
        bytes32 next = keccak256("pcr digest of release 0.9.4");
        bytes32 selectHash = sha256(hex"00000001000b03910200");
        vm.prank(timelock);
        bytes32 rel2 = bond.publishRelease(selectHash, next, bytes32(0));
        vm.prank(guardian);
        bond.revokeRelease(release);
        assertFalse(bond.isActive(g.machineId));
        (bytes memory q, bytes32 r, bytes32 s) = quoteFor(g, next);
        vm.expectEmit(address(bond));
        emit INoxMachineBondTypes.Reattested(g.machineId, 1, rel2);
        vm.prank(g.operator);
        bond.reattest(g.machineId, rel2, uint64(block.number - 1), q, r, s);
        assertTrue(bond.isActive(g.machineId));
        assertEq(bond.attestedRelease(g.machineId, 1), rel2);
        assertEq(bond.attestedRelease(g.machineId, 0), release);
    }
}
