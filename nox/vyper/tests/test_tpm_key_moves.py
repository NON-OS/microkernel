# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""A fake that took the key hash of a real TPM cannot keep it (review B13).

Before this rule the key moved to a fresh id only when a TPM jury slashed
the fake. A fake that proved its own equivocation, before or during a
challenge, ended SLASHED with no bond: the verdict found nothing to slash,
the key never moved, and no later challenge could be opened. A fake that
asked to exit at once withdrew its whole bond on day 21, before a late
challenge reached its verdict, with the same end at no cost. Now every
slash and every close moves the key, and the bond refuses withdrawBond
while a TPM challenge of the machine is open.

On the real bond, jury and TPM challenge deployed together."""

import boa
import pytest

from bond_kit import MIN_BOND
from tpm_world_kit import CLOSED, DAY, NOT_GENUINE, SLASHED, World

REAL, FAKE = 0, 1


@pytest.fixture
def w(token):
    w = World(token)
    w.populate(range(2, 28))  # 26 honest machines with draw weight
    return w


def squat(w):
    """Key 1 (a software key) registers under the key hash of TPM 0."""
    w.eks[FAKE] = w.eks[REAL]
    fake = w.join(FAKE)
    assert fake == w.b.machineIdOf(w.eks[REAL])
    with boa.reverts("already registered"):
        w.join(REAL)
    return fake


def self_slash(w, fake):
    a, sig_a = w.statement(FAKE, body=b"\x01" * 32)
    b, sig_b = w.statement(FAKE, body=b"\x02" * 32)
    with boa.env.prank(w.op(FAKE)):
        w.b.proveEquivocation(a, sig_a, b, sig_b)
    assert w.status(fake) == SLASHED


def the_tpm_joins(w, fake):
    fresh = w.b.machineIdOf(w.eks[REAL])
    assert fresh != fake
    assert w.join(REAL) == fresh and w.b.isActive(fresh)
    assert w.status(fake) in (SLASHED, CLOSED), "the id the fake leaves stays closed"


def test_a_fake_that_slashes_itself_frees_the_key(w):
    fake = squat(w)
    self_slash(w, fake)
    the_tpm_joins(w, fake)


def test_a_fake_that_slashes_itself_under_a_challenge_frees_the_key(w):
    fake = squat(w)
    w.room()
    jid = w.pay_challenge(w.op(REAL), fake)
    self_slash(w, fake)
    w.judge(jid, [NOT_GENUINE] * 5)
    assert w.tc.challengeOf(fake)[0] == "0x" + "00" * 20
    the_tpm_joins(w, fake)
    w.books_hold()


def test_a_challenged_fake_cannot_leave_before_its_verdict(w):
    fake = squat(w)
    attacker, victim = w.op(FAKE), w.op(REAL)
    with boa.env.prank(attacker):
        w.b.requestExit(fake)
    w.travel(seconds=18 * DAY)
    w.room()
    jid = w.pay_challenge(victim, fake)
    w.draw(jid)
    w.vote(jid, [NOT_GENUINE] * 5)
    w.travel(seconds=1 * DAY + 600)            # day 21: the exit time has come
    with boa.env.prank(attacker), boa.reverts("challenged"):
        w.b.withdrawBond(fake)
    w.finalize(jid)
    assert w.status(fake) == SLASHED and w.b.credit(victim) == MIN_BOND // 2
    assert w.b.credit(attacker) == 0, "nothing of the bond comes back to the fake"
    the_tpm_joins(w, fake)
    w.books_hold()


def test_a_fake_that_leaves_unchallenged_frees_the_key(w):
    fake = squat(w)
    with boa.env.prank(w.op(FAKE)):
        w.b.requestExit(fake)
    w.travel(seconds=21 * DAY)
    with boa.env.prank(w.op(FAKE)):
        w.b.withdrawBond(fake)
    assert w.status(fake) == CLOSED
    the_tpm_joins(w, fake)


def test_a_machine_that_left_registers_its_tpm_again(w):
    mid = w.join(REAL)
    with boa.env.prank(w.op(REAL)):
        w.b.requestExit(mid)
    w.travel(seconds=21 * DAY)
    with boa.env.prank(w.op(REAL)):
        w.b.withdrawBond(mid)
    again = w.join(REAL)
    assert again != mid and w.b.isActive(again) and w.status(mid) == CLOSED


def test_a_withdrawal_with_no_challenge_open_is_not_held(w):
    mid = w.join(REAL)
    w.room()
    jid = w.pay_challenge(w.op(FAKE), mid)
    with boa.env.prank(w.op(REAL)):
        w.b.requestExit(mid)
    w.judge(jid, [1] * 5)                      # genuine: the challenge closes
    w.travel(seconds=21 * DAY)
    with boa.env.prank(w.op(REAL)):
        w.b.withdrawBond(mid)
    assert w.status(mid) == CLOSED
