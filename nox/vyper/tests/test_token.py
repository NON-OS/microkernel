# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""NOX v2 (src/NoxToken.vy) and the one-way migrator (src/NoxMigrator.vy).
v2 is a plain ERC-20 whose whole supply is created once to the migrator,
with no function beyond the standard six. The migrator releases exactly
the old NOX that arrived, a fee included, and has no way to send old NOX
out. In fuzzed runs of exchanges by several holders under an old token
that charges a fee, the supply of v2 never changes, every v2 is in some
balance, and the v2 released never exceeds the old NOX locked. A refused
old transfer, as a paused or blacklisting old token would refuse it,
releases nothing and leaves v2 as it was."""

import json
import os
import subprocess

import boa
from hypothesis import settings, strategies as st
from hypothesis.stateful import RuleBasedStateMachine, invariant, rule

from conftest import SRC, load
from market import next_address

SUPPLY = 10**27
HOLDERS = [boa.env.generate_address(f"h{i}") for i in range(4)]


def pair(fee_divisor):
    old = load("token.vy", fee_divisor)
    eoa = str(boa.env.eoa)
    planned = next_address(eoa, 1)
    v2 = boa.load(os.path.join(SRC, "NoxToken.vy"), "NOX", "NOX", 18, SUPPLY, planned)
    mig = boa.load(os.path.join(SRC, "NoxMigrator.vy"), old.address, v2.address)
    assert mig.address == planned
    return old, v2, mig


def give(old, who, amount, spender):
    old.mint(who, amount)
    with boa.env.prank(who):
        old.approve(spender, amount)


def test_v2_is_the_standard_six_and_nothing_else():
    abi = json.loads(subprocess.run(["vyper", "-f", "abi", os.path.join(SRC, "NoxToken.vy")],
                                    capture_output=True, text=True, check=True).stdout)
    changing = {f["name"] for f in abi if f.get("type") == "function"
                and f.get("stateMutability") == "nonpayable"}
    assert changing == {"transfer", "transferFrom", "approve"}
    old, v2, mig = pair(0)
    assert v2.totalSupply() == SUPPLY == v2.balanceOf(mig.address)


def test_the_migrator_must_hold_the_whole_supply():
    old = load("token.vy", 0)
    v2 = boa.load(os.path.join(SRC, "NoxToken.vy"), "NOX", "NOX", 18, SUPPLY,
                  boa.env.generate_address("elsewhere"))
    with boa.reverts("not the holder"):
        boa.load(os.path.join(SRC, "NoxMigrator.vy"), old.address, v2.address)


def test_a_fee_is_not_released_and_a_refusal_releases_nothing():
    old, v2, mig = pair(100)  # the old token keeps 1% of every transfer
    give(old, HOLDERS[0], 1000, mig.address)
    with boa.env.prank(HOLDERS[0]):
        assert mig.exchange(1000) == 990
    assert v2.balanceOf(HOLDERS[0]) == 990 and old.balanceOf(mig.address) == 990
    with boa.env.prank(HOLDERS[1]), boa.reverts():
        mig.exchange(5)  # no approval: the old token refuses
    assert v2.balanceOf(mig.address) == SUPPLY - 990 and mig.released() == 990


class Migration(RuleBasedStateMachine):
    def __init__(self):
        super().__init__()
        self.old, self.v2, self.mig = pair(97)

    @rule(i=st.integers(0, 3), amount=st.integers(1, 10**24))
    def exchange(self, i, amount):
        give(self.old, HOLDERS[i], amount, self.mig.address)
        with boa.env.prank(HOLDERS[i]):
            try:
                self.mig.exchange(amount)
            except boa.BoaError:
                pass

    @rule(i=st.integers(0, 3), j=st.integers(0, 3), frac=st.integers(0, 100))
    def transfer(self, i, j, frac):
        amount = self.v2.balanceOf(HOLDERS[i]) * frac // 100
        with boa.env.prank(HOLDERS[i]):
            self.v2.transfer(HOLDERS[j], amount)

    @invariant()
    def supply_fixed_and_backed(self):
        v2, mig = self.v2, self.mig
        assert v2.totalSupply() == SUPPLY
        assert sum(v2.balanceOf(h) for h in HOLDERS) + v2.balanceOf(mig.address) == SUPPLY
        assert mig.released() == SUPPLY - v2.balanceOf(mig.address)
        assert mig.released() <= self.old.balanceOf(mig.address)


TestMigration = Migration.TestCase
TestMigration.settings = settings(max_examples=40, stateful_step_count=30, deadline=None)
