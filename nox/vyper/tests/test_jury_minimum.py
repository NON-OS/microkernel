# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""The capped draw weight and the jury minimum (review J2). A machine weighs
in the draw only while it could take a seat: active, free bond at least the
seat lock, warmed bond at least the minimum bond; it then weighs its warmed
bond capped at DRAW_CAP_MULT (6) times the minimum bond. The bond counts the
machines with weight as the epoch began, less every one that lost it
since (the genesis ones only while GENESIS_PERIOD lasts), and new jury
work (an escrowed buy, a score challenge, a bounty post, a release
challenge, a proof bounty post) starts only while that count is at least
MIN_JURY_MACHINES (25). Work already open is never refused: a contest after
the count fell opens its panel, and a panel that fails refunds as before."""

import re
from types import SimpleNamespace

import boa
import pytest
from eth_abi import encode
from eth_utils import keccak

import bounty_kit as bk
from bond_kit import ANCHOR, MIN_BOND, Kit, draw_count, drawn
from conftest import fund
from market import JURY_FEE, Operator, build
from jury_kit import mine_with_hashes
from test_jury_epoch import DAY, ZERO, into_fresh_epoch, open_panel
from test_nox_deploy import FEE, STAKE, deploy, op
from mix_kit import draw as mix_draw

CAP = 6 * MIN_BOND
SHORT = "too few machines"
BUYER = boa.env.generate_address("j2buyer")
PAYOUT = boa.env.generate_address("j2payout")


def full(n=25, keys=26):
    k = deploy(keys)
    bonds = [MIN_BOND + i * MIN_BOND // 3 for i in range(n)]
    mids = [k.register(i, b, anchor=ZERO) for i, b in enumerate(bonds)]
    boa.env.time_travel(seconds=7 * DAY)
    for m in mids:
        k.b.warm(m)
    into_fresh_epoch()
    return k, mids, bonds


def dispute_jury(m, oid):
    """The jury id the settlement opens for a contested order."""
    return keccak(encode(["bytes32", "uint256", "address", "uint8", "bytes32", "uint8"],
                         [keccak(b"NONOS.nox.jury.v1"), boa.env.evm.patch.chain_id,
                          m.jury.address, 2, oid, 0]))


@pytest.fixture(scope="module")
def world():
    with boa.env.anchor():
        yield full()


def test_weight_is_capped_counted_and_the_minimum_met(world):
    k, mids, bonds = world
    with boa.env.anchor():
        assert [drawn(k.b, m) for m in mids] == [min(b, CAP) for b in bonds]
        assert any(b > CAP for b in bonds) and any(b < CAP for b in bonds)
        assert k.b.drawWeight() == sum(min(b, CAP) for b in bonds)
        assert k.jury.drawCount() == 25
        assert k.b.juryReady() and k.jury.juryReady()
        assert k.jury.MIN_JURY_MACHINES() == 25


def test_the_count_drops_at_once_rises_next_epoch_and_gates_at_24(world):
    k, mids, _ = world
    with boa.env.anchor():
        with boa.reverts("wrong claim state"):
            k.reg.challenge(b"\x01" * 32, b"\x02" * 32)
        with boa.env.prank(k.b.ownerOf(mids[0])):
            k.b.requestExit(mids[0])
        assert drawn(k.b, mids[0]) == 0
        assert k.jury.drawCount() == 24, "a machine that left counts out at once"
        into_fresh_epoch()
        assert k.jury.drawCount() == 24
        assert not k.b.juryReady() and not k.jury.juryReady()
        with boa.reverts(SHORT):
            k.reg.challenge(b"\x01" * 32, b"\x02" * 32)
        new = k.register(25, MIN_BOND, anchor=ZERO)
        assert drawn(k.b, new) == 0, "warming bond weighs nothing"
        boa.env.time_travel(seconds=7 * DAY)
        k.b.warm(new)
        assert drawn(k.b, new) == MIN_BOND and k.jury.drawCount() == 24
        into_fresh_epoch()
        assert k.jury.drawCount() == 25 and k.jury.juryReady()


def test_a_machine_without_free_bond_for_a_seat_weighs_nothing(world):
    k, mids, bonds = world
    m, b = mids[3], bonds[3]
    with boa.env.anchor():
        with boa.env.prank(k.s.address):
            k.b.lock(m, b - MIN_BOND // 10)
        assert drawn(k.b, m) == min(b, CAP), "free bond exactly the seat lock"
        with boa.env.prank(k.s.address):
            k.b.lock(m, 1)
        assert drawn(k.b, m) == 0
        into_fresh_epoch()
        assert k.jury.drawCount() == 24 and not k.b.juryReady()
        with boa.env.prank(k.s.address):
            k.b.unlock(m, 1)
        assert drawn(k.b, m) == min(b, CAP)


def test_a_warmed_bond_below_the_minimum_weighs_nothing(world):
    k, mids, bonds = world
    m = mids[0]
    assert bonds[0] == MIN_BOND
    with boa.env.anchor():
        with boa.env.prank(k.jury.address):
            k.b.seat(m, MIN_BOND // 10)
            k.b.forfeit([m], MIN_BOND // 10, [])
        assert k.b.machineOf(m)[9] < MIN_BOND and drawn(k.b, m) == 0
        owner = k.b.ownerOf(m)
        fund(k.token, k.b, owner, MIN_BOND)
        with boa.env.prank(owner):
            k.b.topUpBond(m, MIN_BOND)
        assert drawn(k.b, m) == 0, "the top-up still warms"
        boa.env.time_travel(seconds=7 * DAY)
        k.b.warm(m)
        assert drawn(k.b, m) == k.b.machineOf(m)[9]


def test_a_slashed_machine_leaves_the_count(world):
    k, mids, _ = world
    with boa.env.anchor():
        with boa.env.prank(k.s.address):
            k.b.slashFor(mids[5], op(k, 0))
        assert drawn(k.b, mids[5]) == 0
        into_fresh_epoch()
        assert k.jury.drawCount() == 24


GENESIS_PERIOD = 180 * DAY
DRAWN, FAILED = 2, 4


def challenge_panel(k, mids):
    """A release challenge whose panel excludes the nine attesters; the
    registry takes the refund when the panel fails."""
    r = k.release_of(b"\x66" * 32)
    with boa.env.prank(op(k, 24)):
        a = k.reg.publish(b"\x67" * 32, b"\x68" * 32, r)
    for i in range(9):
        with boa.env.prank(op(k, i)):
            k.reg.attest(a, mids[i], r)
    challenger = boa.env.generate_address("j2challenger")
    k.token.mint(challenger, FEE + STAKE)
    with boa.env.prank(challenger):
        k.token.approve(k.reg.address, FEE + STAKE)
        return k.reg.challenge(a, r)


def draw_panel(k, jid):
    """Draws `jid`, moving its draw block first if its seed is gone."""
    mine_with_hashes(6)
    mix_draw(k.jury, jid)
    if k.jury.panelOf(jid)[2] == 1:
        mine_with_hashes(6)
        mix_draw(k.jury, jid)
    p = k.jury.panelOf(jid)
    return p[2], p[3]


def draw_now(k, subject, exclude=()):
    """Opens a panel, mines its seed and draws it; returns its state and
    the number seated."""
    jid = open_panel(k, subject, exclude)
    mine_with_hashes(6)
    mix_draw(k.jury, jid)
    p = k.jury.panelOf(jid)
    return p[2], p[3]


def test_the_end_of_the_genesis_period_empties_the_count_and_a_draw_is_short(world):
    k, mids, bonds = world
    with boa.env.anchor():
        assert draw_now(k, b"\x11" * 32) == (DRAWN, 5)
    with boa.env.anchor():
        jid = challenge_panel(k, mids)
        boa.env.time_travel(seconds=GENESIS_PERIOD)
        assert k.jury.drawCount() == 0, "every genesis machine leaves at once"
        assert not k.b.juryReady() and not k.jury.juryReady()
        assert [drawn(k.b, m) for m in mids] == [min(b, CAP) for b in bonds], "nothing pruned yet"
        assert draw_panel(k, jid) == (FAILED, 0), "short: no machine it may seat"


def test_the_jury_reads_the_genesis_end_from_the_bond(world):
    k, _, _ = world
    assert k.b.GENESIS_PERIOD() == GENESIS_PERIOD
    assert k.jury.genesisEnd() == k.b.genesis() + k.b.GENESIS_PERIOD()


def test_prune_is_open_and_takes_a_dead_release_out_of_the_tree(world):
    k, mids, bonds = world
    anyone = boa.env.generate_address("j2pruner")
    with boa.env.anchor():
        with boa.env.prank(anyone):
            k.b.prune(mids[2])
        assert drawn(k.b, mids[2]) == min(bonds[2], CAP), "a live release keeps its weight"
        boa.env.time_travel(seconds=GENESIS_PERIOD)
        total = k.b.drawWeight()
        with boa.env.prank(anyone):
            k.b.prune(mids[2])
        assert drawn(k.b, mids[2]) == 0
        assert k.b.drawWeight() == total, "the tree as the epoch began is unmoved"
        into_fresh_epoch()
        assert k.b.drawWeight() == total - min(bonds[2], CAP)


def test_a_draw_needs_eleven_machines_beyond_its_exclusions(world):
    k, mids, _ = world
    for n, want in ((5, (DRAWN, 5)), (6, (FAILED, 0))):
        with boa.env.anchor():
            jid = challenge_panel(k, mids)
            for m in mids[9:9 + n]:
                with boa.env.prank(k.b.ownerOf(m)):
                    k.b.requestExit(m)
            assert k.jury.drawCount() == 25 - n
            assert draw_panel(k, jid) == want, f"{25 - n} counted, nine excluded"


def test_a_refuted_release_counts_until_each_machine_is_pruned(token):
    """The residual gap the specification states: a release that stops
    counting in the registry leaves the count only as its machines are
    pruned."""
    k = Kit(token, n=3)
    mids = [k.register(i, MIN_BOND) for i in range(3)]
    boa.env.time_travel(seconds=7 * DAY)
    for m in mids:
        k.b.warm(m)
    into_fresh_epoch()
    assert draw_count(k.b) == 3
    k.reg.set_live(ANCHOR, k.release, False)
    assert draw_count(k.b) == 3, "unpruned, the dead release still counts"
    k.b.prune(mids[0])
    assert drawn(k.b, mids[0]) == 0 and draw_count(k.b) == 2
    k.b.prune(mids[1])
    k.b.prune(mids[2])
    assert draw_count(k.b) == 0
    k.reg.set_live(ANCHOR, k.release, True)
    k.b.prune(mids[0])
    assert drawn(k.b, mids[0]) == MIN_BOND, "a live release weighs again"
    assert draw_count(k.b) == 0, "a return counts from the next epoch"
    into_fresh_epoch()
    assert draw_count(k.b) == 1


@pytest.fixture
def m(token, team):
    m = build(token, team)
    m.ops = [Operator(m, f"j2m{i}") for i in range(9)]
    m.court = SimpleNamespace(jury=m.jury, machines=[(o.machine, o.address) for o in m.ops])
    return m


def test_settlement_starts_no_jury_work_while_short(m):
    seller = m.ops[0]
    lid = seller.list(m, seller.listing(3, 10**18, PAYOUT))
    lst = seller.listing(1, 10**18, PAYOUT, salt=b"\x02" * 32)
    scored = seller.list(m, lst[:6] + (keccak(b"score"),) + lst[7:])
    fund(m.token, m.s, BUYER, 10 * (10**18 + JURY_FEE))
    now = boa.env.evm.patch.timestamp
    m.bond.set_short(True)
    with boa.env.prank(BUYER):
        with boa.reverts(SHORT):
            m.s.buyEscrowed(lid, 10**18)
        with boa.reverts(SHORT):
            m.s.challengeScore(scored)
        with boa.reverts(SHORT):
            m.s.post(b"\x01" * 32, 10**18, now + DAY, now + 2 * DAY)
    m.bond.set_short(False)
    with boa.env.prank(BUYER):
        m.s.buyEscrowed(lid, 10**18)
        m.s.challengeScore(scored)
        m.s.post(b"\x01" * 32, 10**18, now + DAY, now + 2 * DAY)


def test_an_open_dispute_is_not_refused_and_a_failed_panel_refunds(m):
    seller = m.ops[0]
    lid = seller.list(m, seller.listing(3, 10**18, PAYOUT))
    fund(m.token, m.s, BUYER, 10**18 + JURY_FEE)
    with boa.env.prank(BUYER):
        oid = m.s.buyEscrowed(lid, 10**18)
    m.bond.set_short(True)
    with boa.env.prank(BUYER):
        m.s.contest(oid)
    mine_with_hashes(6)
    mix_draw(m.jury, dispute_jury(m, oid))
    assert m.jury.panelOf(dispute_jury(m, oid))[2] == FAILED, "short of the floor"
    assert m.s.orderOf(oid)[3] == 4, "refunded"


def test_a_draw_prunes_every_machine_it_skips_as_not_drawable(m):
    seller = m.ops[0]
    lid = seller.list(m, seller.listing(3, 10**18, PAYOUT))
    fund(m.token, m.s, BUYER, 10**18 + JURY_FEE)
    with boa.env.prank(BUYER):
        oid = m.s.buyEscrowed(lid, 10**18)
        m.s.contest(oid)
    # The seller machine is excluded; six others remain, three of them gone.
    gone = [o.machine for o in m.ops[6:]]
    with boa.env.prank(m.s.address):
        for g in gone:
            m.bond.lock(g, m.bond.freeBond(g))
    mine_with_hashes(6)
    mix_draw(m.jury, dispute_jury(m, oid))
    seated = set(m.jury.panelOf(dispute_jury(m, oid))[10])
    assert not seated & set(gone)
    assert any(m.bond.pruned(g) for g in gone), "a skipped machine is pruned"
    assert not any(m.bond.pruned(o.machine) for o in m.ops[:6])


def test_proof_bounty_posts_no_bounty_while_short(token):
    w = bk.deploy(token)
    poster = boa.env.generate_address("j2poster")
    w.token.mint(poster, 4 * (10**18 + bk.JURY_FEE))
    t = bk.now()
    w.bond.set_short(True)
    with boa.env.prank(poster):
        w.token.approve(w.b.address, 4 * (10**18 + bk.JURY_FEE))
        with boa.reverts(SHORT):
            w.b.post(keccak(b"statement"), 10**18, t + DAY, t + 3 * DAY)
        with boa.reverts(SHORT):
            w.b.postSealed(keccak(b"vault"), 10**18, t + DAY, t + 3 * DAY)
    w.bond.set_short(False)
    with boa.env.prank(poster):
        w.b.post(keccak(b"statement"), 10**18, t + DAY, t + 3 * DAY)


def test_no_setter_moves_the_minimum_or_the_cap(world):
    k, _, _ = world
    for c in (k.b, k.jury):
        writes = {e["name"] for e in c.abi if e["type"] == "function"
                  and e["stateMutability"] not in ("view", "pure")}
        assert not any(re.match(r"set[A-Z_]", n) or "minjury" in n.lower()
                       or "drawcap" in n.lower() for n in writes), writes
