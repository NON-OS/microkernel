# pragma version 0.4.3
# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""
@notice Test harness only: the header, the format-7 decoder and the tree
        openings at the parameters of the attestation statement, with the query
        positions given; and the bare walk over one stream. Never deployed.
"""

import v4_header
import v4_decode
import v4_merkle
import v4_trees

ATTEST_PARAMS: constant(bytes32) = 0xca819110ed337eeeb9dfa3282d9c0a6c37e5e6eabb45170c2158be0c12117f89
PERIODIC_ROOT: constant(bytes32) = 0xaeb47d73baf1404fa29b4b5d0a9f31e659465ae90717ae141679c77a000a55fb


@internal
@view
def _layout(proof_len: uint256, header: Bytes[40], words: DynArray[uint256, 64]) -> v4_decode.Layout:
    v4_header._check(header, proof_len, ATTEST_PARAMS, words, 9)
    # The bytes of the proof start after the selector, its head word and its length.
    base: uint256 = 4 + convert(slice(msg.data, 4, 32), uint256) + 32
    return v4_decode._decode(base, proof_len, 33, 8, True)


@external
@view
def decode_attest(proof: Bytes[131072], words: DynArray[uint256, 64],
                  pos: DynArray[uint256, 32]) -> bool:
    assert len(proof) >= 40, "length"
    L: v4_decode.Layout = self._layout(len(proof), slice(proof, 0, 40), words)
    return True


@external
@view
def open_attest(proof: Bytes[131072], words: DynArray[uint256, 64],
                pos: DynArray[uint256, 32]) -> bool:
    assert len(proof) >= 40, "length"
    L: v4_decode.Layout = self._layout(len(proof), slice(proof, 0, 40), words)
    v4_trees._check(L, pos, PERIODIC_ROOT)
    return True


@external
@view
def root(stream: Bytes[32768], depth: uint256, idx: DynArray[uint256, 32],
         leaf: DynArray[bytes32, 32]) -> bytes32:
    assert len(stream) % 32 == 0, "merkle"
    at: uint256 = 4 + convert(slice(msg.data, 4, 32), uint256) + 32
    return v4_merkle._root(depth, idx, leaf, at, len(stream) // 32)
