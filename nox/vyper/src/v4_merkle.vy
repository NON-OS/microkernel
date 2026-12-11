# pragma version 0.4.3
# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""
@title The shared-path Merkle walk of a nox_verify v4 proof
the root of @notice One tree, rebuilt from its opened leaves and the sibling stream
        format 7 carries for it, as `merkle::multi::expand` rebuilds it
        (NON-OS/STARKs at a41bb8bb0dac, docs/14-shared-paths.md), with
        keccak256 and 32-byte digests. The stream is read in place from
        calldata at the offset the decoder gives, never copied whole.
        Refuses, with "merkle", an index outside the tree, two leaves at one
        index that differ, and a stream a digest short or a digest over.
        Comparing the root with the committed one is the caller: this
        unit verifies no proof by itself.
"""

MAX_Q: constant(uint256) = 32
MAX_DEPTH: constant(uint256) = 32
NODE: constant(Bytes[23]) = b"NONOS-STARK-MERKLE-NODE"
LEAF_WIDE: constant(Bytes[28]) = b"NONOS-STARK-MERKLE-LEAF-WIDE"
LEAF_EXT: constant(Bytes[27]) = b"NONOS-STARK-MERKLE-LEAF-EXT"
LEAF_OCT: constant(Bytes[27]) = b"NONOS-STARK-MERKLE-LEAF-OCT"
LEAF_PERIODIC: constant(Bytes[25]) = b"NONOS-STARK-PERIODIC-WIDE"
# The shape of the attestation statement (nox_verify statements.rs ATTEST): a
# leaf is read with a fixed length, so each width is a constant here and a
# statement of another shape needs its own.
REGION_WIDTH: constant(uint256) = 29
TRACE_WIDTH: constant(uint256) = 33
N_PERIODIC: constant(uint256) = 22


@internal
@view
def _leaf_region(at: uint256) -> bytes32:
    """
    @notice Leaves read field words in place: the decoder has checked each one
            canonical, and on the wire a word is its 8 little endian bytes,
            exactly what the Rust leaf hash absorbs.
    """
    return keccak256(concat(LEAF_WIDE, slice(msg.data, at, 8 * REGION_WIDTH)))


@internal
@view
def _leaf_perm(at: uint256) -> bytes32:
    return keccak256(concat(LEAF_WIDE, slice(msg.data, at, 8 * (TRACE_WIDTH - REGION_WIDTH))))


@internal
@view
def _leaf_comp(at: uint256) -> bytes32:
    return keccak256(concat(LEAF_EXT, slice(msg.data, at, 16)))


@internal
@view
def _leaf_fold(at: uint256) -> bytes32:
    return keccak256(concat(LEAF_OCT, slice(msg.data, at, 128)))


@internal
@view
def _leaf_periodic(at: uint256) -> bytes32:
    return keccak256(concat(LEAF_PERIODIC, slice(msg.data, at, 8 * N_PERIODIC)))


@internal
@pure
def _node(left: bytes32, right: bytes32) -> bytes32:
    return keccak256(concat(NODE, left, right))


@internal
@pure
def _sorted(idx: DynArray[uint256, MAX_Q], leaf: DynArray[bytes32, MAX_Q],
            depth: uint256) -> (DynArray[uint256, MAX_Q], DynArray[bytes32, MAX_Q]):
    """
    @notice The opened leaves by ascending index, once each: insertion into a
            sorted list, refusing an index outside the tree and two leaves at
            one index that differ.
    """
    assert len(idx) == len(leaf) and len(idx) > 0, "merkle"
    ks: DynArray[uint256, MAX_Q] = []
    vs: DynArray[bytes32, MAX_Q] = []
    for k: uint256 in range(len(idx), bound=MAX_Q):
        i: uint256 = idx[k]
        assert i >> depth == 0, "merkle"
        at: uint256 = len(ks)
        dup: bool = False
        for j: uint256 in range(len(ks), bound=MAX_Q):
            if ks[j] == i:
                assert vs[j] == leaf[k], "merkle"
                dup = True
                break
            if ks[j] > i:
                at = j
                break
        if dup:
            continue
        ks.append(0)
        vs.append(empty(bytes32))
        for r: uint256 in range(len(ks), bound=MAX_Q):
            j: uint256 = len(ks) - 1 - r
            if j == at:
                break
            ks[j] = ks[j - 1]
            vs[j] = vs[j - 1]
        ks[at] = i
        vs[at] = leaf[k]
    return ks, vs


@internal
@view
def _root(depth: uint256, idx: DynArray[uint256, MAX_Q], leaf: DynArray[bytes32, MAX_Q],
          at: uint256, n: uint256) -> bytes32:
    """
    @notice The root the `n` digests at `at` imply for the leaves `leaf` at
            `idx`. Level by level, ascending: a node whose sibling is known
            hashes with it; otherwise the next stream digest is its sibling,
            in the order `expand` reads them. The stream must be consumed
            exactly. Each level is written over the one below it in place:
            the slot of a parent is never after that of the first child.
    """
    assert depth <= MAX_DEPTH, "merkle"
    sk: DynArray[uint256, MAX_Q] = []
    sv: DynArray[bytes32, MAX_Q] = []
    sk, sv = self._sorted(idx, leaf, depth)
    ks: uint256[MAX_Q] = empty(uint256[MAX_Q])
    vs: bytes32[MAX_Q] = empty(bytes32[MAX_Q])
    c: uint256 = len(sk)
    for k: uint256 in range(c, bound=MAX_Q):
        ks[k] = sk[k]
        vs[k] = sv[k]
    read: uint256 = at
    end: uint256 = at + 32 * n
    for _: uint256 in range(depth, bound=MAX_DEPTH):
        j: uint256 = 0
        w: uint256 = 0
        for _r: uint256 in range(MAX_Q):
            if j >= c:
                break
            i: uint256 = ks[j]
            if i % 2 == 0 and j + 1 < c and ks[j + 1] == i + 1:
                vs[w] = keccak256(concat(NODE, vs[j], vs[j + 1]))
                j += 2
            else:
                assert read < end, "merkle"
                s: bytes32 = convert(slice(msg.data, read, 32), bytes32)
                read += 32
                if i % 2 == 0:
                    vs[w] = keccak256(concat(NODE, vs[j], s))
                else:
                    vs[w] = keccak256(concat(NODE, s, vs[j]))
                j += 1
            ks[w] = i >> 1
            w += 1
        c = w
    assert read == end and c == 1, "merkle"
    return vs[0]
