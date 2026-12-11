# pragma version 0.4.3
# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""
@notice Test registry only: answers `reproduced` as the test sets it, and
        locks, unlocks and slashes on the bond as a client. Never deployed.
"""

interface Bond:
    def lock(machineId: bytes32, amount: uint256): nonpayable
    def unlock(machineId: bytes32, amount: uint256): nonpayable
    def slashFor(machineId: bytes32, prover: address) -> uint256: nonpayable

live: public(HashMap[bytes32, HashMap[bytes32, bool]])


@external
def set_live(anchorId: bytes32, digest: bytes32, yes: bool):
    self.live[anchorId][digest] = yes


@external
@view
def reproduced(anchorId: bytes32, digest: bytes32) -> bool:
    return self.live[anchorId][digest]


@external
def lock(bond: Bond, m: bytes32, amount: uint256):
    extcall bond.lock(m, amount)


@external
def unlock(bond: Bond, m: bytes32, amount: uint256):
    extcall bond.unlock(m, amount)


@external
def slash(bond: Bond, m: bytes32, prover: address) -> uint256:
    return extcall bond.slashFor(m, prover)
