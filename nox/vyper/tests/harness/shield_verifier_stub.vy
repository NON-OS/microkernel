# pragma version 0.4.3
# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# Test stand-in for the final-layer verifier: a "proof" is the batch digest D
# itself, so the pool is tested to bind every byte of D, and nothing else is
# accepted. Touches no storage, as the real verifier must not.


@external
@view
def verify(proof: Bytes[90000], d: bytes32) -> bool:
    return len(proof) == 32 and extract32(proof, 0) == d
