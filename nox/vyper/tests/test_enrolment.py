# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""NoxEnrolment: a key is admitted only on a jury verdict that finds it
genuine, for good; the fee goes to the jurors who voted with the outcome,
its remainder and the fee of a failed jury are burned; a pending or
admitted key is not asked again; no request opens while too few machines
can be drawn; only the jury delivers a verdict. NoxMachineBond registers a
machine on an admitted key with no Merkle proof, and refuses it before."""

import os

import boa
import pytest

from bond_kit import MIN_BOND, POSTURE, Kit, leaf
from conftest import SRC, load, nox_load
from market import next_address

FEE = 10**18
EK, AX, AY, CERT = (bytes([b]) * 32 for b in (0x0e, 0x0a, 0x0b, 0xce))
GENUINE = 1


@pytest.fixture
def e(token):
    bond = load("enrol_bond_stub.vy", token.address)
    jury = load("jury_stub.vy")
    bond.pair(next_address(str(boa.env.eoa)))
    en = nox_load(os.path.join(SRC, "NoxEnrolment.vy"), bond.address, jury.address, FEE)
    assert en.address == bond.enrolment()
    return bond, jury, en


def ask(token, en, who):
    token.mint(who, FEE)
    with boa.env.prank(who):
        token.approve(en.address, FEE)
        return en.request(EK, AX, AY, CERT)


def test_a_genuine_verdict_admits_and_pays_the_winners(token, e):
    _, jury, en = e
    who, w1, w2 = (boa.env.generate_address(n) for n in ("candidate", "w1", "w2"))
    jid = ask(token, en, who)
    k = leaf(EK, AX, AY)
    assert en.requestOf(k).candidate == who and en.held() == FEE
    supply = token.totalSupply()
    jury.deliver(jid, GENUINE, False, [w1, w2])
    assert en.admitted(k)
    assert en.credit(w1) == en.credit(w2) == FEE // 2
    assert en.held() == 0 and token.totalSupply() == supply
    with pytest.raises(Exception, match="already admitted"):
        ask(token, en, who)


def test_a_refusal_admits_nothing_and_the_key_may_ask_again(token, e):
    _, jury, en = e
    who, w = boa.env.generate_address("candidate"), boa.env.generate_address("w")
    jid = ask(token, en, who)
    supply = token.totalSupply()
    jury.deliver(jid, 0, False, [w, w, w])
    assert not en.admitted(leaf(EK, AX, AY)) and en.credit(w) == 3 * (FEE // 3)
    assert token.totalSupply() == supply - FEE % 3
    ask(token, en, who)
    assert en.requestCount(leaf(EK, AX, AY)) == 2


def test_a_failed_jury_burns_the_fee(token, e):
    _, jury, en = e
    jid = ask(token, en, boa.env.generate_address("candidate"))
    supply = token.totalSupply()
    jury.deliver(jid, GENUINE, True, [])
    assert not en.admitted(leaf(EK, AX, AY))
    assert token.totalSupply() == supply - FEE and en.held() == 0


def test_a_pending_key_is_not_asked_again(token, e):
    _, _, en = e
    who = boa.env.generate_address("candidate")
    ask(token, en, who)
    with pytest.raises(Exception, match="pending"):
        ask(token, en, who)


def test_no_request_while_too_few_machines(token, e):
    bond, _, en = e
    bond.set_ready(False)
    with pytest.raises(Exception, match="too few machines"):
        ask(token, en, boa.env.generate_address("candidate"))


def test_only_the_jury_delivers(token, e):
    _, _, en = e
    jid = ask(token, en, boa.env.generate_address("candidate"))
    with pytest.raises(Exception, match="not jury"):
        en.onVerdict(jid, GENUINE, False, [])


def test_an_enrolment_the_bond_does_not_name_is_refused(token):
    bond = load("enrol_bond_stub.vy", token.address)
    with pytest.raises(Exception, match="not paired"):
        nox_load(os.path.join(SRC, "NoxEnrolment.vy"), bond.address, load("jury_stub.vy").address, FEE)


def test_the_bond_registers_on_an_admitted_key_only(token):
    stub = load("enrol_stub.vy")
    k = Kit(token, enrolment=stub.address)
    with pytest.raises(Exception, match="not enrolled"):
        register_without_proof(k, 0)
    stub.admit(leaf(k.eks[0], k.keys[0][1], k.keys[0][2]))
    assert register_without_proof(k, 0) == k.mid(0)


def register_without_proof(k, i):
    op = k.ops[i].public_key.to_checksum_address()
    k.token.mint(op, MIN_BOND)
    with boa.env.prank(op):
        k.token.approve(k.b.address, MIN_BOND)
    ref = boa.env.evm.patch.block_number - 1
    q, r, s = k.signed_quote(i, op, ref)
    with boa.env.prank(op):
        return k.b.register(k.registration(i, op, op, ref), POSTURE, q, r, s, [], MIN_BOND)
