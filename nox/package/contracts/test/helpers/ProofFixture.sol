// SPDX-License-Identifier: AGPL-3.0-or-later
// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
pragma solidity 0.8.31;
import {Ids} from "../../src/lib/Ids.sol";
import {WorkFixture} from "./WorkFixture.sol";

/// @notice A city of bonded machines and a posted proof bounty, with helpers
/// to commit and reveal proofs, for NoxProofBounty's tests.
abstract contract ProofFixture is WorkFixture {
    bytes32 internal constant STATEMENT = keccak256("theorem sorted_insert_sorted (sealed)");
    uint256 internal constant REWARD = 400 ether;

    address internal poster = makeAddr("poster");
    bytes32 internal bountyId;
    uint64 internal t0;

    function setUp() public virtual override {
        super.setUp();
        grow(14);
        mint(poster, 10_000 ether);
        vm.prank(poster);
        nox.approve(address(proofs), type(uint256).max);
        // The fixture's clock is a fixed date well inside uint64.
        // forge-lint: disable-next-line(unsafe-typecast)
        t0 = uint64(vm.getBlockTimestamp());
        vm.prank(poster);
        bountyId = proofs.post(STATEMENT, REWARD, t0 + 3 days, t0 + 5 days);
    }

    function proofOf(uint256 i) internal pure returns (bytes32) {
        return keccak256(abi.encode("proof", i));
    }

    function commitBy(uint256 i) internal {
        bytes32 c = Ids.proofCommit(bountyId, city[i].machineId, proofOf(i), bytes32(i));
        vm.prank(city[i].operator);
        proofs.commit(bountyId, city[i].machineId, c);
    }

    function revealBy(uint256 i) internal {
        vm.prank(city[i].operator);
        proofs.reveal(bountyId, city[i].machineId, proofOf(i), bytes32(i));
    }

    function proofSheet() internal view returns (bool) {
        return nox.balanceOf(address(proofs)) == proofs.totalCredit() + proofs.held();
    }
}
