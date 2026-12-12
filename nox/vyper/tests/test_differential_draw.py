# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""The jury draw of the Vyper set against the Solidity reference (review J1),
seat by seat, from one seed. The Vyper bond and NoxJury run as deployed;
the reference bond enrols the same machines, in the same slots and with the
same bonds, without a quote (test/helpers/DrawHarness.sol), and the
reference jury draws from the seed the Vyper jury derives from its draw
block. Before each draw, once its seed is public, the same calls go to both
sides: a warm, an exit, a lock by the settlement, a forfeit by the jury.
Both sides must seat the same machines, owe the same seat bond and lock the
same amounts, draw after draw. A side that read the draw weights live
rather than as the epoch began would seat others: the exit of the first
seat after the seed below changes the first seat then."""

import os

import boa
from eth_abi import encode
from eth_utils import keccak
from hypothesis import HealthCheck, given, settings, strategies as st

import reference
from bond_kit import MIN_BOND
from conftest import load, runs
from jury_kit import mine_with_hashes
from market import next_address
from test_jury_epoch import DAY, N, deploy, into_fresh_epoch, open_panel
from mix_kit import draw as mix_draw

pytestmark = reference.gate()
OUT = os.path.join(os.path.dirname(__file__), "..", "..", "package", "contracts", "out",
                   "DrawHarness.sol")
RELEASE = keccak(b"draw release")
BOND = 10 * MIN_BOND


class Side:
    def __init__(self, bond, jury, settlement, opener):
        self.bond, self.jury, self.settlement, self.opener = bond, jury, settlement, opener


def pair(bonds=None):
    bonds = bonds or [BOND + i * MIN_BOND // 3 for i in range(N)]
    k = deploy(max(N, len(bonds)))
    eoa = str(boa.env.eoa)
    sink = load("verdict_sink.vy")
    planned = next_address(eoa, 1)
    bond = reference._deploy_artifact(os.path.join(OUT, "DrawBondHarness.json"),
                                      ["address", "address", "address", "uint256"],
                                      [k.token.address, sink.address, planned, MIN_BOND],
                                      "DrawBondHarness")
    sink.set_jury(planned)
    jury = reference._deploy_artifact(os.path.join(OUT, "SeededJury.json"),
                                      ["address", "address"], [bond.address, sink.address],
                                      "SeededJury")
    assert str(jury.address) == planned
    mids = [k.register(i, bonds[i], anchor=b"\x00" * 32) for i in range(len(bonds))]
    k.token.mint(eoa, 10**30)
    k.token.approve(bond.address, 10**30)
    for m in mids:
        bond.enrol(m, k.b.ownerOf(m), RELEASE, k.b.machineOf(m)[9])
    v = Side(k.b, k.jury, k.s.address, lambda subject: open_panel(k, subject))
    r = Side(bond, jury, sink.address, lambda subject: sink.open_panel(2, subject, []))
    for m in mids:
        owner = k.b.ownerOf(m)
        for s in (v, r):
            k.token.mint(owner, MIN_BOND)
            with boa.env.prank(owner):
                k.token.approve(s.bond.address, MIN_BOND)
    boa.env.time_travel(seconds=7 * DAY)
    for m in mids:
        for s in (v, r):
            s.bond.warm(m)
    into_fresh_epoch()
    return k, v, r, mids


def seed_of(k, jid):
    p = k.jury.panelOf(jid)
    get = boa.loads("@external\n@view\ndef h(n: uint256) -> bytes32:\n    return blockhash(n)\n")
    return keccak(encode(["bytes32", "bytes32", "uint8"], [get.h(p[5]), jid, p[1]]))


def both(sides, f):
    """Calls f on each side; both must accept or both refuse."""
    ok = []
    for s in sides:
        try:
            f(s)
            ok.append(True)
        except boa.BoaError:
            ok.append(False)
    assert ok[0] == ok[1], ok


def apply(k, sides, mids, op):
    kind, i = op
    m = mids[i % len(mids)]
    owner = k.b.ownerOf(m)
    if kind == "top":
        def top(s):
            with boa.env.prank(owner):
                s.bond.topUpBond(m, MIN_BOND // 7)
        both(sides, top)
    elif kind == "warm":
        both(sides, lambda s: s.bond.warm(m))
    elif kind == "exit":
        def leave(s):
            with boa.env.prank(owner):
                s.bond.requestExit(m)
        both(sides, leave)
    elif kind == "lock":
        def lock(s):
            with boa.env.prank(s.settlement):
                s.bond.lock(m, MIN_BOND // 4)
        both(sides, lock)
    elif kind == "forfeit":
        def lose(s):
            with boa.env.prank(s.jury.address):
                s.bond.forfeit([m], MIN_BOND // 10, [])
        both(sides, lose)


def state(s, mids):
    return [(s.bond.machineOf(m)[9], s.bond.machineOf(m)[10], tuple(s.bond.owingOf(m)))
            for m in mids]


def draw_both(k, v, r, mids, subject, after_seed):
    """Opens a panel on each side, makes the seed public, applies the calls
    after it to both (`after_seed`, or what it returns given the Vyper
    panel), then draws both from the one seed."""
    jv, jr = v.opener(subject), r.opener(subject)
    mine_with_hashes(6)
    r.jury.setSeed(seed_of(k, jv))
    if callable(after_seed):
        after_seed = after_seed(jv)
    for op in after_seed:
        apply(k, (v, r), mids, op)
    mix_draw(v.jury, jv)
    r.jury.draw(jr)
    pv, pr = v.jury.panelOf(jv), r.jury.panelOf(jr)
    assert (pv[2], pv[3]) == (pr[2], pr[3]), "state and seats taken"
    assert list(pv[10]) == list(pr[10]), "the seats"
    assert state(v, mids) == state(r, mids)
    return list(pv[10])


def test_the_first_seat_exits_after_the_seed_and_both_seat_it():
    k, v, r, mids = pair()
    first = []

    def exit_first(jv):
        with boa.env.anchor():
            mix_draw(v.jury, jv)
            first.append(list(v.jury.panelOf(jv)[10])[0])
        return [("exit", mids.index(first[0]))]

    seats = draw_both(k, v, r, mids, b"\x02" * 32, exit_first)
    assert seats[0] == first[0] and len(set(seats)) == 5
    assert v.bond.machineOf(first[0])[3] == 2, "the first seat is exiting"


ops = st.lists(st.tuples(st.sampled_from(["top", "warm", "exit", "lock", "forfeit"]),
                         st.integers(0, N - 1)), max_size=4)


@settings(max_examples=runs(8), deadline=None,
          suppress_health_check=[HealthCheck.too_slow, HealthCheck.data_too_large])
@given(rounds=st.lists(st.tuples(ops, ops, st.booleans()), min_size=1, max_size=3))
def test_both_juries_seat_the_same_machines_draw_after_draw(rounds):
    with boa.env.anchor():
        k, v, r, mids = pair()
        for n, (before, after, next_epoch) in enumerate(rounds):
            for op in before:
                apply(k, (v, r), mids, op)
            if next_epoch:
                into_fresh_epoch()
            draw_both(k, v, r, mids, keccak(b"subject" + bytes([n])), after)
