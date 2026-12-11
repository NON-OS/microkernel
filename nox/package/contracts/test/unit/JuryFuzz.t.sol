// SPDX-License-Identifier: AGPL-3.0-or-later
// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
pragma solidity 0.8.31;
import {INoxJury} from "../../src/interfaces/INoxJury.sol";
import {IWorkTypes} from "../../src/interfaces/IWorkTypes.sol";
import {Ids} from "../../src/lib/Ids.sol";
import {WorkFixture} from "../helpers/WorkFixture.sol";

/// @notice INVARIANTS.md I15 and I16 over random draw seeds and votes.
contract JuryFuzzTest is WorkFixture {
    Rig internal seller;
    address internal buyer = makeAddr("buyer");
    bytes32 internal escrowed;

    function setUp() public override {
        super.setUp();
        seller = registered(MIN_BOND);
        grow(7);
        funded(buyer, 10_000 ether);
        escrowed = listed(seller, listing(1, 3, 200 ether, makeAddr("payout"), bytes32(0)));
    }

    function _contest() private returns (bytes32 orderId, bytes32 juryId) {
        vm.startPrank(buyer);
        orderId = work.buyEscrowed(escrowed, 200 ether);
        work.contest(orderId);
        vm.stopPrank();
        juryId = Ids.jury(address(jury), 2, orderId, 0);
    }

    function _drawWith(bytes32 juryId, bytes32 seed) private returns (INoxJury.Panel memory p) {
        uint64 at = jury.panelOf(juryId).drawBlock;
        vm.roll(uint256(at) + 1);
        vm.setBlockhash(at, seed);
        jury.draw(juryId);
        p = jury.panelOf(juryId);
    }

    /// I15: five distinct jurors, none the seller, each holding its seat.
    function testFuzz_aPanelIsFiveDistinctLockedJurorsNotTheSeller(bytes32 seed) public {
        vm.assume(seed != bytes32(0));
        (, bytes32 juryId) = _contest();
        INoxJury.Panel memory p = _drawWith(juryId, seed);
        uint256 seat = bond.seatLock();
        for (uint256 i; i < 5; ++i) {
            assertTrue(p.jurors[i] != seller.machineId);
            assertGe(bond.machineOf(p.jurors[i]).locked, seat);
            for (uint256 j; j < i; ++j) {
                assertTrue(p.jurors[i] != p.jurors[j]);
            }
        }
    }

    /// I16: with every vote revealed, the outcome is the majority, and the
    /// same seed and votes give the same panel and outcome again.
    function testFuzz_theVerdictIsTheMajorityAndRepeats(bytes32 seed, uint8 bits) public {
        vm.assume(seed != bytes32(0));
        (bytes32 orderId, bytes32 juryId) = _contest();
        uint256[5] memory votes;
        uint256 ones;
        for (uint256 i; i < 5; ++i) {
            votes[i] = (bits >> i) & 1;
            ones += votes[i];
        }
        uint256 snap = vm.snapshotState();
        INoxJury.Panel memory first = _drawWith(juryId, seed);
        _vote(juryId, first, votes);
        IWorkTypes.OrderState once = work.orderOf(orderId).state;
        vm.revertToState(snap);
        INoxJury.Panel memory again = _drawWith(juryId, seed);
        _vote(juryId, again, votes);
        assertEq(keccak256(abi.encode(first.jurors)), keccak256(abi.encode(again.jurors)));
        assertEq(uint8(work.orderOf(orderId).state), uint8(once));
        IWorkTypes.OrderState want =
            ones >= 3 ? IWorkTypes.OrderState.Paid : IWorkTypes.OrderState.Refunded;
        assertEq(uint8(once), uint8(want));
    }

    function _vote(bytes32 juryId, INoxJury.Panel memory p, uint256[5] memory votes) private {
        for (uint256 i; i < 5; ++i) {
            vm.prank(rigOf[p.jurors[i]].operator);
            jury.commitVote(
                juryId, p.jurors[i], Ids.voteCommit(juryId, p.jurors[i], votes[i], bytes32(i))
            );
        }
        vm.warp(p.commitEnd);
        for (uint256 i; i < 5; ++i) {
            vm.prank(rigOf[p.jurors[i]].operator);
            jury.revealVote(juryId, p.jurors[i], votes[i], bytes32(i));
        }
        vm.warp(p.revealEnd);
        jury.resolve(juryId);
        settleAppeal(jury, juryId);
    }
}
