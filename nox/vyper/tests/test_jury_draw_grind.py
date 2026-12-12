# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""The builder of the draw block no longer seats a jury (review J10).

A panel is drawn from the seed of the block DRAW_DELAY blocks after it
opened, on weights fixed before that block exists. Whoever builds that
block chooses its hash: with three machines of 28, one share in nine of
the draw, about a hundred candidate hashes give a panel the party holds
three seats of. The seed is the RANDAO mix of the block instead, proved by
its header, which the builder cannot choose.

On the real bond, jury and TPM challenge: the builder grinds the header of
the draw block to a hash that would seat three of its machines; the draw
seats the panel of the mix, every header it can build seats that same
panel, and the genuine machine stands. The hash is the seed only once
PROOF_BLOCKS pass with no proof; a party that keeps every proof out of
that many blocks still seats its panel, and that case is shown too."""

import boa
from eth_abi import encode
from eth_utils import keccak

from bond_kit import MIN_BOND
from mix_kit import PROOF_BLOCKS, header, set_hash
from tpm_world_kit import ACTIVE, DAY, GENUINE, NOT_GENUINE, SLASHED, World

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
    """The five jurors `draw` seats for this seed, computed as the builder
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


def votes_for(w, jid, ours):
    return [NOT_GENUINE if bytes(m) in ours else GENUINE for m in w.j.panelOf(jid)[10]]


def randao(n):
    """The mix of block n: set by the beacon chain, not by its builder."""
    return keccak(b"randao" + str(n).encode())


def grind_header(w, jid, ours, n):
    """A header of block n, built by the builder, whose hash would seat
    three of its machines: it varies the extra data, as a builder can."""
    for k in range(5_000):
        hd = header(n, randao(n), extra=k.to_bytes(4, "big"))
        if sum(m in ours for m in panel(w, jid, keccak(hd))) >= 3:
            return hd, k + 1
    raise AssertionError("no candidate")


def challenged(token):
    w, party, mids = build(token)
    ours = [mids[i] for i in OURS]
    w.room(PROOF_BLOCKS + 40)
    jid = w.pay_challenge(party, mids[0])
    w.travel(blocks=7)
    return w, party, mids, ours, jid, w.j.panelOf(jid)[5]


def judged(w, jid, ours, party, victim):
    w.vote(jid, votes_for(w, jid, ours))
    w.finalize(jid)
    w.books_hold()
    return w.status(victim)


def test_the_builder_grinds_the_hash_and_the_mix_seats_the_jury(token):
    w, party, mids, ours, jid, n = challenged(token)
    hd, tries = grind_header(w, jid, ours, n)
    assert tries < 1_000
    assert sum(m in ours for m in panel(w, jid, randao(n))) < 3
    set_hash(n, keccak(hd))
    w.j.draw(jid, hd)
    seated = [bytes(m) for m in w.j.panelOf(jid)[10]]
    assert seated == panel(w, jid, randao(n)) != panel(w, jid, keccak(hd))
    assert judged(w, jid, ours, party, mids[0]) == ACTIVE
    assert w.bond_of(mids[0]) == MIN_BOND


def test_every_header_the_builder_can_build_seats_the_same_panel(token):
    w, party, mids, ours, jid, n = challenged(token)
    seats = set()
    for k in range(8):
        hd = header(n, randao(n), extra=keccak(b"try" + bytes([k])))
        with boa.env.anchor():
            set_hash(n, keccak(hd))
            w.j.draw(jid, hd)
            seats.add(tuple(bytes(m) for m in w.j.panelOf(jid)[10]))
    assert seats == {tuple(panel(w, jid, randao(n)))}


def test_no_hash_seed_while_a_proof_is_due_and_no_proof_after(token):
    w, party, mids, ours, jid, n = challenged(token)
    hd, _ = grind_header(w, jid, ours, n)
    set_hash(n, keccak(hd))
    with boa.reverts("no proof"):
        w.j.draw(jid)
    with boa.reverts("no proof"):
        w.j.draw(jid, header(n, randao(n), extra=b"other"))
    w.travel(blocks=n + PROOF_BLOCKS + 1 - boa.env.evm.patch.block_number)
    with boa.reverts("proof too late"):
        w.j.draw(jid, hd)


def test_a_party_that_keeps_out_every_proof_seats_its_panel(token):
    """The residual case: no one draws with a proof for PROOF_BLOCKS blocks.
    The ground hash then seeds the draw, and the party slashes."""
    w, party, mids, ours, jid, n = challenged(token)
    hd, _ = grind_header(w, jid, ours, n)
    w.override[n] = keccak(hd)
    w.travel(blocks=n + PROOF_BLOCKS + 1 - boa.env.evm.patch.block_number)
    w.j.draw(jid)
    assert sum(bytes(m) in ours for m in w.j.panelOf(jid)[10]) >= 3
    assert judged(w, jid, ours, party, mids[0]) == SLASHED
    gain = MIN_BOND // 2 + 2 * w.b.seatLock()
    assert gain - 3 <= w.b.credit(party) <= gain
