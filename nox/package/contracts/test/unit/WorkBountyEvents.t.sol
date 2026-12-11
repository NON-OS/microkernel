// SPDX-License-Identifier: AGPL-3.0-or-later
// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
pragma solidity 0.8.31;
import {Vm} from "forge-std/Vm.sol";
import {IWorkEvents} from "../../src/interfaces/IWorkEvents.sol";
import {Ids} from "../../src/lib/Ids.sol";
import {Statements} from "../../src/lib/Statements.sol";
import {WorkFixture} from "../helpers/WorkFixture.sol";

/// @notice The settlement's bounty, score and pool logs: a bounty posted,
/// claimed and its vault opened, closed each of its four ways, a score
/// challenged, and a creator pool claimed, field by field.
contract WorkBountyEventsTest is WorkFixture {
    bytes32 internal constant VAULT_HASH = keccak256("encrypted hidden tests");
    bytes32 internal constant VAULT_KEY = keccak256("vault key");
    address internal poster = makeAddr("poster");
    bytes32 internal bountyId;
    uint64 internal claimEnd;

    function setUp() public override {
        super.setUp();
        grow(9);
        funded(poster, 10_000 ether);
        // The fixture's clock is a fixed date well inside uint64.
        // forge-lint: disable-next-line(unsafe-typecast)
        claimEnd = uint64(vm.getBlockTimestamp() + 7 days);
        bountyId = Ids.bounty(address(work), poster, 0);
        vm.expectEmit(address(work));
        emit IWorkEvents.BountyPosted(bountyId, poster, 1_000 ether, claimEnd, claimEnd + 2 days);
        vm.prank(poster);
        work.post(
            Ids.vault(bountyId, VAULT_HASH, VAULT_KEY), 1_000 ether, claimEnd, claimEnd + 2 days
        );
    }

    function _claim(uint256 i, uint8 index) private {
        bytes32 solution = keccak256(abi.encode("solution", i));
        Statements.Statement memory s = statement(city[i], Statements.CLAIM, bountyId, 0, solution);
        bytes memory sig = sign(city[i], s);
        vm.expectEmit(address(work));
        emit IWorkEvents.BountyClaimed(bountyId, city[i].machineId, index, solution);
        work.claimBounty(bountyId, s, sig);
    }

    /// @dev The outcome and winner of the one BountyClosed in `logs`.
    function _closed(Vm.Log[] memory logs) private view returns (bytes memory data) {
        uint256 n;
        for (uint256 i; i < logs.length; ++i) {
            if (logs[i].emitter != address(work)) continue;
            if (logs[i].topics[0] != IWorkEvents.BountyClosed.selector) continue;
            assertEq(logs[i].topics[1], bountyId);
            (data, n) = (logs[i].data, n + 1);
        }
        assertEq(n, 1, "closed once");
    }

    function _judged(uint256[5] memory votes) private returns (bytes memory) {
        _claim(7, 0);
        _claim(8, 1);
        vm.warp(claimEnd);
        vm.expectEmit(address(work));
        emit IWorkEvents.VaultOpened(bountyId, VAULT_HASH, VAULT_KEY);
        vm.prank(poster);
        work.openVault(bountyId, VAULT_HASH, VAULT_KEY);
        bytes32 juryId = Ids.jury(address(jury), 1, bountyId, 0);
        decide(juryId, votes);
        vm.recordLogs();
        settleAppeal(jury, juryId);
        return _closed(vm.getRecordedLogs());
    }

    function test_aWonBountyIsLoggedWithItsWinner() public {
        assertEq(_judged(all(2)), abi.encode(uint8(1), city[8].machineId));
    }

    function test_anUnmetBountyIsLogged() public {
        assertEq(_judged(all(0)), abi.encode(uint8(2), bytes32(0)));
    }

    function test_aLapsedOrVoidBountyIsLogged() public {
        _claim(7, 0);
        vm.warp(claimEnd + 2 days);
        vm.expectEmit(address(work));
        emit IWorkEvents.BountyClosed(bountyId, 3, bytes32(0));
        work.lapseBounty(bountyId);
        bountyId = Ids.bounty(address(work), poster, 1);
        vm.prank(poster);
        work.post(bytes32(0), 1 ether, claimEnd + 3 days, claimEnd + 5 days);
        vm.warp(claimEnd + 5 days);
        vm.expectEmit(address(work));
        emit IWorkEvents.BountyClosed(bountyId, 4, bytes32(0));
        work.lapseBounty(bountyId);
    }

    function test_aScoreChallengeAndAPoolClaimAreLogged() public {
        address payout = makeAddr("payout");
        bytes32 id = listed(city[0], listing(3, 1, 100 ether, payout, keccak256("score 97")));
        uint64 epoch = work.epochNow();
        vm.prank(poster);
        work.buy(id, 100 ether);
        bytes32 juryId = Ids.jury(address(jury), 3, keccak256(abi.encode(id, uint256(0))), 0);
        vm.expectEmit(address(work));
        emit IWorkEvents.ScoreChallenged(id, poster, juryId);
        vm.prank(poster);
        work.challengeScore(id);
        vm.warp(vm.getBlockTimestamp() + work.EPOCH());
        vm.expectEmit(address(work));
        emit IWorkEvents.PoolClaimed(2, epoch, payout, 1 ether);
        vm.prank(payout);
        work.claimPool(2, epoch, payout);
    }
}
