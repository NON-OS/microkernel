# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""NOX v2 (src/NoxToken.vy) and its snapshot claim (src/NoxClaim.vy), with
the root built by tools/snapshot_root.py. v2 is a plain ERC-20 whose whole
supply, the total supply of the old token at the snapshot block, is created
once to the claim contract, with no function beyond the standard three that
change state. Each snapshot holder claims its balance once, by proof, to
its own address; a second claim, another amount, or an address outside the
snapshot is refused. In fuzzed runs of claims and transfers, v2 supply
never changes, every v2 is in a balance, and paid plus held is the supply.
The snapshot tool refuses balances that do not sum to the supply or name an
address twice."""

import json
import os
import subprocess
import sys

import boa
import pytest
from hypothesis import settings, strategies as st
from hypothesis.stateful import RuleBasedStateMachine, invariant, rule

from conftest import SRC, runs
from market import next_address

sys.path.insert(0, os.path.join(os.path.dirname(__file__), "..", "tools"))
from snapshot_root import MAX_SUPPLY, snapshot  # noqa: E402

HOLDERS = [str(boa.env.generate_address(f"h{i}")) for i in range(5)]
BALANCES = {h: (i + 1) * 10**21 + i for i, h in enumerate(HOLDERS)}
SUPPLY = sum(BALANCES.values())


def pair():
    snap = snapshot({"block": 21_000_000, "total_supply": SUPPLY, "balances": BALANCES,
                     "contracts": {HOLDERS[1]: "AMM pair", HOLDERS[3]: "bridge"}})
    planned = next_address(str(boa.env.eoa), 1)
    v2 = boa.load(os.path.join(SRC, "NoxToken.vy"), "NOX", "NOX", 18, snap["supply"], planned)
    c = boa.load(os.path.join(SRC, "NoxClaim.vy"), v2.address, bytes.fromhex(snap["root"][2:]),
                 snap["block"])
    assert c.address == planned
    return v2, c, snap


def proof(snap, h):
    return [bytes.fromhex(p[2:]) for p in snap["claims"][h]["proof"]]


def test_v2_is_the_standard_three_and_nothing_else():
    abi = json.loads(subprocess.run(["vyper", "-f", "abi", os.path.join(SRC, "NoxToken.vy")],
                                    capture_output=True, text=True, check=True).stdout)
    changing = {f["name"] for f in abi if f.get("type") == "function"
                and f.get("stateMutability") == "nonpayable"}
    assert changing == {"transfer", "transferFrom", "approve"}
    v2, c, _ = pair()
    assert v2.totalSupply() == SUPPLY == v2.balanceOf(c.address)


def test_the_claim_must_hold_the_whole_supply():
    v2 = boa.load(os.path.join(SRC, "NoxToken.vy"), "NOX", "NOX", 18, SUPPLY,
                  boa.env.generate_address("elsewhere"))
    with boa.reverts("not the holder"):
        boa.load(os.path.join(SRC, "NoxClaim.vy"), v2.address, b"\x01" * 32, 1)


def test_each_holder_claims_its_balance_once_to_itself():
    v2, c, snap = pair()
    stranger = boa.env.generate_address("stranger")
    h = HOLDERS[2]
    with boa.reverts("not in snapshot"):
        c.claim(h, BALANCES[h] + 1, proof(snap, h))
    with boa.reverts("not in snapshot"):
        c.claim(stranger, BALANCES[h], proof(snap, h))
    with boa.env.prank(stranger):
        c.claim(h, BALANCES[h], proof(snap, h))  # anyone submits; the v2 goes to h
    assert v2.balanceOf(h) == BALANCES[h] and v2.balanceOf(stranger) == 0
    with boa.reverts("claimed"):
        c.claim(h, BALANCES[h], proof(snap, h))
    assert c.paid() == BALANCES[h]


def test_the_snapshot_must_sum_to_the_supply_and_name_each_holder_once():
    with pytest.raises(SystemExit):
        snapshot({"block": 1, "total_supply": SUPPLY + 1, "balances": BALANCES, "contracts": {}})
    twice = dict(BALANCES)
    twice[HOLDERS[0].lower()] = 5
    with pytest.raises(SystemExit):
        snapshot({"block": 1, "total_supply": SUPPLY + 5, "balances": twice, "contracts": {}})
    with pytest.raises(KeyError):
        snapshot({"block": 1, "total_supply": SUPPLY, "balances": BALANCES})
    with pytest.raises(SystemExit):
        snapshot({"block": 1, "total_supply": SUPPLY, "balances": BALANCES,
                  "contracts": {str(boa.env.generate_address("nobody")): "pair"}})
    big = {HOLDERS[0]: MAX_SUPPLY}
    with pytest.raises(SystemExit):
        snapshot({"block": 1, "total_supply": MAX_SUPPLY, "balances": big, "contracts": {}})
    edge = snapshot({"block": 1, "total_supply": MAX_SUPPLY - 1,
                     "balances": {HOLDERS[0]: MAX_SUPPLY - 1}, "contracts": {}})
    assert edge["supply"] == MAX_SUPPLY - 1


def test_every_contract_holder_is_listed_with_its_balance():
    _, _, snap = pair()
    assert [(x["address"], x["amount"]) for x in snap["contracts"]] == [
        (HOLDERS[3], BALANCES[HOLDERS[3]]), (HOLDERS[1], BALANCES[HOLDERS[1]])]
    assert [x["what"] for x in snap["contracts"]] == ["bridge", "AMM pair"]


def test_v2_refuses_a_supply_a_shielded_note_cannot_hold():
    with boa.reverts("supply too large"):
        boa.load(os.path.join(SRC, "NoxToken.vy"), "NOX", "NOX", 18, MAX_SUPPLY,
                 boa.env.generate_address("h"))
    v2 = boa.load(os.path.join(SRC, "NoxToken.vy"), "NOX", "NOX", 18, MAX_SUPPLY - 1,
                  boa.env.generate_address("h"))
    assert v2.MAX_SUPPLY() == MAX_SUPPLY


class Claims(RuleBasedStateMachine):
    def __init__(self):
        super().__init__()
        self.v2, self.c, self.snap = pair()

    @rule(i=st.integers(0, 4), bump=st.integers(0, 1))
    def claim(self, i, bump):
        h = HOLDERS[i]
        try:
            self.c.claim(h, BALANCES[h] + bump, proof(self.snap, h))
        except boa.BoaError:
            pass

    @rule(i=st.integers(0, 4), j=st.integers(0, 4), frac=st.integers(0, 100))
    def transfer(self, i, j, frac):
        amount = self.v2.balanceOf(HOLDERS[i]) * frac // 100
        with boa.env.prank(HOLDERS[i]):
            self.v2.transfer(HOLDERS[j], amount)

    @invariant()
    def supply_fixed_and_paid_once(self):
        v2, c = self.v2, self.c
        assert v2.totalSupply() == SUPPLY
        assert sum(v2.balanceOf(h) for h in HOLDERS) + v2.balanceOf(c.address) == SUPPLY
        assert c.paid() + v2.balanceOf(c.address) == SUPPLY
        assert c.paid() == sum(BALANCES[h] for h in HOLDERS if c.claimed(h))


TestClaims = Claims.TestCase
TestClaims.settings = settings(max_examples=runs(40), stateful_step_count=30, deadline=None)
