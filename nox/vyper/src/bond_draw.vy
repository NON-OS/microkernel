# pragma version 0.4.3
# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""
@title The weights of the jury draw by machine slot, fixed for each epoch
@notice A Fenwick tree over slots 1..CAPACITY holding each machine warmed
        bond, as the DrawTree of the reference: adding, removing and sampling by
        weight each cost at most DEPTH + 1 storage operations. `_find` gives
        the slot whose cumulative range holds a target below the total:
        prefix(slot - 1) <= target < prefix(slot). Refuses with "slot" a
        slot outside the tree and with "target" a target not below the total.

        Reads see the tree as it stood when the current epoch began
        (EPOCH_BLOCKS blocks); writes take effect for reads from the next
        epoch on. Each node, and the total, is one word {live, base, epoch}:
        a write in a later epoch than the word records first copies live
        into base, and a read in the epoch the word records returns base,
        otherwise live (Formal/Nox/DrawEpoch.lean, `read_is_start`). A draw
        seed made public inside an epoch so maps onto a tree no call inside
        that epoch can move. Values above 2^112 - 1 are refused ("amount").
"""

DEPTH: constant(uint256) = 20
CAPACITY: constant(uint256) = 2**DEPTH
# About a day of 12-second blocks, longer than the 256 blocks a draw seed
# stays readable.
EPOCH_BLOCKS: constant(uint256) = 7200
VALUE_BITS: constant(uint256) = 112
VALUE_MAX: constant(uint256) = 2**112 - 1

# Node i and the total: live in bits 0..111, base in 112..223, and in
# 224..255 the tag of the last write, its epoch plus one (zero: never
# written).
node: HashMap[uint256, uint256]
total: uint256
# The number of slots with weight above zero, in the same word form, so a
# draw and the jury minimum read it as it stood when the epoch began
# (review J2).
count: uint256
# Of those, the slots whose release is a genesis release, in the same word
# form, so they leave the jury count at once when GENESIS_PERIOD ends.
gcount: uint256
# The slots that lost their weight in the current epoch, by the class they
# had: the other class in bits 0..111, the genesis class in 112..223, the
# tag in 224..255; a move into the genesis class counts in the other. The
# jury counts the slots of the epoch start less these
# (jury_state._draw_count).
downs: uint256


@internal
@view
def _epoch() -> uint256:
    return block.number // EPOCH_BLOCKS


@internal
@view
def _tag() -> uint256:
    """The tag of the current epoch: its number plus one."""
    return block.number // EPOCH_BLOCKS + 1


@internal
@view
def _read(w: uint256) -> uint256:
    """The value of a word as it stood when the current epoch began."""
    if (w >> 224) < self._tag():
        return w & VALUE_MAX
    return (w >> VALUE_BITS) & VALUE_MAX


@internal
@view
def _write(w: uint256, live: uint256) -> uint256:
    """The word after setting its live value in the current epoch."""
    assert live <= VALUE_MAX, "amount"
    t: uint256 = self._tag()
    base: uint256 = (w >> VALUE_BITS) & VALUE_MAX
    if (w >> 224) < t:
        base = w & VALUE_MAX
    return live | (base << VALUE_BITS) | (t << 224)


@internal
@view
def _total() -> uint256:
    """The draw weight as it stood when the current epoch began."""
    return self._read(self.total)


@internal
@view
def _live_total() -> uint256:
    return self.total & VALUE_MAX


@internal
@view
def _count() -> uint256:
    """The slots with weight above zero when the current epoch began."""
    return self._read(self.count)


@internal
@view
def _gcount() -> uint256:
    """The genesis slots with weight when the current epoch began."""
    return self._read(self.gcount)


@internal
@view
def _downs() -> (uint256, uint256):
    """The slots that left the other class and the genesis class in the
    current epoch."""
    w: uint256 = self.downs
    if (w >> 224) < self._tag():
        return 0, 0
    return w & VALUE_MAX, (w >> VALUE_BITS) & VALUE_MAX


@internal
def _join(genesis: bool):
    """A slot takes weight in a class."""
    self.count = self._write(self.count, (self.count & VALUE_MAX) + 1)
    if genesis:
        self.gcount = self._write(self.gcount, (self.gcount & VALUE_MAX) + 1)


@internal
def _leave(genesis: bool, lost: bool):
    """A slot leaves the class it had weight in, to zero or to the other
    class. The epoch records it in that class when `lost`: a loss of
    weight, or a move into the genesis class. A move out of the genesis
    class is not recorded: the slot stays counted while that class is, and
    a later loss is recorded in the other class."""
    self.count = self._write(self.count, (self.count & VALUE_MAX) - 1)
    if genesis:
        self.gcount = self._write(self.gcount, (self.gcount & VALUE_MAX) - 1)
    if lost:
        n: uint256 = 0
        g: uint256 = 0
        n, g = self._downs()
        if genesis:
            g += 1
        else:
            n += 1
        self.downs = n | (g << VALUE_BITS) | (self._tag() << 224)


@internal
@pure
def _low(i: uint256) -> uint256:
    """The lowest set bit of i."""
    return i & unsafe_sub(0, i)


@internal
def _add(slot: uint256, amount: uint256):
    self._r_slot(slot != 0 and slot <= CAPACITY)
    self.total = self._write(self.total, (self.total & VALUE_MAX) + amount)
    i: uint256 = slot
    for _: uint256 in range(DEPTH + 1):
        if i > CAPACITY:
            break
        w: uint256 = self.node[i]
        self.node[i] = self._write(w, (w & VALUE_MAX) + amount)
        i += self._low(i)


@internal
def _sub(slot: uint256, amount: uint256):
    self._r_slot(slot != 0 and slot <= CAPACITY)
    self.total = self._write(self.total, (self.total & VALUE_MAX) - amount)
    i: uint256 = slot
    for _: uint256 in range(DEPTH + 1):
        if i > CAPACITY:
            break
        w: uint256 = self.node[i]
        self.node[i] = self._write(w, (w & VALUE_MAX) - amount)
        i += self._low(i)


@internal
@view
def _find(target: uint256) -> uint256:
    """The slot holding `target` in the tree of the current epoch start."""
    assert target < self._total(), "target"
    pos: uint256 = 0
    rest: uint256 = target
    step: uint256 = CAPACITY
    for _: uint256 in range(DEPTH + 1):
        nxt: uint256 = pos + step
        if nxt <= CAPACITY:
            v: uint256 = self._read(self.node[nxt])
            if v <= rest:
                pos = nxt
                rest -= v
        step >>= 1
    return pos + 1


@internal
@view
def _prefix(slot: uint256) -> uint256:
    """The weight of slots 1..slot at the current epoch start."""
    self._r_slot(slot != 0 and slot <= CAPACITY)
    acc: uint256 = 0
    i: uint256 = slot
    for _: uint256 in range(DEPTH + 1):
        if i == 0:
            break
        acc += self._read(self.node[i])
        i -= self._low(i)
    return acc


@internal
@pure
def _r_slot(ok: bool):
    """
    @dev Reverts with "slot" unless ok.
    """
    assert ok, "slot"
