# pragma version 0.4.3
# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""
@title fee_split
@notice The NOX fee and its split, fixed in code. The fee is 10% of each
        payment, rounded down. Of the fee, 30% goes to the team address
        and 20% to the creators' pool, both rounded down; the work pool
        takes the rest, so the three parts sum to the fee to the wei.
        Specification: formal/Formal/Nox/Fee.lean (split_sum, team_bounds,
        creators_bounds, work_bounds, split_exact, no_overflow).
"""

# The fee is one tenth of a payment: 1000 basis points.
FEE_DIVISOR: constant(uint256) = 10


struct Parts:
    fee: uint256
    work: uint256
    creators: uint256
    team: uint256


@internal
@pure
def fee_of(amount: uint256) -> uint256:
    return amount // FEE_DIVISOR


@internal
@pure
def parts(fee: uint256) -> Parts:
    # fee <= 2**256 // 10 for every fee taken, so fee * 3 cannot overflow
    # (no_overflow); team + creators <= fee (no_underflow).
    team: uint256 = fee * 3 // 10
    creators: uint256 = fee // 5
    return Parts(fee=fee, work=fee - team - creators, creators=creators, team=team)


@internal
@pure
def split(amount: uint256) -> Parts:
    return self.parts(amount // FEE_DIVISOR)
