// SPDX-License-Identifier: AGPL-3.0-or-later
// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
pragma solidity 0.8.31;
import {INoxJury} from "../../src/interfaces/INoxJury.sol";
import {INoxMachineBondTypes} from "../../src/interfaces/INoxMachineBondTypes.sol";
import {Ids} from "../../src/lib/Ids.sol";
import {WorkFixture} from "../helpers/WorkFixture.sol";

/// @notice I20: a juror that does not reveal, or reveals other than the
/// verdict, forfeits its seat lock to the jurors that kept their seats.
contract JuryForfeitTest is WorkFixture {
    uint256 internal constant ABSENT = type(uint256).max;
    Rig internal seller;
    address internal buyer = makeAddr("buyer");
    bytes32 internal juryId;
    uint256 internal seat;
    uint256 internal bonded;
    uint256 internal weight;

    function setUp() public override {
        super.setUp();
        seller = registered(MIN_BOND);
        grow(7);
        funded(buyer, 10_000 ether);
        bytes32 escrowed = listed(seller, listing(1, 3, 200 ether, makeAddr("payout"), bytes32(0)));
        vm.startPrank(buyer);
        bytes32 orderId = work.buyEscrowed(escrowed, 200 ether);
        work.contest(orderId);
        vm.stopPrank();
        juryId = Ids.jury(address(jury), 2, orderId, 0);
        (seat, bonded, weight) = (bond.seatLock(), bond.totalBonded(), bond.drawWeight());
    }

    /// Every juror of the grown city starts at MIN_BOND with no credit.
    function _juror(uint256 i) private view returns (INoxMachineBondTypes.Machine memory m) {
        return bond.machineOf(jury.panelOf(juryId).jurors[i]);
    }

    function test_theMinorityForfeitsItsSeatsToTheMajority() public {
        judge(juryId, [uint256(1), 1, 1, 0, ABSENT]);
        for (uint256 i; i < 3; ++i) {
            assertEq(_juror(i).bond, MIN_BOND, "the majority keeps its bond");
            assertGe(bond.credit(_juror(i).owner), 2 * seat / 3);
        }
        for (uint256 i = 3; i < 5; ++i) {
            assertEq(_juror(i).bond, MIN_BOND - seat, "the minority and the silent lose a seat");
            assertEq(uint8(_juror(i).status), uint8(INoxMachineBondTypes.Status.Active));
            assertEq(_juror(i).locked, 0);
        }
        // Below the minimum bond, both leave the draw (J2).
        assertEq(liveWeight(), weight - 2 * MIN_BOND);
        assertEq(bond.totalBonded(), bonded - 2 * seat);
    }

    function test_aUnanimousPanelForfeitsNothing() public {
        judge(juryId, [uint256(1), 1, 1, 1, 1]);
        assertEq(bond.totalBonded(), bonded);
        assertEq(liveWeight(), weight);
    }

    function test_tooFewRevealsChargesTheSilentAndRedraws() public {
        decide(juryId, [uint256(1), 0, ABSENT, ABSENT, ABSENT]);
        INoxJury.Panel memory p = jury.panelOf(juryId);
        assertEq(p.round, 1);
        assertEq(uint8(p.state), uint8(INoxJury.PanelState.Open));
        assertEq(bond.totalBonded(), bonded - 3 * seat);
        uint256 kept;
        for (uint256 i; i < city.length; ++i) {
            INoxMachineBondTypes.Machine memory m = bond.machineOf(city[i].machineId);
            assertEq(m.locked, 0, "every seat released");
            if (m.bond == MIN_BOND && bond.credit(m.owner) >= 3 * seat / 2) ++kept;
        }
        assertEq(kept, 2, "the two that revealed share the forfeits");
    }
}
