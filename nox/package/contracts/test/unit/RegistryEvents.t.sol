// SPDX-License-Identifier: AGPL-3.0-or-later
// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
pragma solidity 0.8.31;
import {Vm} from "forge-std/Vm.sol";
import {INoxReleaseRegistry as R} from "../../src/interfaces/INoxReleaseRegistry.sol";
import {Ids} from "../../src/lib/Ids.sol";
import {RegistryFixture} from "../helpers/RegistryFixture.sol";

/// @notice The release registry's logs: an anchor, its attestations and
/// their release, a challenge refuted (with one attester already gone),
/// upheld or failed, credit and its withdrawal, and new fees, each compared
/// field by field.
contract RegistryEventsTest is RegistryFixture {
    uint256 internal constant ABSENT = type(uint256).max;

    function _attestBad() private {
        for (uint256 i; i < 3; ++i) {
            attestBy(i, BAD);
        }
    }

    function _challenge() private returns (bytes32 juryId) {
        bytes32 expected = Ids.jury(
            address(jury),
            registry.SUBJECT_RELEASE(),
            keccak256(abi.encode(claimId(BAD), uint256(0))),
            0
        );
        vm.expectEmit(address(registry));
        emit R.Challenged(claimId(BAD), challenger, expected);
        vm.prank(challenger);
        juryId = registry.challenge(anchorId, BAD);
        assertEq(juryId, expected);
    }

    function test_anAnchorItsAttestationAndItsReleaseAreLogged() public {
        bytes32 source = keccak256("another source tree");
        bytes32 id = Ids.anchor(address(registry), publisher, source, RECIPE);
        vm.expectEmit(address(registry));
        emit R.Anchored(id, publisher, source, RECIPE, GOOD);
        vm.prank(publisher);
        registry.publish(source, RECIPE, GOOD);
        // The fixture's clock is a fixed date well inside uint64.
        // forge-lint: disable-next-line(unsafe-typecast)
        uint64 until = uint64(vm.getBlockTimestamp()) + registry.WINDOW();
        vm.expectEmit(address(registry));
        emit R.Attested(anchorId, city[0].machineId, GOOD, until);
        attestBy(0, GOOD);
        vm.warp(until);
        vm.expectEmit(address(registry));
        emit R.LockReleased(anchorId, city[0].machineId);
        registry.releaseLock(anchorId, city[0].machineId);
    }

    function test_aRefutationLogsEachSlashAndAnAttesterGone() public {
        _attestBad();
        vm.prank(address(work));
        bond.slashFor(city[2].machineId, makeAddr("prover"));
        bytes32 juryId = _challenge();
        vm.recordLogs();
        judge(juryId, all(0));
        Vm.Log[] memory logs = vm.getRecordedLogs();
        (uint256 refuted, uint256 slashed, uint256 gone) = (0, 0, 0);
        for (uint256 i; i < logs.length; ++i) {
            if (logs[i].emitter != address(registry)) continue;
            bytes32 sig = logs[i].topics[0];
            if (sig == R.Refuted.selector) {
                assertEq(logs[i].topics[1], claimId(BAD));
                ++refuted;
            } else if (sig == R.AttesterSlashed.selector) {
                assertEq(logs[i].topics[2], city[slashed].machineId);
                assertEq(logs[i].data, abi.encode(MIN_BOND));
                ++slashed;
            } else if (sig == R.AttesterGone.selector) {
                assertEq(logs[i].topics[2], city[2].machineId);
                ++gone;
            }
        }
        assertEq(refuted * 100 + slashed * 10 + gone, 121, "one refutation, two slashes, one gone");
    }

    function test_anUpheldOrFailedChallengeIsLogged() public {
        _attestBad();
        bytes32 juryId = _challenge();
        decide(juryId, all(1));
        vm.expectEmit(address(registry));
        emit R.Upheld(claimId(BAD));
        settleAppeal(jury, juryId);
        attestBy(3, GOOD);
        vm.prank(challenger);
        juryId = registry.challenge(anchorId, GOOD);
        judge(juryId, [uint256(1), 1, ABSENT, ABSENT, ABSENT]);
        vm.recordLogs();
        judge(juryId, [uint256(1), ABSENT, ABSENT, ABSENT, ABSENT]);
        Vm.Log[] memory logs = vm.getRecordedLogs();
        (bool credited, bool failed) = (false, false);
        for (uint256 i; i < logs.length; ++i) {
            if (logs[i].emitter != address(registry)) continue;
            if (logs[i].topics[0] == R.Credited.selector) {
                assertEq(logs[i].topics[1], bytes32(uint256(uint160(challenger))));
                assertEq(logs[i].data, abi.encode(JURY_FEE + ANCHOR_STAKE));
                credited = true;
            }
            if (logs[i].topics[0] == R.ChallengeFailed.selector) {
                assertEq(logs[i].topics[1], claimId(GOOD));
                failed = true;
            }
        }
        assertTrue(credited && failed, "the refund is credited and the failure logged");
        vm.expectEmit(address(registry));
        emit R.CreditWithdrawn(challenger, publisher, JURY_FEE + ANCHOR_STAKE);
        vm.prank(challenger);
        registry.withdrawCredit(publisher);
    }

    function test_newFeesAreLogged() public {
        vm.expectEmit(address(registry));
        emit R.FeesSet(7 ether, 9 ether);
        vm.prank(timelock);
        registry.setFees(7 ether, 9 ether);
    }
}
