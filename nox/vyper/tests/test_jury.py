# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""NoxJury (E6): pairing, who may open a panel, the draw by bond weight,
commit-reveal, the verdict equal to formal/Formal/Nox/Jury.lean on fuzzed
votes, losers forfeiting to keepers, a redraw without quorum, appeals
upheld and reversed, and the final verdict reported to the opener."""

import os

import boa
import pytest
from hypothesis import HealthCheck, given, settings, strategies as st

from conftest import fund, load, nox_load
from jury_kit import DAY, SEAT, build_court, mine_with_hashes, outcome_spec, vote_all
from market import SRC
from mix_kit import draw as mix_draw

SUBJECT = b"\x05" * 32


@pytest.fixture
def court(token):
    return build_court(token)


def drawn(court):
    jid = court.sink.open_panel(1, SUBJECT, [])
    mine_with_hashes(6)
    mix_draw(court.jury, jid)
    return jid


def test_pairing_refused(token):
    sink = load("verdict_sink.vy")
    bond = load("bond.vy", sink.address, SEAT)
    bond.pair_jury(boa.env.generate_address("other"), token.address)
    with boa.reverts("not paired"):
        nox_load(os.path.join(SRC, "NoxJury.vy"), bond.address, sink.address, [])


def test_only_paired_opener(court):
    with boa.reverts("not settlement"):
        court.jury.open(1, SUBJECT, [])


def test_draw_seats_five_distinct_and_locks(court):
    jid = court.sink.open_panel(1, SUBJECT, [court.machines[0][0]])
    with boa.reverts("too early"):
        mix_draw(court.jury, jid)
    mine_with_hashes(6)
    mix_draw(court.jury, jid)
    p = court.jury.panelOf(jid)
    jurors = list(p[10])
    assert p[2] == 2 and len(set(jurors)) == 5 and court.machines[0][0] not in jurors
    for m in jurors:
        assert court.bond.machineOf(m)[10] == SEAT


def test_majority_verdict_and_forfeit(court):
    jid = drawn(court)
    jurors = vote_all(court, jid, [7, 7, 7, 1, 0])
    court.jury.resolve(jid)
    d = court.jury.decisionOf(jid)
    assert d[0] == 1 and d[3] == 7
    with boa.reverts("too early"):
        court.jury.finalize(jid)
    boa.env.time_travel(seconds=2 * DAY)
    court.jury.finalize(jid)
    assert court.sink.calls() == 1 and court.sink.last_outcome() == 7
    assert not court.sink.last_failed() and court.sink.winner_count() == 3
    for m in jurors:
        assert court.bond.machineOf(m)[10] == 0
    assert court.bond.machineOf(jurors[3])[9] == 100 * SEAT - SEAT
    assert court.bond.machineOf(jurors[0])[9] == 100 * SEAT


def test_no_quorum_redraws_then_fails(court):
    jid = drawn(court)
    vote_all(court, jid, [1, 1, 1, 1, 1], reveal={0, 1})
    boa.env.time_travel(seconds=2 * DAY)
    court.jury.resolve(jid)
    p = court.jury.panelOf(jid)
    assert p[2] == 1 and p[1] == 1 and p[3] == 0
    mine_with_hashes(6)
    mix_draw(court.jury, jid)
    vote_all(court, jid, [1, 1, 1, 1, 1], reveal={0})
    boa.env.time_travel(seconds=2 * DAY)
    court.jury.resolve(jid)
    assert court.sink.last_failed() and court.jury.panelOf(jid)[2] == 4


@pytest.mark.parametrize("reverse", [False, True])
def test_appeal(court, reverse):
    jid = drawn(court)
    first = vote_all(court, jid, [3, 3, 3, 2, 2])
    court.jury.resolve(jid)
    appellant = boa.env.generate_address("appellant")
    fund(court.token, court.jury, appellant, 5 * SEAT)
    with boa.env.prank(appellant):
        aid = court.jury.appeal(jid)
    mine_with_hashes(6)
    mix_draw(court.jury, aid)
    assert not set(court.jury.panelOf(aid)[10]) & set(first)
    final = 2 if reverse else 3
    vote_all(court, aid, [final] * 5)
    court.jury.resolve(aid)
    assert court.sink.last_outcome() == final
    assert court.jury.decisionOf(jid)[0] == 3 and court.jury.held() == 0
    assert (court.jury.credit(appellant) == 5 * SEAT) == reverse


@settings(max_examples=60, deadline=None, suppress_health_check=[HealthCheck.function_scoped_fixture])
@given(votes=st.lists(st.integers(0, 255), min_size=5, max_size=5),
       revealed=st.sets(st.integers(0, 4), min_size=3, max_size=5))
def test_verdict_matches_spec(token, votes, revealed):
    court = build_court(token)
    jid = drawn(court)
    vote_all(court, jid, votes, reveal=revealed)
    if len(revealed) < 5:
        boa.env.time_travel(seconds=2 * DAY)
    court.jury.resolve(jid)
    assert court.jury.decisionOf(jid)[3] == outcome_spec(votes, sorted(revealed))
