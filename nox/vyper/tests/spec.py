# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""The Lean specification (formal/Formal/Nox/Fee.lean, Ledger.lean) written
out in Python, the oracle every Vyper result is compared with."""

YEAR = 31536000


def fee_of(amount):
    return amount // 10


def parts(fee):
    team = fee * 3 // 10
    creators = fee // 5
    return (fee, fee - team - creators, creators, team)


def split(amount):
    return parts(fee_of(amount))


def cap_at(cap0, cap_max, genesis, t):
    # Past 256 doublings any cap0 >= 1 exceeds every uint256 ceiling, so the
    # exponent is bounded there to keep the integers of the oracle small.
    d = min((t - genesis) // YEAR, 256)
    return min(cap_max, cap0 * 2**d)
