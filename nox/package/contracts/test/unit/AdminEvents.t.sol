// SPDX-License-Identifier: AGPL-3.0-or-later
// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
pragma solidity 0.8.31;
import {Guarded} from "../../src/common/Guarded.sol";
import {INoxMachineBondTypes as B} from "../../src/interfaces/INoxMachineBondTypes.sol";
import {IWorkEvents} from "../../src/interfaces/IWorkEvents.sol";
import {Ids} from "../../src/lib/Ids.sol";
import {WorkFixture} from "../helpers/WorkFixture.sol";

/// @notice The logs of every governance action (GOVERNANCE.md): what the
/// timelock sets on the bond and the settlement, the guardian's revocation,
/// and a pause by the guardian lifted by the timelock on each of the four
/// guarded contracts. The registry's and proof bounty's fee logs are
/// checked in RegistryEvents.t.sol and ProofEvents.t.sol.
contract AdminEventsTest is WorkFixture {
    function test_theBondsGovernanceIsLogged() public {
        bytes32 select = keccak256("selection");
        bytes32 digest = keccak256("another release");
        bytes32 id = Ids.image(select, digest);
        vm.startPrank(timelock);
        vm.expectEmit(address(bond));
        emit B.ReleasePublished(id, keccak256("source"));
        bond.publishRelease(select, digest, keccak256("source"));
        vm.expectEmit(address(bond));
        emit B.EnrolRootSet(keccak256("root"), true);
        bond.setEnrolRoot(keccak256("root"), true);
        vm.expectEmit(address(bond));
        emit B.MinBondSet(2_000 ether);
        bond.setMinBond(2_000 ether);
        vm.expectEmit(address(bond));
        emit B.CapSet(5_000_000 ether);
        bond.setCap(5_000_000 ether);
        vm.stopPrank();
        vm.expectEmit(address(bond));
        emit B.ReleaseRevoked(id);
        vm.prank(guardian);
        bond.revokeRelease(id);
    }

    function test_theSettlementsGovernanceIsLogged() public {
        vm.startPrank(timelock);
        vm.expectEmit(address(work));
        emit IWorkEvents.FeeBpsSet(250);
        work.setFeeBps(250);
        vm.expectEmit(address(work));
        emit IWorkEvents.JuryFeeSet(60 ether);
        work.setJuryFee(60 ether);
        vm.expectEmit(address(work));
        emit IWorkEvents.CapSet(7_000 ether);
        work.setCap(7_000 ether);
        vm.stopPrank();
    }

    function test_aPauseAndItsLiftAreLoggedOnEachGuardedContract() public {
        address[4] memory guarded =
            [address(bond), address(work), address(registry), address(proofs)];
        for (uint256 i; i < 4; ++i) {
            vm.expectEmit(guarded[i]);
            emit Guarded.Paused(guardian);
            vm.prank(guardian);
            Guarded(guarded[i]).pause();
            vm.expectEmit(guarded[i]);
            emit Guarded.Unpaused();
            vm.prank(timelock);
            Guarded(guarded[i]).unpause();
        }
    }
}
