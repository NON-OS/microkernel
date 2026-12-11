# pragma version 0.4.3
# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# Test token only: every transfer burns all the gas it is given and fails,
# the costliest payout a shielded pool can be made to attempt.


@external
def transfer(to: address, amount: uint256) -> bool:
    x: uint256 = 0
    for i: uint256 in range(10000000):
        x = unsafe_add(x, i)
    return True
