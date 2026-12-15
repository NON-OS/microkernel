# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""The edges of src/jury_votes.vy, src/jury_seats.vy and src/jury_appeal.vy:
each window at its last second, a vote with bits past the outcome, a
panel with one loser, and the withdrawal of an appeal credit."""

import boa
import pytest

from conftest import fund
from jury_kit import DAY, SEAT, build_court, commit, mine_with_hashes, operator_of, vote_all
from mix_kit import draw as mix_draw

SUBJECT = b"\x05" * 32
SALT = b"\x0a" * 32


@pytest.fixture
def court(token):
    return build_court(token)


def drawn(court):
    jid = court.sink.open_panel(1, SUBJECT, [])
    mine_with_hashes(6)
    mix_draw(court.jury, jid)
    return jid


def test_a_commit_at_the_end_of_its_window_is_late(court):
    jid = drawn(court)
    m = court.jury.panelOf(jid)[10][0]
    boa.env.evm.patch.timestamp = court.jury.panelOf(jid)[6]
    with boa.env.prank(operator_of(court, m)), boa.reverts("too late"):
        court.jury.commitVote(jid, m, commit(jid, m, 1, SALT))


def test_a_reveal_at_the_end_of_its_window_is_late(court):
    jid = drawn(court)
    m = court.jury.panelOf(jid)[10][0]
    with boa.env.prank(operator_of(court, m)):
        court.jury.commitVote(jid, m, commit(jid, m, 1, SALT))
    boa.env.evm.patch.timestamp = court.jury.panelOf(jid)[7]
    with boa.env.prank(operator_of(court, m)), boa.reverts("too late"):
        court.jury.revealVote(jid, m, 1, SALT)


def test_a_vote_with_bits_past_the_outcome_keeps_its_seat_and_one_loser_forfeits(court):
    jid = drawn(court)
    jurors = vote_all(court, jid, [256 + 1, 1, 1, 1, 0])
    court.jury.resolve(jid)
    assert court.jury.decisionOf(jid)[3] == 1
    boa.env.time_travel(seconds=2 * DAY)
    court.jury.finalize(jid)
    logs = [x for x in court.jury.get_logs() if type(x).__name__ == "SeatsForfeited"]
    assert [list(x.jurors) for x in logs] == [[jurors[4]]]
    assert court.bond.machineOf(jurors[0])[9] == 100 * SEAT
    assert court.bond.machineOf(jurors[4])[9] == 100 * SEAT - SEAT


def test_an_appeal_at_the_end_of_its_window_is_late(court):
    jid = drawn(court)
    vote_all(court, jid, [3] * 5)
    court.jury.resolve(jid)
    boa.env.evm.patch.timestamp = court.jury.decisionOf(jid)[1]
    with boa.reverts("too late"):
        court.jury.appeal(jid)


def test_an_appeal_credit_is_withdrawn_once_and_whole(court):
    jid = drawn(court)
    vote_all(court, jid, [3, 3, 3, 2, 2])
    court.jury.resolve(jid)
    appellant = boa.env.generate_address("appellant")
    fund(court.token, court.jury, appellant, 5 * SEAT)
    with boa.env.prank(appellant):
        aid = court.jury.appeal(jid)
    mine_with_hashes(6)
    mix_draw(court.jury, aid)
    vote_all(court, aid, [2] * 5)
    court.jury.resolve(aid)
    assert court.jury.credit(appellant) == 5 * SEAT == court.jury.totalCredit()
    with boa.env.prank(appellant):
        with boa.reverts("zero address"):
            court.jury.withdrawCredit("0x" + "00" * 20)
        court.jury.withdrawCredit(appellant)
        with boa.reverts("nothing to withdraw"):
            court.jury.withdrawCredit(appellant)
    assert court.token.balanceOf(appellant) == 5 * SEAT
    assert court.jury.credit(appellant) == 0 == court.jury.totalCredit()
