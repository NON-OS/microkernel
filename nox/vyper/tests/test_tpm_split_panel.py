# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""A split TPM jury slashes nobody (review T12).

The verdict the jury gives a TPM challenge is one bit, GENUINE, which needs
three revealed votes. An outcome without it used to slash the machine, so
two jurors who voted not genuine, against two who voted genuine and one who
stayed silent, slashed a machine most revealed votes found genuine; one
such juror did, with two silent. A slash now needs three jurors who voted
not genuine. A panel that reaches neither decides nothing: the fee is
burned, the machine keeps its bond and may be challenged again.

On the real bond, jury and TPM challenge deployed together."""

import boa
import pytest

from bond_kit import MIN_BOND
from tpm_world_kit import ACTIVE, GENUINE, NOT_GENUINE, SLASHED, World


@pytest.fixture
def w(token):
    w = World(token)
    w.mids = w.populate(range(0, 27))
    return w


def challenge(w, target):
    challenger = boa.env.generate_address("challenger")
    w.room()
    return challenger, w.pay_challenge(challenger, target)


@pytest.mark.parametrize("votes", [
    [GENUINE, GENUINE, NOT_GENUINE, NOT_GENUINE, None],  # two against two, one silent
    [GENUINE, GENUINE, NOT_GENUINE, None, None],         # two against one, two silent
    [GENUINE, NOT_GENUINE, NOT_GENUINE, None, None],     # one against two, two silent
])
def test_a_split_panel_slashes_nobody_and_burns_the_fee(w, votes):
    target = w.mids[0]
    challenger, jid = challenge(w, target)
    w.draw(jid)
    supply = w.token.totalSupply()
    w.vote(jid, votes)
    w.finalize(jid)
    assert w.status(target) == ACTIVE and w.bond_of(target) == MIN_BOND
    assert w.b.credit(challenger) == 0, "no half bond for the challenger"
    assert w.token.totalSupply() == supply - w.fee, "the fee is burned"
    assert all(w.tc.credit(w.b.ownerOf(m)) == 0 for m in w.mids)
    assert w.tc.challengeOf(target)[0] == "0x" + "00" * 20, "no challenge left open on it"
    w.books_hold()


def test_three_not_genuine_votes_slash_for_the_challenger(w):
    target = w.mids[0]
    challenger, jid = challenge(w, target)
    w.judge(jid, [NOT_GENUINE, NOT_GENUINE, NOT_GENUINE, GENUINE, None])
    assert w.status(target) == SLASHED
    assert w.b.credit(challenger) == MIN_BOND // 2
    w.books_hold()


def test_three_genuine_votes_clear_the_machine(w):
    target = w.mids[0]
    _, jid = challenge(w, target)
    w.judge(jid, [GENUINE, GENUINE, GENUINE, NOT_GENUINE, NOT_GENUINE])
    assert w.status(target) == ACTIVE and w.bond_of(target) == MIN_BOND
    w.books_hold()
