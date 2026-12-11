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

    /// @dev Reads see the tree as the epoch began (review J1): the next
    /// epoch, so every write above is visible.
    function _nextEpoch() private {
        vm.roll(block.number + DrawTree.EPOCH_BLOCKS);
    }

    function testFuzz_findAndPrefixMatchNaive(uint64[8] memory w, uint256 target) public {
        uint256 total;
        for (uint256 i; i < 8; ++i) {
            _set(i + 1, w[i]);
            total += w[i];
        }
        _nextEpoch();
        assertEq(t.startTotal(), total);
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
        _nextEpoch();
        assertEq(t.find(0), 3);
        assertEq(t.find(4), 3);
        assertEq(t.find(5), 1000);
        assertEq(t.find(11), 1000);
    }

    function test_lastSlotIsReachable() public {
        t.add(DrawTree.CAPACITY, 1);
        _nextEpoch();
        assertEq(t.find(0), DrawTree.CAPACITY);
    }

    /// @dev Writes inside an epoch leave every read at its start value, and
    /// show from the next epoch on.
    function testFuzz_readsAreTheEpochStart(uint64[4] memory a, uint64[4] memory b) public {
        uint256 before;
        for (uint256 i; i < 4; ++i) {
            _set(i + 1, a[i]);
            before += a[i];
        }
        _nextEpoch();
        uint256 later;
        for (uint256 i; i < 4; ++i) {
            _set(i + 1, b[i]);
            later += b[i];
        }
        assertEq(t.startTotal(), before);
        assertEq(t.prefix(4), before);
        assertEq(t.liveTotal(), later);
        _nextEpoch();
        assertEq(t.startTotal(), later);
        assertEq(t.prefix(4), later);
    }

    function test_refusesAValuePast112Bits() public {
        vm.expectRevert(abi.encodeWithSelector(DrawTree.ValueOutOfRange.selector, 2 ** 112));
        this.addAmountExt(1, 2 ** 112);
    }

    function addAmountExt(uint256 slot, uint256 amount) external {
        t.add(slot, amount);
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
