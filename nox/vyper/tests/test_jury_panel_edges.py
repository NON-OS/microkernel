# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""The edges of src/jury_verdict.vy, src/jury_draw.vy and src/jury_state.vy
on a whole jury: the outcome a failed panel reports, an upheld appeal with
one winner, none, or a remainder to share, vote bits past the outcome,
the round and state an appeal stores, the bounds on exclusions and
clients, a draw at the last block its hash lasts, and a draw too short
to seat."""

import os

import boa
import pytest
from eth.exceptions import Revert
from eth_abi import encode
from eth_utils import keccak

from conftest import fund, load, nox_load
from jury_kit import DAY, SEAT, build_court, mine_with_hashes, vote_all
from market import SRC, next_address
from mix_kit import draw as mix_draw
from mix_kit import set_hash

SUBJECT = b"\x05" * 32
EPOCH = 7200


@pytest.fixture
def court(token):
    return build_court(token)


def drawn(court):
    jid = court.sink.open_panel(1, SUBJECT, [])
    mine_with_hashes(6)
    mix_draw(court.jury, jid)
    return jid


def appealed(court, first, second):
    jid = drawn(court)
    vote_all(court, jid, first)
    court.jury.resolve(jid)
    appellant = boa.env.generate_address("appellant")
    fund(court.token, court.jury, appellant, 5 * SEAT)
    with boa.env.prank(appellant):
        aid = court.jury.appeal(jid)
    assert court.jury.panelOf(aid)[1] == 2 and court.jury.decisionOf(jid)[0] == 2
    mine_with_hashes(6)
    mix_draw(court.jury, aid)
    jurors = vote_all(court, aid, second)
    court.jury.resolve(aid)
    return appellant, [court.bond.ownerOf(m) for m in jurors]


def test_a_failed_panel_reports_outcome_zero(court):
    jid = drawn(court)
    for _ in range(2):
        vote_all(court, jid, [1] * 5, reveal={0})
        boa.env.time_travel(seconds=2 * DAY)
        court.jury.resolve(jid)
        mine_with_hashes(6)
        if court.jury.panelOf(jid)[2] == 1:
            mix_draw(court.jury, jid)
    assert court.sink.last_failed() and court.sink.last_outcome() == 0


def test_an_upheld_appeal_with_one_winner_pays_it_the_deposit(court):
    appellant, owners = appealed(court, [1, 1, 1, 0, 0], [3, 3, 5, 5, 1])
    assert court.jury.credit(owners[4]) == 5 * SEAT and court.jury.credit(appellant) == 0


def test_an_upheld_appeal_with_no_winner_refunds_the_appellant(court):
    appellant, _ = appealed(court, [1, 1, 1, 0, 0], [3, 3, 5, 5, 9])
    assert court.jury.credit(appellant) == 5 * SEAT


def test_the_remainder_of_an_appeal_deposit_goes_to_the_first_winner(court):
    _, owners = appealed(court, [1, 1, 1, 0, 0], [1, 1, 1, 0, 0])
    share = 5 * SEAT // 3
    assert [court.jury.credit(o) for o in owners[:3]] == [share + 5 * SEAT - 3 * share, share, share]


def test_vote_bits_past_the_eighth_are_not_outcome_bits(court):
    jid = drawn(court)
    vote_all(court, jid, [257, 257, 257, 1, 1])
    court.jury.resolve(jid)
    assert court.jury.decisionOf(jid)[3] == 1


def _unpaired(token):
    sink = load("verdict_sink.vy")
    bond = load("bond.vy", sink.address, SEAT)
    bond.pair_jury(next_address(str(boa.env.eoa)), token.address)
    return sink, bond


def test_four_clients_are_taken_and_five_refused(token):
    clients = [boa.env.generate_address(f"client{i}") for i in range(5)]
    code = boa.load_partial(os.path.join(SRC, "NoxJury.vy")).compiler_data.bytecode

    def deploy(n):
        sink, bond = _unpaired(token)
        for c in clients:
            bond.set_client(c, True)
        args = encode(["address", "address", "address[]"], [bond.address, sink.address, clients[:n]])
        return boa.env.deploy(bytecode=code + args)[1].is_error

    assert deploy(5) and not deploy(4)
    sink, bond = _unpaired(token)
    for c in clients:
        bond.set_client(c, True)
    jury = nox_load(os.path.join(SRC, "NoxJury.vy"), bond.address, sink.address, clients[:4])
    assert [jury.clients(i) for i in range(4)] == clients[:4]
    with pytest.raises(Exception):
        jury.clients(4)


def test_nine_exclusions_are_taken_and_ten_refused(court):
    sel = keccak(b"open(uint8,bytes32,bytes32[])")[:4]

    def call(n, subject):
        data = sel + encode(["uint8", "bytes32", "bytes32[]"], [1, subject, [b"\x09" * 32] * n])
        return boa.env.raw_call(court.jury.address, sender=court.sink.address, data=data)

    call(9, b"\x01" * 32)
    with pytest.raises(Revert):
        call(10, b"\x02" * 32)


def test_a_draw_at_the_last_block_its_hash_lasts_seats_the_panel(court):
    n = boa.env.evm.patch.block_number
    boa.env.time_travel(blocks=(n // EPOCH + 1) * EPOCH + 10 - n)
    jid = court.sink.open_panel(1, SUBJECT, [])
    draw_block = court.jury.panelOf(jid)[5]
    mine_with_hashes(draw_block + 256 - boa.env.evm.patch.block_number)
    set_hash(draw_block, keccak(b"draw block"))
    mix_draw(court.jury, jid)
    p = court.jury.panelOf(jid)
    assert (p[2], p[5]) == (2, draw_block)


def test_a_draw_too_short_to_seat_fails_and_seats_no_one(court):
    court.bond.set_short(True)
    jid = court.sink.open_panel(1, SUBJECT, [])
    mine_with_hashes(6)
    mix_draw(court.jury, jid)
    p = court.jury.panelOf(jid)
    assert (p[2], p[3]) == (4, 0) and court.sink.last_failed()
