// SPDX-License-Identifier: AGPL-3.0-or-later
// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
pragma solidity 0.8.31;
import {Ids} from "../../src/lib/Ids.sol";
import {ProofFixture} from "./ProofFixture.sol";

/// @notice A sealed-tests proof bounty with three claims (1 and 2 revealed),
/// seal keys for every other machine, and its first panel drawn.
abstract contract SealedFixture is ProofFixture {
    bytes32 internal publicId;
    bytes32 internal juryId;

    function setUp() public virtual override {
        super.setUp();
        publicId = bountyId;
        bytes32 next = Ids.proofBounty(address(proofs), poster, proofs.postNonce(poster));
        vm.prank(poster);
        bountyId = proofs.postSealed(
            Ids.vault(next, keccak256("tests"), keccak256("key")), REWARD, t0 + 3 days, t0 + 5 days
        );
        assertEq(bountyId, next);
        for (uint256 i = 3; i < city.length; ++i) {
            vm.prank(city[i].operator);
            proofs.setSealKey(city[i].machineId, keccak256(abi.encode("x25519", i)));
        }
        commitBy(0);
        commitBy(1);
        commitBy(2);
        vm.warp(t0 + 3 days);
        revealBy(1);
        revealBy(2);
        vm.warp(t0 + 5 days);
        juryId = proofs.judge(bountyId);
        vm.roll(block.number + 6);
        jury.draw(juryId);
    }

    function wraps() internal pure returns (bytes[5] memory w) {
        for (uint256 i; i < 5; ++i) {
            w[i] = new bytes(80);
        }
    }

    function sealPanel(bytes32 panelId) internal {
        vm.prank(poster);
        proofs.seal(bountyId, panelId, wraps());
    }
}
