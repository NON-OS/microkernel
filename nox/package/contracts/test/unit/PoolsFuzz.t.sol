// SPDX-License-Identifier: AGPL-3.0-or-later
// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
pragma solidity 0.8.31;
import {Guarded} from "../../src/common/Guarded.sol";
import {IWorkEvents} from "../../src/interfaces/IWorkEvents.sol";
import {IWorkTypes} from "../../src/interfaces/IWorkTypes.sol";
import {WorkFixture} from "../helpers/WorkFixture.sol";

/// @notice INVARIANTS.md I6 and I7 over random inputs: the fee moves only
/// for the timelock, and a pool pays at most its pot, once per holder, in
/// whatever order the holders claim.
contract PoolsFuzzTest is WorkFixture {
    uint256 internal constant CREATORS = 4;
    Rig internal seller;
    address internal buyer = makeAddr("buyer");

    function setUp() public override {
        super.setUp();
        seller = registered(MIN_BOND);
        funded(buyer, 1e30);
    }

    function _creator(uint256 i) private returns (address) {
        return makeAddr(string.concat("creator", vm.toString(i)));
    }

    function _sell(uint96[CREATORS] memory prices) private {
        for (uint256 i; i < CREATORS; ++i) {
            IWorkTypes.Listing memory l =
                listing(1, 1, bound(prices[i], 1 ether, 1e24), _creator(i), bytes32(0));
            l.salt = bytes32(i);
            bytes32 id = listed(seller, l);
            vm.prank(buyer);
            work.buy(id, l.price);
        }
    }

    function testFuzz_aPoolPaysAtMostItsPotInAnyClaimOrder(
        uint96[CREATORS] memory prices,
        uint256 seed
    ) public {
        _sell(prices);
        uint256 pot = work.poolPot(0, 2);
        vm.warp(vm.getBlockTimestamp() + 7 days);
        uint256[CREATORS] memory order = [uint256(0), 1, 2, 3];
        for (uint256 i = CREATORS - 1; i > 0; --i) {
            uint256 j = uint256(keccak256(abi.encode(seed, i))) % (i + 1);
            (order[i], order[j]) = (order[j], order[i]);
        }
        uint256 paid;
        for (uint256 k; k < CREATORS; ++k) {
            address c = _creator(order[k]);
            uint256 before = nox.balanceOf(c);
            vm.prank(c);
            work.claimPool(2, 0, c);
            paid += nox.balanceOf(c) - before;
            vm.prank(c);
            vm.expectRevert(IWorkEvents.NothingToClaim.selector);
            work.claimPool(2, 0, c);
        }
        assertLe(paid, pot, "a pool never pays more than its pot");
        assertLt(pot - paid, CREATORS, "what is left is rounding, under one wei per holder");
        assertTrue(balanceSheet());
    }

    function testFuzz_onlyTheTimelockChangesTheFee(address caller, uint16 fee) public {
        vm.assume(caller != timelock);
        fee = uint16(bound(fee, 0, 1000));
        vm.prank(caller);
        vm.expectRevert(Guarded.NotTimelock.selector);
        work.setFeeBps(fee);
        assertEq(work.feeBps(), FEE_BPS);
        vm.prank(timelock);
        work.setFeeBps(fee);
        assertEq(work.feeBps(), fee);
    }
}
