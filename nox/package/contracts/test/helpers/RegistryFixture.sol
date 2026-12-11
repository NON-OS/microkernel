// SPDX-License-Identifier: AGPL-3.0-or-later
// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
pragma solidity 0.8.31;
import {Ids} from "../../src/lib/Ids.sol";
import {WorkFixture} from "./WorkFixture.sol";

/// @notice A city of bonded machines, an anchored release and helpers to
/// attest it, for the registry's tests.
abstract contract RegistryFixture is WorkFixture {
    bytes32 internal constant SOURCE = keccak256("source tree");
    bytes32 internal constant RECIPE = keccak256("nonos dev build recipe");
    bytes32 internal constant GOOD = keccak256("the release, rebuilt");
    bytes32 internal constant BAD = keccak256("a backdoored build");

    address internal publisher = makeAddr("publisher");
    address internal challenger = makeAddr("challenger");
    bytes32 internal anchorId;

    function setUp() public virtual override {
        super.setUp();
        grow(14);
        vm.prank(publisher);
        anchorId = registry.publish(SOURCE, RECIPE, GOOD);
        mint(challenger, 10_000 ether);
        vm.prank(challenger);
        nox.approve(address(registry), type(uint256).max);
    }

    function attestBy(uint256 i, bytes32 digest) internal {
        vm.prank(city[i].operator);
        registry.attest(anchorId, city[i].machineId, digest);
    }

    function registrySheet() internal view returns (bool) {
        return nox.balanceOf(address(registry)) == registry.totalCredit() + registry.held();
    }

    function claimId(bytes32 digest) internal view returns (bytes32) {
        return Ids.claim(anchorId, digest);
    }
}
