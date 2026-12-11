# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""NoxTpmChallenge.audit on the real bond, jury and TPM challenge (review
T11): the audit challenges the machine whose range of draw weight holds the
seed, in the tree of the epoch start, and a machine with no weight has no
range. The weights are checked against a model written here from the
specification (slots in order of registration, weight the warmed bond up
to six minimum bonds), not read from the bond. The last test shows the
lever of review T1: the builder of the seed block, trying hashes, picks the
machine the audit challenges."""

import boa
from eth_abi import encode
from eth_utils import keccak

from bond_kit import MIN_BOND
from tpm_world_kit import DAY, EPOCH, World, hash_of

AUDIT_TAG = keccak(b"NONOS.nox.audit.v1")
WARM = 28
BONDS = [MIN_BOND * (1 + i % 8) for i in range(WARM)]


def build(token):
    """28 machines warmed with bonds of 1 to 8 minimum bonds, two
    registered after them and still warming."""
    w = World(token, n=WARM + 2)
    mids = [w.join(i, BONDS[i]) for i in range(WARM)]
    w.travel(seconds=7 * DAY + 1)
    for m in mids:
        w.b.warm(m)
    cold = [w.join(WARM), w.join(WARM + 1)]
    w.next_epoch()
    return w, [bytes(m) for m in mids], [bytes(m) for m in cold]


def weights(bonds):
    return [min(b, 6 * MIN_BOND) for b in bonds]


def pick(ws, mids, seed_hash, epoch):
    """The machine the specification draws for this seed."""
    seed = int.from_bytes(keccak(encode(["bytes32", "bytes32", "uint256"],
                                        [AUDIT_TAG, seed_hash, epoch])), "big")
    target = seed % sum(ws)
    for m, wt in zip(mids, ws):
        if target < wt:
            return m
        target -= wt
    raise AssertionError("target beyond the total")


def grind(ws, mids, epoch, want):
    """The first candidate hash whose seed draws `want`, and the tries."""
    for k in range(10_000):
        h = keccak(b"candidate" + k.to_bytes(4, "big") + epoch.to_bytes(8, "big"))
        if pick(ws, mids, h, epoch) == want:
            return h, k + 1
    raise AssertionError("no candidate")


def audit(w):
    who = w.auditor = boa.env.generate_address("auditor")
    with boa.env.prank(who):
        jid = w.tc.audit()
    return bytes(w.tc.machineOfJury(jid))


def epoch_now():
    return boa.env.evm.patch.block_number // EPOCH


def test_the_audit_draws_the_machine_whose_weight_holds_the_seed(token):
    w, mids, cold = build(token)
    ws = weights(BONDS)
    assert w.b.drawWeight() == sum(ws)
    # The hash the chain gives, then one chosen to land on each end of the
    # slot order and on a machine whose bond is above the cap.
    seen = []
    for want in [None, mids[0], mids[-1], mids[6]]:
        e = epoch_now() + 1
        if want is not None:
            w.override[e * EPOCH], _ = grind(ws, mids, e, want)
        w.next_epoch()
        h = w.override.get(e * EPOCH) or hash_of(e * EPOCH)
        expected = pick(ws, mids, h, e)
        assert want is None or expected == want
        got = audit(w)
        assert got == expected and got not in cold
        seen.append(got)
    assert len(set(seen)) == len(seen)


def test_the_audit_reads_the_weights_of_the_epoch_start(token):
    w, mids, _ = build(token)
    ws = weights(BONDS)
    x = mids[5]
    e = epoch_now() + 1
    w.override[e * EPOCH], _ = grind(ws, mids, e, x)
    w.next_epoch()
    # Inside the epoch, after its seed block: x asks to exit and loses its
    # weight; the audit still draws it, as the tree stood at the start.
    with boa.env.prank(w.op(5)):
        w.b.requestExit(x)
    live = [0 if m == x else wt for m, wt in zip(mids, ws)]
    assert pick(live, mids, w.override[e * EPOCH], e) != x
    assert w.b.drawWeight() == sum(ws)
    assert audit(w) == x
    assert w.tc.challengeOf(x)[0] == w.auditor


def test_a_machine_with_no_weight_has_no_range(token):
    w, mids, cold = build(token)
    ws = weights(BONDS)
    for c in cold:
        assert w.b.machineOf(c)[3] == 1
    # Every target from each end of each weighted range maps to that
    # machine, so the ranges tile the total and leave none to the cold.
    at = 0
    for m, wt in zip(mids, ws):
        assert bytes(w.b.sample(at)) == m
        assert bytes(w.b.sample(at + wt - 1)) == m
        at += wt
    assert at == w.b.drawWeight()


def test_the_builder_of_the_seed_block_picks_the_audited_machine(token):
    """Review T1, a Low kept open: the seed is the hash of the first block
    of the epoch, and its builder can try hashes off chain."""
    w, mids, _ = build(token)
    ws = weights(BONDS)
    victim = mids[0]  # the smallest weight, one share in 109
    e = epoch_now() + 1
    w.override[e * EPOCH], tries = grind(ws, mids, e, victim)
    assert tries < 1_000
    w.next_epoch()
    assert audit(w) == victim
