// SPDX-License-Identifier: AGPL-3.0-or-later
// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
pragma solidity 0.8.31;
import {INoxJury} from "../../src/interfaces/INoxJury.sol";
import {INoxMachineBondTypes} from "../../src/interfaces/INoxMachineBondTypes.sol";
import {IWorkEvents} from "../../src/interfaces/IWorkEvents.sol";
import {IWorkTypes} from "../../src/interfaces/IWorkTypes.sol";
import {Ids} from "../../src/lib/Ids.sol";
import {WorkFixture} from "../helpers/WorkFixture.sol";
import {stdStorage, StdStorage} from "forge-std/Test.sol";

contract WorkDisputesTest is WorkFixture {
    using stdStorage for StdStorage;

    StdStorage private store;

    uint256 internal constant ABSENT = type(uint256).max;
    Rig internal seller;
    address internal payout = makeAddr("payout");
    address internal buyer = makeAddr("buyer");
    bytes32 internal escrowed;
    bytes32 internal pack;

    function setUp() public override {
        super.setUp();
        seller = registered(MIN_BOND);
        grow(7);
        funded(buyer, 10_000 ether);
        escrowed = listed(seller, listing(1, 3, 200 ether, payout, bytes32(0)));
        pack = listed(seller, listing(2, 1, 10 ether, payout, keccak256("score 0.91 on bench v3")));
    }

    function _contest() private returns (bytes32 orderId, bytes32 juryId) {
        vm.startPrank(buyer);
        orderId = work.buyEscrowed(escrowed, 200 ether);
        work.contest(orderId);
        vm.stopPrank();
        juryId = Ids.jury(address(jury), 2, orderId, 0);
    }

    function test_aDeliveryTheJuryUpholdsIsPaidAndTheJurorsShareTheFee() public {
        (bytes32 orderId, bytes32 juryId) = _contest();
        judge(juryId, [uint256(1), 1, 1, 1, 0]);
        assertEq(uint8(work.orderOf(orderId).state), uint8(IWorkTypes.OrderState.Paid));
        assertEq(work.credit(payout), 190 ether);
        INoxJury.Panel memory p = jury.panelOf(juryId);
        assertEq(work.credit(bond.ownerOf(p.jurors[0])), JURY_FEE / 4);
        assertEq(work.credit(bond.ownerOf(p.jurors[4])), 0);
        assertEq(work.weightOf(work.epochNow(), 1, bond.ownerOf(p.jurors[0])), 1);
        assertEq(bond.machineOf(p.jurors[0]).locked, 0);
        assertTrue(balanceSheet());
    }

    function test_aRejectedDeliveryRefundsTheBuyerAndSlashesTheSeller() public {
        (bytes32 orderId, bytes32 juryId) = _contest();
        judge(juryId, all(0));
        assertEq(uint8(work.orderOf(orderId).state), uint8(IWorkTypes.OrderState.Refunded));
        assertEq(work.credit(buyer), 200 ether);
        assertEq(bond.credit(buyer), MIN_BOND / 2);
        assertEq(
            uint8(bond.machineOf(seller.machineId).status),
            uint8(INoxMachineBondTypes.Status.Slashed)
        );
        assertTrue(balanceSheet());
    }

    function test_theSellerNeverSitsOnItsOwnJury() public {
        (, bytes32 juryId) = _contest();
        vm.roll(block.number + 6);
        jury.draw(juryId);
        INoxJury.Panel memory p = jury.panelOf(juryId);
        for (uint256 i; i < 5; ++i) {
            assertTrue(p.jurors[i] != seller.machineId);
            for (uint256 j; j < i; ++j) {
                assertTrue(p.jurors[i] != p.jurors[j]);
            }
        }
    }

    function test_tooFewRevealsRedrawsOnceThenFailsAndRefunds() public {
        (bytes32 orderId, bytes32 juryId) = _contest();
        judge(juryId, [uint256(1), 1, ABSENT, ABSENT, ABSENT]);
        assertEq(jury.panelOf(juryId).round, 1);
        judge(juryId, [uint256(0), ABSENT, ABSENT, ABSENT, ABSENT]);
        assertEq(uint8(jury.panelOf(juryId).state), uint8(INoxJury.PanelState.Failed));
        assertEq(uint8(work.orderOf(orderId).state), uint8(IWorkTypes.OrderState.Refunded));
        assertEq(work.credit(buyer), 200 ether + JURY_FEE);
        assertEq(bond.machineOf(seller.machineId).bond, MIN_BOND);
        assertTrue(balanceSheet());
    }

    function test_aScoreThatDoesNotReproduceCostsTheBond() public {
        address challenger = funded(makeAddr("challenger"), 1_000 ether);
        vm.prank(challenger);
        work.challengeScore(pack);
        judge(
            Ids.jury(address(jury), 3, keccak256(abi.encode(pack, uint256(0))), 0),
            [uint256(0), 0, 0, 1, 1]
        );
        assertEq(work.credit(challenger), MIN_BOND / 10);
        assertEq(bond.credit(challenger), MIN_BOND / 2);
        assertFalse(work.listingOf(pack).active);
        assertTrue(balanceSheet());
    }

    function test_aScoreThatReproducesPaysTheChallengersStakeToTheCreator() public {
        address challenger = funded(makeAddr("challenger"), 1_000 ether);
        vm.prank(challenger);
        work.challengeScore(pack);
        judge(Ids.jury(address(jury), 3, keccak256(abi.encode(pack, uint256(0))), 0), all(1));
        assertEq(work.credit(payout), MIN_BOND / 10);
        assertEq(work.credit(challenger), 0);
        assertTrue(work.listingOf(pack).active);
        assertEq(bond.machineOf(seller.machineId).locked, 2 * (MIN_BOND / 10));
        assertTrue(balanceSheet());
    }

    function test_aScoreChallengeOpensItsJuryOnItsOwnSubject() public {
        address challenger = funded(makeAddr("challenger"), 1_000 ether);
        vm.prank(challenger);
        work.challengeScore(pack);
        assertEq(work.scoreChallenges(pack), 1);
        bytes32 juryId = Ids.jury(address(jury), 3, keccak256(abi.encode(pack, uint256(0))), 0);
        assertEq(uint8(jury.panelOf(juryId).state), uint8(INoxJury.PanelState.Open));
    }

    function test_aListingTakesAtMostTwoToTheThirtyTwoScoreChallenges() public {
        store.target(address(work))
            .sig("scoreChallenges(bytes32)")
            .with_key(pack)
            .checked_write(2 ** 32);
        address challenger = funded(makeAddr("challenger"), 1_000 ether);
        vm.prank(challenger);
        vm.expectRevert(IWorkEvents.TooManyChallenges.selector);
        work.challengeScore(pack);
    }

    function test_aSecondScoreChallengeWaitsForTheOpenOne() public {
        address challenger = funded(makeAddr("challenger"), 1_000 ether);
        vm.startPrank(challenger);
        work.challengeScore(pack);
        vm.expectRevert(IWorkEvents.ChallengeOpen.selector);
        work.challengeScore(pack);
        vm.stopPrank();
        assertEq(work.scoreChallenges(pack), 1);
    }

    function test_votesStayHiddenUntilTheCommitWindowCloses() public {
        (, bytes32 juryId) = _contest();
        vm.roll(block.number + 6);
        jury.draw(juryId);
        bytes32 m = jury.panelOf(juryId).jurors[0];
        vm.startPrank(rigOf[m].operator);
        jury.commitVote(juryId, m, Ids.voteCommit(juryId, m, 1, "s"));
        vm.expectRevert(INoxJury.TooEarly.selector);
        jury.revealVote(juryId, m, 1, "s");
        vm.warp(jury.panelOf(juryId).commitEnd);
        vm.expectRevert(INoxJury.BadReveal.selector);
        jury.revealVote(juryId, m, 0, "s");
        vm.stopPrank();
    }
}
