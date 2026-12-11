# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""The builder of the draw block seats a jury (review J10, open).

A panel is drawn from the hash of the block DRAW_DELAY blocks after it
opened, on weights fixed before that block exists. Whoever builds that
block can compute the panel of every candidate hash off chain and publish
one that seats its own machines. With three machines of 28, one share in
nine of the draw, a party needs about a hundred tries to hold three seats
of five, and then decides the verdict.

On the real bond, jury and TPM challenge: a party with three machines
challenges a genuine machine, grinds the draw block, and its three jurors
slash it; the party takes half the bond as challenger and the seat locks
of the honest jurors it outvoted. The same panel drawn from the hash the
chain gives leaves the party in the minority."""

import boa
from eth_abi import encode
from eth_utils import keccak

from bond_kit import MIN_BOND
from tpm_world_kit import ACTIVE, DAY, GENUINE, NOT_GENUINE, SLASHED, World, hash_of

MAX_TRIES = 64
N = 28
OURS = [25, 26, 27]


def build(token):
    w = World(token, n=N)
    party = boa.env.generate_address("party")
    mids = [w.join(i, who=party if i in OURS else None) for i in range(N)]
    w.travel(seconds=7 * DAY + 1)
    for m in mids:
        w.b.warm(m)
    w.next_epoch()
    return w, party, [bytes(m) for m in mids]


def panel(w, jid, block_hash):
    """The five jurors `draw` seats for this hash, computed as the builder
    would, from the bond views of the epoch start."""
    p = w.j.panelOf(jid)
    seed = keccak(encode(["bytes32", "bytes32", "uint256"], [block_hash, jid, p[1]]))
    weight = w.b.drawWeight()
    seats = []
    for t in range(MAX_TRIES):
        if len(seats) == 5:
            break
        r = int.from_bytes(keccak(encode(["bytes32", "uint256"], [seed, t])), "big")
        m = bytes(w.b.sample(r % weight))
        if m in [bytes(x) for x in p[13]] or m in seats:
            continue
        seats.append(m)
    return seats


def grind(w, jid, ours):
    for k in range(5_000):
        h = keccak(b"candidate" + k.to_bytes(4, "big"))
        if sum(m in ours for m in panel(w, jid, h)) >= 3:
            return h, k + 1
    raise AssertionError("no candidate")


def votes_for(w, jid, ours):
    return [NOT_GENUINE if bytes(m) in ours else GENUINE for m in w.j.panelOf(jid)[10]]


def test_the_chain_hash_leaves_the_party_a_minority(token):
    w, party, mids = build(token)
    ours = [mids[i] for i in OURS]
    victim = mids[0]
    w.room()
    jid = w.pay_challenge(party, victim)
    draw_block = w.j.panelOf(jid)[5]
    assert sum(m in ours for m in panel(w, jid, hash_of(draw_block))) < 3
    w.draw(jid)
    w.vote(jid, votes_for(w, jid, ours))
    w.finalize(jid)
    assert w.status(victim) == ACTIVE and w.bond_of(victim) == MIN_BOND


def test_the_builder_of_the_draw_block_seats_three_and_slashes(token):
    w, party, mids = build(token)
    ours = [mids[i] for i in OURS]
    victim = mids[0]
    w.room()
    jid = w.pay_challenge(party, victim)
    draw_block = w.j.panelOf(jid)[5]
    w.override[draw_block], tries = grind(w, jid, ours)
    assert tries < 1_000
    seated = w.draw(jid)
    assert seated == panel(w, jid, w.override[draw_block])
    assert sum(m in ours for m in seated) >= 3
    w.vote(jid, votes_for(w, jid, ours))
    w.finalize(jid)
    assert w.status(victim) == SLASHED
    # Half the bond as challenger, and the seat locks of the two honest
    # jurors outvoted, split among its three (rounded down).
    gain = MIN_BOND // 2 + 2 * w.b.seatLock()
    assert gain - 3 <= w.b.credit(party) <= gain
    w.books_hold()
