# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""NoxChunkEscrow at its edges: an order of one wei is funded, and a
delivered order is released only after its dispute window has fully
passed, never at its last second."""

import boa

import escrow_kit as ek
from test_escrow import balance_sheet, delivered, funded, terms, w  # noqa: F401  (fixture w)


def test_an_order_of_one_wei_is_funded(w):
    t, oid = funded(w, terms(w, amount=1))
    assert w.e.orderOf(oid)[1] == 1 and w.e.held() == 1
    assert balance_sheet(w)


def test_release_is_refused_at_the_last_second_of_the_window(w):
    t, oid = delivered(w)
    delivered_at = w.e.orderOf(oid)[4]
    boa.env.time_travel(seconds=delivered_at + ek.DISPUTE_WINDOW - boa.env.evm.patch.timestamp)
    with boa.reverts("too early"):
        w.e.release(t)
    boa.env.time_travel(seconds=1)
    w.e.release(t)
    assert w.e.orderOf(oid)[0] == 4 and balance_sheet(w)
