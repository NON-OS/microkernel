# pragma version 0.4.3
# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""
@notice Test harness only: the v4 header and format-7 decoder at the
        the parameters of attestation statement (trace width 33, 8 grind chunks,
        fold grinding on). Offsets are absolute in msg.data; with the proof
        the first argument and the words the second, the proof starts at
        byte 100. Never deployed.
"""

import v4_header
import v4_decode

ATTEST_PARAMS: constant(bytes32) = 0xca819110ed337eeeb9dfa3282d9c0a6c37e5e6eabb45170c2158be0c12117f89


@external
@view
def decode_attest(proof: Bytes[131072], words: DynArray[uint256, 64]) -> v4_decode.Layout:
    assert len(proof) >= 40, "length"
    v4_header._check(slice(proof, 0, 40), len(proof), ATTEST_PARAMS, words, 9)
    # The bytes of the proof start after the selector, its head word and its length.
    base: uint256 = 4 + convert(slice(msg.data, 4, 32), uint256) + 32
    L: v4_decode.Layout = v4_decode._decode(base, len(proof), 33, 8, True)
    return L
