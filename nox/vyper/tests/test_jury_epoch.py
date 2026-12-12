# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""The jury draw on the deployed bond, settlement and jury (review J1). Once
a draw seed is public, nothing anyone does before the draw moves the seats:
an exit, a warm, or a forfeit resolved on another panel leaves them as they
were, because the draw reads the bond as it stood when the epoch of its
draw block began. A draw past that epoch moves its draw block instead.
Panels are drawn in the order they opened; a panel that cannot seat five
fails and the next may be drawn."""

import boa
from eth_abi import encode
from eth_hash.auto import keccak

from bond_kit import MIN_BOND
from jury_kit import mine_with_hashes
from test_nox_deploy import DAY, FEE, STAKE, deploy, op
from mix_kit import draw as mix_draw

EPOCH = 7200
ZERO = b"\x00" * 32
# The jury minimum (review J2): a release challenge needs 25 machines.
N = 25


def into_fresh_epoch(at=10):
    b = boa.env.evm.patch.block_number
    mine_with_hashes(EPOCH - b % EPOCH + at)


def first_point(k, jid):
    """The hash the draw of `jid` reduces to its first sample point, from the
    same formula as the jury: keccak(keccak(blockhash, jid, round), 0)."""
    p = k.jury.panelOf(jid)
    get = boa.loads("@external\n@view\ndef h(n: uint256) -> bytes32:\n    return blockhash(n)\n")
    seed = keccak(encode(["bytes32", "bytes32", "uint8"], [get.h(p[5]), jid, p[1]]))
    return int.from_bytes(keccak(encode(["bytes32", "uint256"], [seed, 0])), "big")


def capped(bond):
    """The draw weight of a warmed bond with free bond for a seat (review
    J2): none below the minimum bond, at most six of them."""
    return 0 if bond < MIN_BOND else min(bond, 6 * MIN_BOND)


def owner_of_point(k, mids, h, less):
    """The machine whose cumulative draw range, in slot order and at the
    weight of its bond less `less`, holds h modulo the total, and that
    point."""
    rows = sorted(mids, key=lambda m: k.b.machineOf(m)[1])
    weights = [capped(k.b.machineOf(m)[9] - less.get(m, 0)) for m in rows]
    u, lo = h % sum(weights), 0
    for m, w in zip(rows, weights):
        if u < lo + w:
            return m, u
        lo += w


def ready(top_up=False, last=10 * MIN_BOND, bond=10 * MIN_BOND):
    k = deploy(N)
    mids = [k.register(i, last if i == N - 1 else bond, anchor=ZERO) for i in range(N)]
    boa.env.time_travel(seconds=7 * DAY)
    for m in mids:
        k.b.warm(m)
    if top_up:
        owner = k.b.ownerOf(mids[N - 1])
        k.token.mint(owner, 30 * MIN_BOND)
        with boa.env.prank(owner):
            k.token.approve(k.b.address, 30 * MIN_BOND)
            k.b.topUpBond(mids[N - 1], 30 * MIN_BOND)
        boa.env.time_travel(seconds=7 * DAY)
    into_fresh_epoch()
    return k, mids


def open_panel(k, subject, exclude=()):
    with boa.env.prank(k.s.address):
        return k.jury.open(2, subject, list(exclude))


def predicted(k, jid):
    """The seats a draw now would give, without drawing."""
    with boa.env.anchor():
        mix_draw(k.jury, jid)
        return list(k.jury.panelOf(jid)[10])


def seats(k, jid):
    return list(k.jury.panelOf(jid)[10])


def test_an_exit_after_the_seed_leaves_the_seats():
    k, mids = ready()
    jid = open_panel(k, b"\x01" * 32)
    mine_with_hashes(6)
    want = predicted(k, jid)
    with boa.env.prank(k.b.ownerOf(want[0])):
        k.b.requestExit(want[0])
    mix_draw(k.jury, jid)
    assert seats(k, jid) == want


def test_a_warm_after_the_seed_leaves_the_seats():
    k, mids = ready(top_up=True)
    jid = open_panel(k, b"\x02" * 32)
    mine_with_hashes(6)
    want = predicted(k, jid)
    k.b.warm(mids[N - 1])
    mix_draw(k.jury, jid)
    assert seats(k, jid) == want


# The bond of the last machine that puts a sample of the second draw in the
# last seat lock of the range of the juror that forfeits: there, a forfeit
# that took effect at once would move that seat. Found once by searching
# bonds against the code before review J1; not searched here.


def test_a_forfeit_resolved_after_the_seed_leaves_the_seats():
    # Every machine at the minimum bond, so a seat lock is a tenth of one.
    k, mids = ready(last=MIN_BOND, bond=MIN_BOND)
    first = open_panel(k, b"\x03" * 32)
    mine_with_hashes(6)
    mix_draw(k.jury, first)
    jurors = seats(k, first)
    salt = b"\x07" * 32
    # Two jurors vote; with fewer than three reveals the resolve settles the
    # seats at once and the three that did not reveal forfeit.
    for m in jurors[:2]:
        c = keccak(encode(["bytes32", "bytes32", "uint256", "bytes32"], [first, m, 1, salt]))
        with boa.env.prank(op(k, mids.index(m))):
            k.jury.commitVote(first, m, c)
    boa.env.time_travel(seconds=2 * DAY + 1)
    for m in jurors[:2]:
        with boa.env.prank(op(k, mids.index(m))):
            k.jury.revealVote(first, m, 1, salt)
    boa.env.time_travel(seconds=2 * DAY + 1)
    into_fresh_epoch()
    second = open_panel(k, (1).to_bytes(32, "big"))
    mine_with_hashes(6)
    want = predicted(k, second)
    # The first sample point by the bonds as the epoch began falls in the
    # range of the first seat; by the bonds after the three forfeits (the
    # weights a draw on live bond would use) it falls in another range.
    h = first_point(k, second)
    seat = k.b.machineOf(jurors[2])[10]
    assert owner_of_point(k, mids, h, {})[0] == want[0]
    moved = owner_of_point(k, mids, h, {m: seat for m in jurors[2:]})[0]
    assert moved != want[0]
    k.jury.resolve(first)
    mix_draw(k.jury, second)
    assert seats(k, second) == want


def test_a_draw_past_its_epoch_moves_its_draw_block():
    k, mids = ready()
    into_fresh_epoch(EPOCH - 20)
    jid = open_panel(k, b"\x05" * 32)
    mine_with_hashes(30)
    mix_draw(k.jury, jid)
    p = k.jury.panelOf(jid)
    assert p[2] == 1 and p[3] == 0, "still open, nobody seated"
    assert p[5] // EPOCH == boa.env.evm.patch.block_number // EPOCH
    assert k.jury.queueHead() == 0
    mine_with_hashes(6)
    mix_draw(k.jury, jid)
    assert k.jury.panelOf(jid)[3] == 5 and k.jury.queueHead() == 1


def test_panels_draw_in_order_and_a_failing_head_does_not_stall():
    k, mids = ready()
    # A release challenge whose jury excludes its nine attesters.
    r = k.release_of(b"\x66" * 32)
    with boa.env.prank(op(k, N - 1)):
        a = k.reg.publish(b"\x67" * 32, b"\x68" * 32, r)
    for i in range(9):
        with boa.env.prank(op(k, i)):
            k.reg.attest(a, mids[i], r)
    challenger = boa.env.generate_address("challenger")
    k.token.mint(challenger, FEE + STAKE)
    with boa.env.prank(challenger):
        k.token.approve(k.reg.address, FEE + STAKE)
        short = k.reg.challenge(a, r)
    later = open_panel(k, b"\x07" * 32)
    # Six exits leave 19 counted: below the nine exclusions plus 11, so the
    # challenge panel is short, while the later panel needs only 11.
    for m in mids[9:15]:
        with boa.env.prank(k.b.ownerOf(m)):
            k.b.requestExit(m)
    mine_with_hashes(6)
    with boa.reverts("not first"):
        mix_draw(k.jury, later)
    mix_draw(k.jury, short)
    assert k.jury.panelOf(short)[2] == 4, "failed: short of the drawable floor"
    mix_draw(k.jury, later)
    assert k.jury.panelOf(later)[3] == 5
