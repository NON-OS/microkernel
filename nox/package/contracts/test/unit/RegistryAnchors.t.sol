// SPDX-License-Identifier: AGPL-3.0-or-later
// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
pragma solidity 0.8.31;
import {Guarded} from "../../src/common/Guarded.sol";
import {INoxReleaseRegistry as R} from "../../src/interfaces/INoxReleaseRegistry.sol";
import {INoxMachineBondTypes} from "../../src/interfaces/INoxMachineBondTypes.sol";
import {Ids} from "../../src/lib/Ids.sol";
import {RegistryFixture} from "../helpers/RegistryFixture.sol";

/// @notice RELEASE-REGISTRY.md R1 to R5: anchoring, attesting, the lock
/// window and the quorum.
contract RegistryAnchorsTest is RegistryFixture {
    function test_aReleaseIsAnchoredOnceByItsPublisher() public view {
        R.Anchor memory a = registry.anchorOf(anchorId);
        assertEq(a.publisher, publisher);
        assertEq(a.digest, GOOD);
        assertEq(anchorId, Ids.anchor(address(registry), publisher, SOURCE, RECIPE));
    }

    function test_refusesAnAnchorTwiceOrAZeroDigest() public {
        vm.prank(publisher);
        vm.expectRevert(abi.encodeWithSelector(R.AlreadyAnchored.selector, anchorId));
        registry.publish(SOURCE, RECIPE, BAD);
        vm.expectRevert(R.ZeroDigest.selector);
        registry.publish(SOURCE, RECIPE, bytes32(0));
    }

    function test_anAttesterLocksASeatForTheWindow() public {
        uint256 lockedBefore = bond.machineOf(city[0].machineId).locked;
        attestBy(0, GOOD);
        assertEq(bond.machineOf(city[0].machineId).locked, lockedBefore + bond.seatLock());
        uint256 until = vm.getBlockTimestamp() + 7 days;
        vm.expectRevert(abi.encodeWithSelector(R.StillLocked.selector, until));
        registry.releaseLock(anchorId, city[0].machineId);
        vm.warp(until);
        registry.releaseLock(anchorId, city[0].machineId);
        assertEq(bond.machineOf(city[0].machineId).locked, lockedBefore);
        vm.expectRevert(abi.encodeWithSelector(R.AlreadyReleased.selector, city[0].machineId));
        registry.releaseLock(anchorId, city[0].machineId);
    }

    function test_onlyTheOperatorAttestsAndOnlyOncePerRelease() public {
        vm.expectRevert(R.NotOperator.selector);
        registry.attest(anchorId, city[0].machineId, GOOD);
        attestBy(0, GOOD);
        vm.expectRevert(abi.encodeWithSelector(R.AlreadyAttested.selector, city[0].machineId));
        attestBy(0, BAD);
        vm.expectRevert(abi.encodeWithSelector(R.UnknownAnchor.selector, bytes32(uint256(1))));
        registry.attest(bytes32(uint256(1)), city[1].machineId, GOOD);
    }

    function test_aDigestTakesAtMostNineAttesters() public {
        for (uint256 i; i < 9; ++i) {
            attestBy(i, GOOD);
        }
        vm.expectRevert(R.TooManyAttesters.selector);
        attestBy(9, GOOD);
        attestBy(9, BAD);
    }

    function test_aDigestCountsWithThreeAttestersOnceEveryWindowPassed() public {
        uint256 t0 = vm.getBlockTimestamp();
        attestBy(0, GOOD);
        attestBy(1, GOOD);
        vm.warp(t0 + 1 days);
        attestBy(2, GOOD);
        assertFalse(registry.reproduced(anchorId, GOOD), "a window is still open");
        vm.warp(t0 + 8 days - 1);
        assertFalse(registry.reproduced(anchorId, GOOD), "the third attester's window");
        vm.warp(t0 + 8 days);
        assertTrue(registry.reproduced(anchorId, GOOD));
        assertFalse(registry.reproduced(anchorId, BAD));
    }

    function test_theGuardianPausesNewWorkButNeverALockRelease() public {
        uint256 t0 = vm.getBlockTimestamp();
        attestBy(0, GOOD);
        vm.prank(guardian);
        registry.pause();
        vm.expectRevert(Guarded.IsPaused.selector);
        attestBy(1, GOOD);
        vm.expectRevert(Guarded.IsPaused.selector);
        registry.publish(SOURCE, keccak256("another"), GOOD);
        vm.expectRevert(Guarded.IsPaused.selector);
        registry.challenge(anchorId, GOOD);
        vm.warp(t0 + 7 days);
        registry.releaseLock(anchorId, city[0].machineId);
        vm.prank(guardian);
        vm.expectRevert(Guarded.NotTimelock.selector);
        registry.unpause();
        assertEq(
            uint8(bond.machineOf(city[0].machineId).status),
            uint8(INoxMachineBondTypes.Status.Active)
        );
    }
}
