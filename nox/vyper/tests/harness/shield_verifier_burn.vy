# pragma version 0.4.3
# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# Test stand-in for a final-layer verifier of a modelled cost: it burns about
# BURN gas, then accepts a proof whose first 32 bytes are the batch digest D,
# padded to the modelled proof size. Touches no storage.

BURN: immutable(uint256)


@deploy
def __init__(burn: uint256):
    BURN = burn


@external
@view
def verify(proof: Bytes[90000], d: bytes32) -> bool:
    start: uint256 = msg.gas
    x: bytes32 = d
    for i: uint256 in range(1000000):
        if start - msg.gas >= BURN:
            break
        x = keccak256(x)
    return len(proof) >= 32 and extract32(proof, 0) == d
