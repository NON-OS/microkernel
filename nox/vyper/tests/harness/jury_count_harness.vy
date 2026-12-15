# pragma version 0.4.3
# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""
@notice Test harness only: the jury state module paired with a count stub,
        with the draw count and the draw block callable. Never deployed.
"""

import jury_state
import INoxJuryBond

initializes: jury_state


@deploy
def __init__(bond_: INoxJuryBond, settlement_: address, clients_: DynArray[address, 4]):
    jury_state.__init__(bond_, settlement_, clients_)


@external
@view
def draw_count() -> uint256:
    return jury_state._draw_count()


@external
@view
def draw_block() -> uint64:
    return jury_state._draw_block()
