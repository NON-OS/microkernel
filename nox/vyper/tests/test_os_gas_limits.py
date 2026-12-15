# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""The gas limits the OS signs with (userland/nonos_nox_config/src/gas.rs)
against the gas each call takes in docs/gas.md. A limit below what a call
uses reverts on chain with the fee spent, so each limit must cover the
call before its refund with a quarter to spare: real $NOX transfers cost
more than the test token of the table."""

import os
import re

import pytest

HERE = os.path.dirname(__file__)
GAS_RS = os.path.join(HERE, "..", "..", "..", "userland", "nonos_nox_config", "src", "gas.rs")
TABLE = os.path.join(HERE, "..", "docs", "gas.md")

LIMITS = [("BUY_GAS", "buy"), ("OPEN_GAS", "open"), ("TOPUP_GAS", "topUp"),
          ("CLOSE_GAS", "close")]


def limit(name):
    m = re.search(rf"pub const {name}: u64 = ([0-9_]+);", open(GAS_RS).read())
    assert m, name
    return int(m.group(1).replace("_", ""))


def peak(call):
    """Transaction gas plus refund: what the limit must cover before the
    refund is paid back."""
    row = re.search(rf"^\| NoxWorkSettlement \| `{call}` \| ([0-9,]+) \| ([0-9,]+) \| ([0-9,]+) \|$",
                    open(TABLE).read(), re.M)
    assert row, call
    _, refund, tx = (int(g.replace(",", "")) for g in row.groups())
    return tx + refund


@pytest.mark.parametrize("name,call", LIMITS)
def test_each_os_limit_covers_its_call_with_a_quarter_to_spare(name, call):
    assert limit(name) * 4 >= peak(call) * 5, (name, limit(name), peak(call))
