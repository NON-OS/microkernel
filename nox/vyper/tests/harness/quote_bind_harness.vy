# pragma version 0.4.3
# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""@notice Test harness only: The qualifyingData of NoxQuoteCheck fold. Never deployed."""

import NoxQuoteCheck


@external
@pure
def bound(challenge: bytes32, posture: NoxQuoteCheck.Posture) -> bytes32:
    return NoxQuoteCheck._bound(challenge, posture)
