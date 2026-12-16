# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""NoxTpmChallenge at its edges: the subject kind its jury is opened
with, a fee and a share of one wei, a not-genuine verdict on a machine
with no bond left, the audit window at both of its ends, and a credit
withdrawn whole, once, and never to the zero address."""

import os

import boa
import pytest
from eth_abi import encode
from eth_utils import keccak

from conftest import SRC, load, nox_load
from market import next_address
from mix_kit import audit as mix_audit
from test_tpm_audit import to_window

MID = b"\x4d" * 32
SUBJECT_TPM = 6


def world(token, fee):
    bond = load("tpm_bond_stub.vy", token.address)
    jury = load("jury_stub.vy")
    bond.pair(next_address(str(boa.env.eoa)))
    tc = nox_load(os.path.join(SRC, "NoxTpmChallenge.vy"), bond.address, jury.address, fee)
    bond.set_bond(MID, 7 * 10**18)
    bond.set_draw(1000, MID)
    return bond, jury, tc


def ask(token, tc, who, fee):
    token.mint(who, fee)
    with boa.env.prank(who):
        token.approve(tc.address, fee)
        return tc.challenge(MID)


def test_a_challenge_opens_its_jury_as_subject_kind_six(token):
    _, _, tc = world(token, 10**18)
    jid = ask(token, tc, boa.env.generate_address("challenger"), 10**18)
    subject = keccak(encode(["bytes32", "uint256"], [MID, 0]))
    assert jid == keccak(encode(["uint8", "bytes32"], [SUBJECT_TPM, subject]))


def test_a_fee_of_one_wei_is_pulled_and_its_share_paid(token):
    _, jury, tc = world(token, 1)
    jid = ask(token, tc, boa.env.generate_address("challenger"), 1)
    assert token.balanceOf(tc.address) == 1 and tc.held() == 1
    w = boa.env.generate_address("w")
    jury.deliver(jid, 1, False, [w])
    assert tc.credit(w) == 1 and tc.totalCredit() == 1 and tc.held() == 0


def test_a_not_genuine_verdict_on_a_machine_with_no_bond_slashes_nothing(token):
    bond, jury, tc = world(token, 10**18)
    jid = ask(token, tc, boa.env.generate_address("challenger"), 10**18)
    bond.set_bond(MID, 0)
    jury.deliver(jid, 0, False, [boa.env.generate_address("w%d" % i) for i in range(3)])
    logs = [x for x in jury.get_logs(include_child_logs=True) if type(x).__name__ == "NotGenuine"]
    assert [x.slashed for x in logs] == [0]
    assert bond.slashedTo(MID) == "0x" + "00" * 20


@pytest.mark.parametrize("offset", [0, 257])
def test_an_audit_at_either_end_past_its_window_is_refused(token, offset):
    _, _, tc = world(token, 10**18)
    to_window(offset)
    with pytest.raises(Exception, match="not the audit window"):
        mix_audit(tc)


def test_a_credit_is_withdrawn_whole_and_only_once(token):
    _, jury, tc = world(token, 10**18)
    jid = ask(token, tc, boa.env.generate_address("challenger"), 10**18)
    a, b = boa.env.generate_address("a"), boa.env.generate_address("b")
    jury.deliver(jid, 1, False, [a, b])
    share, total = tc.credit(a), tc.totalCredit()
    assert share != 0 and total == share + tc.credit(b)
    dst = boa.env.generate_address("dst")
    with boa.env.prank(a):
        with boa.reverts("zero address"):
            tc.withdrawCredit("0x" + "00" * 20)
        tc.withdrawCredit(dst)
        assert token.balanceOf(dst) == share
        assert tc.credit(a) == 0 and tc.totalCredit() == total - share
        with boa.reverts("nothing to withdraw"):
            tc.withdrawCredit(dst)
