# pragma version 0.4.3
# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""@notice Test harness only: the draw tree. Never deployed."""

import bond_draw

initializes: bond_draw


@external
def add(slot: uint256, amount: uint256):
    bond_draw._add(slot, amount)


@external
def sub(slot: uint256, amount: uint256):
    bond_draw._sub(slot, amount)


@view
@external
def find(target: uint256) -> uint256:
    return bond_draw._find(target)


@view
@external
def prefix(slot: uint256) -> uint256:
    return bond_draw._prefix(slot)


@view
@external
def drawTotal() -> uint256:
    return bond_draw._total()


@view
@external
def liveTotal() -> uint256:
    return bond_draw._live_total()
