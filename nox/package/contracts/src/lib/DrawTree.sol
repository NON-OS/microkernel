// SPDX-License-Identifier: AGPL-3.0-or-later
// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
pragma solidity 0.8.31;

/// @notice A Fenwick tree over machine slots 1..CAPACITY holding the draw
/// weight of each machine, so adding, removing and sampling by weight each
/// cost a bounded number of storage operations.
///
/// Reads see the tree as it stood when the current epoch began
/// (EPOCH_BLOCKS blocks); writes take effect for reads from the next epoch
/// on (review J1). Each node, and the total, is one word {live, base, tag}:
/// live in bits 0..111, base in 112..223, and in 224..255 the tag of the
/// last write, its epoch plus one (zero: never written). A write in a later
/// epoch than the word records first copies live into base; a read in the
/// epoch the word records returns base, otherwise live. A draw seed made
/// public inside an epoch so maps onto a tree no call in that epoch moves.
library DrawTree {
    uint256 internal constant DEPTH = 20;
    uint256 internal constant CAPACITY = 2 ** DEPTH;
    uint256 internal constant EPOCH_BLOCKS = 7200;
    uint256 internal constant VALUE_BITS = 112;
    uint256 internal constant VALUE_MAX = 2 ** 112 - 1;

    struct Tree {
        mapping(uint256 => uint256) node;
        uint256 total;
        /// The slots with weight above zero, in the same word form (J2).
        uint256 count;
        /// The slots that lost their weight in the current epoch, in bits
        /// 0..111, with the tag in 224..255 (J2).
        uint256 downs;
    }

    error SlotOutOfRange(uint256 slot);
    error TargetOutOfRange(uint256 target);
    error ValueOutOfRange(uint256 value);

    function add(Tree storage t, uint256 slot, uint256 amount) internal {
        _check(slot);
        t.total = _write(t.total, (t.total & VALUE_MAX) + amount);
        for (uint256 i = slot; i <= CAPACITY; i += i & (~i + 1)) {
            uint256 w = t.node[i];
            t.node[i] = _write(w, (w & VALUE_MAX) + amount);
        }
    }

    function sub(Tree storage t, uint256 slot, uint256 amount) internal {
        _check(slot);
        t.total = _write(t.total, (t.total & VALUE_MAX) - amount);
        for (uint256 i = slot; i <= CAPACITY; i += i & (~i + 1)) {
            uint256 w = t.node[i];
            t.node[i] = _write(w, (w & VALUE_MAX) - amount);
        }
    }

    /// @return The total weight as it stood when the current epoch began.
    function startTotal(Tree storage t) internal view returns (uint256) {
        return _read(t.total);
    }

    /// @dev One slot moves from zero weight to some weight, or back; a
    /// slot that loses its weight is recorded for the epoch when `record`
    /// (its first loss of the epoch; the caller keeps that per slot).
    function countStep(Tree storage t, bool up, bool record) internal {
        uint256 live = t.count & VALUE_MAX;
        t.count = _write(t.count, up ? live + 1 : live - 1);
        if (!up && record) t.downs = (epochDowns(t) + 1) | (_tag() << 224);
    }

    /// @return The tag of the current epoch, as the words of the tree hold it.
    function epochTag() internal view returns (uint256) {
        return _tag();
    }

    /// @return The slots that lost their weight in the current epoch.
    function epochDowns(Tree storage t) internal view returns (uint256) {
        uint256 w = t.downs;
        return (w >> 224) < _tag() ? 0 : w & VALUE_MAX;
    }

    /// @return The slots with weight above zero when the epoch began.
    function startCount(Tree storage t) internal view returns (uint256) {
        return _read(t.count);
    }

    /// @return The total weight after every write so far.
    function liveTotal(Tree storage t) internal view returns (uint256) {
        return t.total & VALUE_MAX;
    }

    /// @return slot The slot whose cumulative weight range at the epoch
    /// start holds target: prefix(slot - 1) <= target < prefix(slot).
    function find(Tree storage t, uint256 target) internal view returns (uint256 slot) {
        if (target >= _read(t.total)) revert TargetOutOfRange(target);
        uint256 pos = 0;
        for (uint256 step = CAPACITY; step > 0; step >>= 1) {
            uint256 next = pos + step;
            if (next <= CAPACITY) {
                uint256 v = _read(t.node[next]);
                if (v <= target) {
                    pos = next;
                    target -= v;
                }
            }
        }
        return pos + 1;
    }

    /// @return sum The weight of slots 1..slot at the epoch start.
    function prefix(Tree storage t, uint256 slot) internal view returns (uint256 sum) {
        _check(slot);
        for (uint256 i = slot; i > 0; i -= i & (~i + 1)) {
            sum += _read(t.node[i]);
        }
    }

    function _tag() private view returns (uint256) {
        return block.number / EPOCH_BLOCKS + 1;
    }

    function _read(uint256 w) private view returns (uint256) {
        if (w >> 224 < _tag()) return w & VALUE_MAX;
        return (w >> VALUE_BITS) & VALUE_MAX;
    }

    function _write(uint256 w, uint256 live) private view returns (uint256) {
        if (live > VALUE_MAX) revert ValueOutOfRange(live);
        uint256 tag = _tag();
        uint256 base = w >> 224 < tag ? w & VALUE_MAX : (w >> VALUE_BITS) & VALUE_MAX;
        return live | (base << VALUE_BITS) | (tag << 224);
    }

    function _check(uint256 slot) private pure {
        if (slot == 0 || slot > CAPACITY) revert SlotOutOfRange(slot);
    }
}
