# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""Builds NoxJury paired with the test bond and a test verdict sink, enrols
machines, supplies block hashes for the draw, and casts commit-reveal votes."""

import os
from dataclasses import dataclass

import boa
from eth_abi import encode
from eth_utils import keccak

from conftest import HERE, load, nox_load
from market import SRC, next_address

SEAT = 10**18
DAY = 86400


@dataclass
class Court:
    token: object
    bond: object
    sink: object
    jury: object
    machines: list


def build_court(token, n=12, bond_each=100 * SEAT):
    sink = load("verdict_sink.vy")
    bond = load("bond.vy", sink.address, SEAT)
    planned = next_address(str(boa.env.eoa))
    bond.pair_jury(planned, token.address)
    jury = nox_load(os.path.join(SRC, "NoxJury.vy"), bond.address, sink.address, [])
    assert jury.address == planned
    sink.set_jury(jury.address)
    machines = []
    for i in range(n):
        op = boa.env.generate_address(f"juror{i}")
        m = keccak(b"jm" + bytes([i]))
        bond.enrol(m, op, b"\x00" * 32, bond_each)
        machines.append((m, op))
    return Court(token, bond, sink, jury, machines)


def mine_with_hashes(blocks):
    """Advances `blocks` blocks and gives each recent block a nonzero hash."""
    boa.env.time_travel(blocks=blocks)
    n = boa.env.evm.patch.block_number
    boa.env.evm.patch.prev_hashes = [keccak(b"block" + str(n - 1 - i).encode())
                                     for i in range(255)]


def operator_of(court, m):
    return dict(court.machines)[m]


def commit(jid, m, vote, salt):
    return keccak(encode(["bytes32", "bytes32", "uint256", "bytes32"], [jid, m, vote, salt]))


def vote_all(court, jid, votes, reveal=None):
    """Each juror commits votes[i]; those in `reveal` (default all) reveal."""
    jurors = list(court.jury.panelOf(jid)[10])
    salts = [keccak(b"salt" + bytes([i])) for i in range(5)]
    for i, m in enumerate(jurors):
        with boa.env.prank(operator_of(court, m)):
            court.jury.commitVote(jid, m, commit(jid, m, votes[i], salts[i]))
    boa.env.time_travel(seconds=2 * DAY)
    for i, m in enumerate(jurors):
        if reveal is None or i in reveal:
            with boa.env.prank(operator_of(court, m)):
                court.jury.revealVote(jid, m, votes[i], salts[i])
    return jurors


def outcome_spec(votes, revealed):
    """formal/Formal/Nox/Jury.lean, outBit: bit b set by three or more."""
    out = 0
    for b in range(8):
        if sum(1 for i in revealed if (votes[i] >> b) & 1) >= 3:
            out |= 1 << b
    return out
