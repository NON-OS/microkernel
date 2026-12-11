# pragma version 0.4.3
# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# Test stand-in for a transfer verifier of a modelled cost: it burns about
# BURN gas, then accepts a proof whose first 32 bytes are keccak256 of the
# public words, padded to the modelled proof size. Touches no storage.

BURN: immutable(uint256)


@deploy
def __init__(burn: uint256):
    BURN = burn


@external
@view
def verify(proof: Bytes[16384], pub: uint256[66]) -> bool:
    start: uint256 = msg.gas
    x: bytes32 = empty(bytes32)
    for i: uint256 in range(1000000):
        if start - msg.gas >= BURN:
            break
        x = keccak256(x)
    return len(proof) >= 32 and extract32(proof, 0) == keccak256(abi_encode(pub))
