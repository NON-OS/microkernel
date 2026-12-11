// SPDX-License-Identifier: AGPL-3.0-or-later
// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
pragma solidity 0.8.31;
import {IWorkEvents} from "../../src/interfaces/IWorkEvents.sol";
import {IWorkTypes} from "../../src/interfaces/IWorkTypes.sol";
import {Ids} from "../../src/lib/Ids.sol";
import {Statements} from "../../src/lib/Statements.sol";
import {WorkFixture} from "../helpers/WorkFixture.sol";

contract WorkBountiesTest is WorkFixture {
    address internal poster = makeAddr("poster");
    bytes32 internal constant VAULT_HASH = keccak256("encrypted hidden tests");
    bytes32 internal constant VAULT_KEY = keccak256("vault key");
    bytes32 internal bountyId;
    Rig internal a;
    Rig internal b;

    function setUp() public override {
        super.setUp();
        grow(9);
        a = city[7];
        b = city[8];
        funded(poster, 10_000 ether);
        bytes32 id = Ids.bounty(address(work), poster, 0);
        vm.prank(poster);
        bountyId = work.post(
            Ids.vault(id, VAULT_HASH, VAULT_KEY),
            1_000 ether,
            uint64(block.timestamp + 7 days),
            uint64(block.timestamp + 9 days)
        );
    }

    function _claim(Rig memory g, bytes32 solution) private {
        Statements.Statement memory s = statement(g, Statements.CLAIM, bountyId, 0, solution);
        bytes memory sig = sign(g, s);
        work.claimBounty(bountyId, s, sig);
    }

    function test_theEarliestPassingClaimWins() public {
        _claim(a, "solution a");
        _claim(b, "solution b");
        vm.warp(block.timestamp + 7 days);
        vm.prank(poster);
        work.openVault(bountyId, VAULT_HASH, VAULT_KEY);
        judge(Ids.jury(address(jury), 1, bountyId, 0), [uint256(2), 2, 2, 3, 0]);
        assertEq(work.credit(b.owner), 950 ether);
        assertEq(work.credit(a.owner), 0);
        assertEq(bond.machineOf(a.machineId).locked, 0);
        assertEq(uint8(work.bountyOf(bountyId).state), uint8(IWorkTypes.BountyState.Closed));
        assertTrue(balanceSheet());
    }

    function test_noPassingClaimReturnsTheRewardToThePoster() public {
        _claim(a, "solution a");
        vm.warp(block.timestamp + 7 days);
        vm.prank(poster);
        work.openVault(bountyId, VAULT_HASH, VAULT_KEY);
        judge(Ids.jury(address(jury), 1, bountyId, 0), all(0));
        assertEq(work.credit(poster), 1_000 ether);
        assertTrue(balanceSheet());
    }

    function test_theVaultMustBeTheOneCommitted() public {
        _claim(a, "solution a");
        vm.warp(block.timestamp + 7 days);
        vm.prank(poster);
        vm.expectRevert(IWorkEvents.VaultMismatch.selector);
        work.openVault(bountyId, VAULT_HASH, keccak256("other key"));
    }

    function test_claimsCloseAtTheDeadlineAndOnePerMachine() public {
        _claim(a, "solution a");
        Statements.Statement memory s = statement(a, Statements.CLAIM, bountyId, 1, "again");
        bytes memory sig = sign(a, s);
        vm.expectRevert(IWorkEvents.AlreadyClaimed.selector);
        work.claimBounty(bountyId, s, sig);
        vm.warp(block.timestamp + 7 days);
        s = statement(b, Statements.CLAIM, bountyId, 0, "late");
        sig = sign(b, s);
        vm.expectRevert(IWorkEvents.TooLate.selector);
        work.claimBounty(bountyId, s, sig);
    }

    function test_anUnopenedVaultLapsesToTheClaimants() public {
        _claim(a, "solution a");
        _claim(b, "solution b");
        vm.warp(block.timestamp + 9 days);
        work.lapseBounty(bountyId);
        assertEq(work.credit(a.owner) + work.credit(b.owner), 1_000 ether + JURY_FEE);
        assertEq(work.credit(b.owner), (1_000 ether + JURY_FEE) / 2);
        assertEq(bond.machineOf(b.machineId).locked, 0);
        assertTrue(balanceSheet());
    }

    function test_theVaultOpensOnlyAfterClaimsClose() public {
        vm.prank(poster);
        vm.expectRevert(IWorkEvents.TooEarly.selector);
        work.openVault(bountyId, VAULT_HASH, VAULT_KEY);
    }
}
