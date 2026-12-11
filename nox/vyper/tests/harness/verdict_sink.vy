# pragma version 0.4.3
# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""
@notice Test verdict sink only: opens panels on a jury and records the
        verdicts it is told. Never deployed.
"""

interface Jury:
    def open(kind: uint8, subject: bytes32, exclude: DynArray[bytes32, 9]) -> bytes32: nonpayable

jury: public(address)
calls: public(uint256)
last_id: public(bytes32)
last_outcome: public(uint256)
last_failed: public(bool)
last_winners: public(DynArray[address, 5])


@external
def set_jury(j: address):
    self.jury = j


@external
def open_panel(kind: uint8, subject: bytes32, exclude: DynArray[bytes32, 9]) -> bytes32:
    return extcall Jury(self.jury).open(kind, subject, exclude)


@external
def onVerdict(juryId: bytes32, outcome: uint256, failed: bool, winners: DynArray[address, 5]):
    assert msg.sender == self.jury
    self.calls += 1
    self.last_id = juryId
    self.last_outcome = outcome
    self.last_failed = failed
    self.last_winners = winners


@external
@view
def winner_count() -> uint256:
    return len(self.last_winners)
