// SPDX-License-Identifier: AGPL-3.0-or-later
// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
pragma solidity 0.8.31;
import {Test} from "forge-std/Test.sol";
import {DrawTree} from "../../src/lib/DrawTree.sol";

contract DrawTreeTest is Test {
    using DrawTree for DrawTree.Tree;

    DrawTree.Tree internal t;
    uint256[9] internal naive;

    function _set(uint256 slot, uint256 w) private {
        if (naive[slot] != 0) t.sub(slot, naive[slot]);
        if (w != 0) t.add(slot, w);
        naive[slot] = w;
    }

    function testFuzz_findAndPrefixMatchNaive(uint64[8] memory w, uint256 target) public {
        uint256 total;
        for (uint256 i; i < 8; ++i) {
            _set(i + 1, w[i]);
            total += w[i];
        }
        assertEq(t.total, total);
        uint256 run;
        for (uint256 i = 1; i <= 8; ++i) {
            run += naive[i];
            assertEq(t.prefix(i), run);
        }
        vm.assume(total > 0);
        target = bound(target, 0, total - 1);
        uint256 slot = t.find(target);
        assertLe(t.prefix(slot) - naive[slot], target);
        assertGt(t.prefix(slot), target);
    }

    function test_findSkipsEmptySlots() public {
        t.add(3, 5);
        t.add(1000, 7);
        assertEq(t.find(0), 3);
        assertEq(t.find(4), 3);
        assertEq(t.find(5), 1000);
        assertEq(t.find(11), 1000);
    }

    function test_lastSlotIsReachable() public {
        t.add(DrawTree.CAPACITY, 1);
        assertEq(t.find(0), DrawTree.CAPACITY);
    }

    function test_refusesOutOfRange() public {
        vm.expectRevert(abi.encodeWithSelector(DrawTree.TargetOutOfRange.selector, 0));
        this.findExt(0);
        vm.expectRevert(abi.encodeWithSelector(DrawTree.SlotOutOfRange.selector, 0));
        this.addExt(0);
        vm.expectRevert(
            abi.encodeWithSelector(DrawTree.SlotOutOfRange.selector, DrawTree.CAPACITY + 1)
        );
        this.addExt(DrawTree.CAPACITY + 1);
    }

    function findExt(uint256 target) external view returns (uint256) {
        return t.find(target);
    }

    function addExt(uint256 slot) external {
        t.add(slot, 1);
    }
}
