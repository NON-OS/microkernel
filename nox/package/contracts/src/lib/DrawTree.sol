// SPDX-License-Identifier: AGPL-3.0-or-later
// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
pragma solidity 0.8.31;

/// @notice A Fenwick tree over machine slots 1..CAPACITY holding each
/// machine's draw weight, so adding, removing and sampling by weight each
/// cost a bounded number of storage operations.
library DrawTree {
    uint256 internal constant DEPTH = 20;
    uint256 internal constant CAPACITY = 2 ** DEPTH;

    struct Tree {
        mapping(uint256 => uint256) node;
        uint256 total;
    }

    error SlotOutOfRange(uint256 slot);
    error TargetOutOfRange(uint256 target);

    function add(Tree storage t, uint256 slot, uint256 amount) internal {
        _check(slot);
        t.total += amount;
        for (uint256 i = slot; i <= CAPACITY; i += i & (~i + 1)) {
            t.node[i] += amount;
        }
    }

    function sub(Tree storage t, uint256 slot, uint256 amount) internal {
        _check(slot);
        t.total -= amount;
        for (uint256 i = slot; i <= CAPACITY; i += i & (~i + 1)) {
            t.node[i] -= amount;
        }
    }

    /// @return slot The slot whose cumulative weight range holds target:
    /// prefix(slot - 1) <= target < prefix(slot).
    function find(Tree storage t, uint256 target) internal view returns (uint256 slot) {
        if (target >= t.total) revert TargetOutOfRange(target);
        uint256 pos;
        for (uint256 step = CAPACITY; step > 0; step >>= 1) {
            uint256 next = pos + step;
            if (next <= CAPACITY && t.node[next] <= target) {
                pos = next;
                target -= t.node[next];
            }
        }
        return pos + 1;
    }

    function prefix(Tree storage t, uint256 slot) internal view returns (uint256 sum) {
        _check(slot);
        for (uint256 i = slot; i > 0; i -= i & (~i + 1)) {
            sum += t.node[i];
        }
    }

    function _check(uint256 slot) private pure {
        if (slot == 0 || slot > CAPACITY) revert SlotOutOfRange(slot);
    }
}
