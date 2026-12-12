# pragma version 0.4.3
# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""
@title block_mix
@notice The seed of a draw fixed to a past block. The seed is the RANDAO
        mix (prevrandao) of that block, read from its header, which must
        hash to the hash the chain keeps for the block. The builder of the
        block cannot choose the mix, as it can choose the block hash; the
        proposer of the slot before can only withhold its block. Once
        PROOF_BLOCKS have passed with no proof, the block hash is the seed
        instead, so a draw goes on even if the header encoding changes.
        Up to then, only the mix is accepted, and from then on only the
        hash: no caller picks between the two.
"""

# A London to Prague header is near 600 bytes; fields added later fit.
MAX_HEADER: constant(uint256) = 1024
# RLP prefixes: a byte below 128 is itself, 128 + n a string of n bytes
# (184 + k a longer one), 192 + n a list (248 + k a longer one); 160 is a
# 32 byte string. The mix is field 13 of the header list; difficulty is field 7.
MIX_FIELD: constant(uint256) = 13
DIFFICULTY_FIELD: constant(uint256) = 7
# The blocks a proof has before the block hash becomes the seed.
PROOF_BLOCKS: public(constant(uint256)) = 128


@internal
@pure
def _at(h: Bytes[MAX_HEADER], i: uint256) -> uint256:
    assert i < len(h), "header"
    return convert(slice(h, i, 1), uint256)


@internal
@pure
def _item(h: Bytes[MAX_HEADER], i: uint256) -> (uint256, uint256):
    """The start and length of the payload of the RLP item at i."""
    b: uint256 = self._at(h, i)
    if b < 128:
        return i, 1
    if b < 184:
        return i + 1, b - 128
    if b >= 192 and b < 248:
        return i + 1, b - 192
    n: uint256 = b - 183
    if b >= 248:
        n = b - 247
    assert n <= 2, "header"
    size: uint256 = 0
    for k: uint256 in range(2):
        if k == n:
            break
        size = size * 256 + self._at(h, i + 1 + k)
    return i + 1 + n, size


@internal
@pure
def _parse(h: Bytes[MAX_HEADER]) -> bytes32:
    """The mix of a post-merge header: the list must span the whole of h,
    the difficulty must be zero and the mix a 32 byte string."""
    start: uint256 = 0
    size: uint256 = 0
    start, size = self._item(h, 0)
    assert self._at(h, 0) >= 248 and start + size == len(h), "header"
    at: uint256 = start
    for f: uint256 in range(MIX_FIELD):
        s: uint256 = 0
        n: uint256 = 0
        s, n = self._item(h, at)
        if f == DIFFICULTY_FIELD:
            assert self._at(h, at) == 128, "difficulty"
        at = s + n
    assert self._at(h, at) == 160 and at + 33 <= len(h), "header"
    return extract32(h, at + 1)


@internal
@view
def _seed(n: uint256, header: Bytes[MAX_HEADER]) -> bytes32:
    """The seed of block n: its mix, from a header that hashes to its block
    hash, up to PROOF_BLOCKS after it, and its block hash after that, with
    no header. The caller must keep n among the last 256 blocks."""
    if block.number <= n + PROOF_BLOCKS:
        assert keccak256(header) == blockhash(n), "no proof"
        return self._parse(header)
    assert len(header) == 0, "proof too late"
    return blockhash(n)
