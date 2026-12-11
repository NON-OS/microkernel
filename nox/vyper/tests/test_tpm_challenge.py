# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""NoxTpmChallenge: a machine joins with no list; anyone may pay the fee to
have a jury, which excludes the machine, check its TPM. A not-genuine
verdict slashes the machine for the challenger; a genuine one clears it;
either way the jurors with the outcome share the fee and the remainder
burns; a failed jury burns the fee. One open challenge per machine, none
on a machine with no bond or while too few machines can be drawn, and
only the jury delivers a verdict. NoxMachineBond registers a machine with
no enrolment, and the TPM challenge it names may slash it."""

import os

import boa
import pytest

from bond_kit import MIN_BOND, Kit
from conftest import SRC, load, nox_load
from market import next_address

FEE = 10**18
MID = b"\x4d" * 32
GENUINE = 1


@pytest.fixture
def t(token):
    bond = load("tpm_bond_stub.vy", token.address)
    jury = load("jury_stub.vy")
    bond.pair(next_address(str(boa.env.eoa)))
    tc = nox_load(os.path.join(SRC, "NoxTpmChallenge.vy"), bond.address, jury.address, FEE)
    assert tc.address == bond.tpmChallenge()
    bond.set_bond(MID, 7 * FEE)
    return bond, jury, tc


def ask(token, tc, who, mid=MID):
    token.mint(who, FEE)
    with boa.env.prank(who):
        token.approve(tc.address, FEE)
        return tc.challenge(mid)


def test_a_fake_machine_is_slashed_for_the_challenger(token, t):
    bond, jury, tc = t
    who, w1, w2, w3 = (boa.env.generate_address(n) for n in ("challenger", "w1", "w2", "w3"))
    jid = ask(token, tc, who)
    assert jury.excluded(jid, 0) == MID and tc.held() == FEE
    jury.deliver(jid, 0, False, [w1, w2, w3])
    assert bond.slashedTo(MID) == who and bond.bonds(MID) == 0
    assert tc.credit(w1) == tc.credit(w2) == tc.credit(w3) == FEE // 3 and tc.held() == 0


def test_fewer_than_three_not_genuine_votes_slash_nothing(token, t):
    """A panel without GENUINE whose not-genuine jurors are fewer than three
    decided nothing (review T12): the fee is burned, the bond stays."""
    bond, jury, tc = t
    w1, w2 = boa.env.generate_address("w1"), boa.env.generate_address("w2")
    for winners in ([w1, w2], [w1], []):
        jid = ask(token, tc, boa.env.generate_address("challenger"))
        supply = token.totalSupply()
        jury.deliver(jid, 0, False, winners)
        assert bond.bonds(MID) == 7 * FEE and token.totalSupply() == supply - FEE
        assert tc.credit(w1) == tc.credit(w2) == 0 and tc.held() == 0


def test_a_genuine_machine_is_cleared_and_may_be_asked_again(token, t):
    bond, jury, tc = t
    who, w = boa.env.generate_address("challenger"), boa.env.generate_address("w")
    jid = ask(token, tc, who)
    supply = token.totalSupply()
    jury.deliver(jid, GENUINE, False, [w, w, w])
    assert bond.bonds(MID) == 7 * FEE and tc.credit(w) == 3 * (FEE // 3)
    assert token.totalSupply() == supply - FEE % 3
    ask(token, tc, who)
    assert tc.challengeCount(MID) == 2


def test_a_failed_jury_burns_the_fee(token, t):
    bond, jury, tc = t
    jid = ask(token, tc, boa.env.generate_address("challenger"))
    supply = token.totalSupply()
    jury.deliver(jid, 0, True, [])
    assert bond.bonds(MID) == 7 * FEE and token.totalSupply() == supply - FEE


def test_one_open_challenge_per_machine(token, t):
    _, _, tc = t
    ask(token, tc, boa.env.generate_address("a"))
    with pytest.raises(Exception, match="pending"):
        ask(token, tc, boa.env.generate_address("b"))


def test_no_challenge_without_bond_or_jury(token, t):
    bond, _, tc = t
    with pytest.raises(Exception, match="no bond"):
        ask(token, tc, boa.env.generate_address("a"), b"\x01" * 32)
    bond.set_ready(False)
    with pytest.raises(Exception, match="too few machines"):
        ask(token, tc, boa.env.generate_address("a"))


def test_only_the_jury_delivers(token, t):
    _, _, tc = t
    jid = ask(token, tc, boa.env.generate_address("challenger"))
    with pytest.raises(Exception, match="not jury"):
        tc.onVerdict(jid, 0, False, [])


def test_a_challenge_the_bond_does_not_name_is_refused(token):
    bond = load("tpm_bond_stub.vy", token.address)
    with pytest.raises(Exception, match="not paired"):
        nox_load(os.path.join(SRC, "NoxTpmChallenge.vy"), bond.address, load("jury_stub.vy").address, FEE)


def test_the_bond_admits_with_no_list_and_its_challenge_slashes(token):
    challenge = boa.env.generate_address("tpm challenge")
    k = Kit(token, tpm_challenge=challenge)
    mid = k.register(0)
    stranger = boa.env.generate_address("stranger")
    with boa.env.prank(stranger), boa.reverts("not slasher"):
        k.b.slashFor(mid, stranger)
    with boa.env.prank(challenge):
        assert k.b.slashFor(mid, stranger) == MIN_BOND
    assert k.b.credit(stranger) == MIN_BOND // 2
