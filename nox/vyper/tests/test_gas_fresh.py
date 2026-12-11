# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""The measurement rule of every gas figure (review G1): a call measured
right after the deploys and writes it uses reads low, as titanoboa
keeps their accounts and slots warm; after gas_fresh.fresh() the same call measured twice gives
the same gas."""

import boa
import pytest

from conftest import load
from gas_fresh import cold, fresh

READER = """
# pragma version 0.4.3
interface T:
    def balanceOf(who: address) -> uint256: view

@external
@view
def read(t: address, who: address) -> uint256:
    return staticcall T(t).balanceOf(who)
"""


def measure(r, token, who):
    r.read(token.address, who)
    return r._computation.get_gas_used()


@pytest.mark.ignore_isolation
def test_a_call_after_its_deploys_reads_low_and_fresh_counters_repeat():
    token = load("token.vy", 0)
    who = boa.env.generate_address("holder")
    token.mint(who, 10**18)
    r = boa.loads(READER)
    warm = measure(r, token, who)
    fresh()
    first = measure(r, token, who)
    fresh()
    second = measure(r, token, who)
    assert first == second, "the same call with fresh counters costs the same"
    # The balance slot written by mint stayed warm: 2,100 cold, 100 warm.
    assert first - warm >= 2000, "the slots of the deploy and mint were warm"


def test_cold_counters_repeat_and_keep_the_checkpoints():
    token = load("token.vy", 0)
    who = boa.env.generate_address("holder")
    token.mint(who, 10**18)
    r = boa.loads(READER)
    warm = measure(r, token, who)
    with cold():
        first = measure(r, token, who)
    with cold():
        second = measure(r, token, who)
    assert first == second and first - warm >= 2000


def test_the_access_journal_cold_swaps_is_where_py_evm_keeps_it():
    """cold() swaps a private py-evm field; a py-evm that moved it fails
    here, by name, before any figure is measured warm."""
    db = boa.env.evm.vm.state._account_db
    assert hasattr(db, "_journal_accessed_state"), "py-evm access journal moved"
