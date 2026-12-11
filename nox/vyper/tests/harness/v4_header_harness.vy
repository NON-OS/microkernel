# pragma version 0.4.3
# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""
@notice Test harness only: the v4 header checks at the attestation
        the accepted parameter of the statement id and its nine public words. Never
        deployed.
"""

import v4_header

ATTEST_PARAMS: constant(bytes32) = 0xca819110ed337eeeb9dfa3282d9c0a6c37e5e6eabb45170c2158be0c12117f89
ATTEST_WORDS: constant(uint256) = 9


@external
@pure
def check_attest(proof: Bytes[131072], words: DynArray[uint256, 64]) -> bytes32:
    # Only the header leaves calldata; the proof itself is never copied.
    assert len(proof) >= 40, "length"
    return v4_header._check(slice(proof, 0, 40), len(proof), ATTEST_PARAMS, words, ATTEST_WORDS)
