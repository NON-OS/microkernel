# pragma version 0.4.3
# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# Test stand-in for the transfer verifier: a "proof" is keccak256 of the 66
# public words, so the pool is tested to pass every word it binds, and
# nothing else is accepted. Touches no storage, as the real verifier must not.


@external
@view
def verify(proof: Bytes[16384], pub: uint256[66]) -> bool:
    return len(proof) >= 32 and extract32(proof, 0) == keccak256(abi_encode(pub))
