# pragma version 0.4.3
# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""
@title jury_seats
@notice The verdict and who kept their seat. Bit b of the outcome is set
        when at least three revealed votes set it (Jury.lean,
        majority_decides). A juror keeps its seat by revealing the outcome,
        or before a decision by revealing at all; the others forfeit their
        seat locks to the keepers through the bond.
"""

import jury_state

uses: jury_state

# Emitted when jurors who did not keep their seat forfeit their seat locks.
event SeatsForfeited:
    juryId: indexed(bytes32)
    jurors: DynArray[bytes32, 5]
    taken: uint256


@internal
@pure
def _popcount(x: uint8) -> uint256:
    c: uint256 = 0
    for i: uint256 in range(8):
        if convert(x, uint256) & (1 << i) != 0:
            c += 1
    return c


@internal
@pure
def _outcome(p: jury_state.Panel) -> uint256:
    out: uint256 = 0
    for b: uint256 in range(jury_state.BITS):
        n: uint256 = 0
        for i: uint256 in range(jury_state.SIZE):
            if convert(p.revealed, uint256) & (1 << i) != 0 and (p.votes[i] >> b) & 1 != 0:
                n += 1
        if n >= jury_state.MAJORITY:
            out |= 1 << b
    return out


@internal
@pure
def _kept(p: jury_state.Panel, i: uint256, decided: bool, outcome: uint256) -> bool:
    if convert(p.revealed, uint256) & (1 << i) == 0:
        return False
    return not decided or p.votes[i] & ((1 << jury_state.BITS) - 1) == outcome


@internal
@view
def _split(p: jury_state.Panel, decided: bool, outcome: uint256) -> (DynArray[address, 5], DynArray[bytes32, 5]):
    keepers: DynArray[address, 5] = []
    losers: DynArray[bytes32, 5] = []
    for i: uint256 in range(jury_state.SIZE):
        if self._kept(p, i, decided, outcome):
            keepers.append(staticcall jury_state.bond.ownerOf(p.jurors[i]))
        else:
            losers.append(p.jurors[i])
    return keepers, losers


@internal
def _settle_seats(jid: bytes32, decided: bool, outcome: uint256):
    # Keepers get their seats back; losers forfeit theirs to the keepers,
    # the part still owed included (NoxMachineBond.forfeit releases them).
    p: jury_state.Panel = jury_state.panels[jid]
    keepers: DynArray[address, 5] = []
    losers: DynArray[bytes32, 5] = []
    keepers, losers = self._split(p, decided, outcome)
    for i: uint256 in range(jury_state.SIZE):
        if self._kept(p, i, decided, outcome):
            extcall jury_state.bond.unseat(p.jurors[i], p.seat)
    if len(losers) == 0:
        return
    taken: uint256 = extcall jury_state.bond.forfeit(losers, p.seat, keepers)
    log SeatsForfeited(juryId=jid, jurors=losers, taken=taken)
