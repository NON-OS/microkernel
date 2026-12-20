# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""The bound of src/jury_state.vy MAX_TRIES on a whole jury: a draw that
seats its fifth juror on the last of its 64 samples is drawn, and one that
would need a 65th fails. An excluded machine holding most of the weight
turns most samples away, and a mirror of src/jury_draw.vy finds the
subjects whose seeds land the fifth seat on each try."""

import boa
import pytest
from eth_abi import encode
from eth_utils import keccak

from jury_kit import SEAT, build_court, mine_with_hashes

EPOCH = 7200
PROOF_BLOCKS = 128
DRAW_DELAY = 5
TAG_JURY = keccak(b"NONOS.nox.jury.v1")
HEAVY = keccak(b"heavy")
DRAWN, FAILED = 2, 4


@pytest.fixture
def court(token):
    court = build_court(token, n=5, bond_each=SEAT)
    court.bond.enrol(HEAVY, boa.env.generate_address("heavy"), b"\x00" * 32, 55 * SEAT)
    n = boa.env.evm.patch.block_number
    if n % EPOCH + DRAW_DELAY + PROOF_BLOCKS + 2 >= EPOCH:
        boa.env.time_travel(blocks=EPOCH - n % EPOCH)
    return court


def last_try(court, subject, draw_block):
    """The try on which the draw seats its fifth juror, or None."""
    jid = keccak(encode(["bytes32", "uint256", "address", "uint8", "bytes32", "uint8"],
                        [TAG_JURY, boa.env.evm.patch.chain_id, court.jury.address, 1, subject, 0]))
    seed = keccak(encode(["bytes32", "bytes32", "uint8"],
                         [keccak(b"block" + str(draw_block).encode()), jid, 0]))
    order = [m for m, _ in court.machines] + [HEAVY]
    weights = [SEAT] * 5 + [55 * SEAT]
    seated = []
    for t in range(65):
        target = int.from_bytes(keccak(encode(["bytes32", "uint256"], [seed, t])), "big") % (60 * SEAT)
        for m, w in zip(order, weights):
            if target < w:
                break
            target -= w
        if m != HEAVY and m not in seated:
            seated.append(m)
            if len(seated) == 5:
                return t
    return None


def drawn_state(court, at):
    draw_block = boa.env.evm.patch.block_number + DRAW_DELAY
    subject = next(s for s in (keccak(b"subject" + i.to_bytes(4, "big")) for i in range(100_000))
                   if last_try(court, s, draw_block) == at)
    jid = court.sink.open_panel(1, subject, [HEAVY])
    assert court.jury.panelOf(jid)[5] == draw_block
    mine_with_hashes(DRAW_DELAY + PROOF_BLOCKS + 1)
    court.jury.draw(jid)
    return court.jury.panelOf(jid)[2]


def test_a_fifth_seat_on_the_last_of_64_tries_is_drawn(court):
    assert drawn_state(court, 63) == DRAWN


def test_a_draw_that_needs_a_65th_try_fails(court):
    assert drawn_state(court, 64) == FAILED
    assert court.sink.last_failed()
