# pragma version 0.4.3
# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""@notice Test harness only: BLAKE3 of one chunk. Never deployed."""

import bond_blake3


@external
@pure
def hash(input: Bytes[1024]) -> bytes32:
    return bond_blake3._hash(input)
