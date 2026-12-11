# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""NoxTpmChallenge.audit: once per epoch, in the 256 blocks after the first
block of the epoch, anyone opens a TPM challenge with no fee on the machine
the bond draws for the seed of that block; the caller is the challenger and
takes half the bond of a machine found not genuine. Outside the window, a
second time in the epoch, or with no draw weight, it is refused."""

import os

import boa
import pytest

from conftest import SRC, load, nox_load
from market import next_address

MID = b"\x4d" * 32
EPOCH = 7200


@pytest.fixture
def t(token):
    bond = load("tpm_bond_stub.vy", token.address)
    jury = load("jury_stub.vy")
    bond.pair(next_address(str(boa.env.eoa)))
    tc = nox_load(os.path.join(SRC, "NoxTpmChallenge.vy"), bond.address, jury.address, 10**18)
    bond.set_bond(MID, 7 * 10**18)
    bond.set_draw(1000, MID)
    return bond, jury, tc


def to_window(offset=1):
    n = boa.env.evm.patch.block_number
    boa.env.time_travel(blocks=(n // EPOCH + 1) * EPOCH + offset - n)


def test_an_audit_challenges_the_drawn_machine_for_free(token, t):
    bond, jury, tc = t
    to_window()
    auditor = boa.env.generate_address("auditor")
    with boa.env.prank(auditor):
        jid = tc.audit()
    c = tc.challengeOf(MID)
    assert c.challenger == auditor and c.fee == 0 and token.balanceOf(tc.address) == 0
    assert tc.audited(boa.env.evm.patch.block_number // EPOCH)
    jury.deliver(jid, 0, False, [boa.env.generate_address("w%d" % i) for i in range(3)])
    assert bond.slashedTo(MID) == auditor


def test_one_audit_per_epoch_and_only_in_its_window(t):
    _, jury, tc = t
    to_window(300)
    with pytest.raises(Exception, match="not the audit window"):
        tc.audit()
    to_window()
    jid = tc.audit()
    jury.deliver(jid, 1, False, [])
    with pytest.raises(Exception, match="audited"):
        tc.audit()
    to_window(256)
    tc.audit()


def test_no_audit_without_draw_weight(t):
    bond, _, tc = t
    bond.set_draw(0, MID)
    to_window()
    with pytest.raises(Exception, match="no draw weight"):
        tc.audit()
