# pragma version 0.4.3
# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""
@notice Test harness only: the seed of block_mix.vy, callable on any header
        and block. Never deployed.
"""

import block_mix


@external
@pure
def parse(h: Bytes[block_mix.MAX_HEADER]) -> bytes32:
    return block_mix._parse(h)


@external
@view
def seed(n: uint256, h: Bytes[block_mix.MAX_HEADER]) -> bytes32:
    return block_mix._seed(n, h)
