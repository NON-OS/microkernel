# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""tools/nox_seed.json on the local EVM only: the $NOX tools/devnet.py
copies onto a plain node is the mainnet token on its final implementation,
held to the same check the deploy plan holds the live token to, with the
supply and the balance of the holder the devnet pays from. No transaction
leaves the test EVM."""

import json
import os
import sys

import boa
from boa.util.abi import Address

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "tools"))
import deploy_plan  # noqa: E402
import devnet  # noqa: E402
import nox_seed  # noqa: E402


def seeded():
    with open(nox_seed.SEED) as f:
        held = json.load(f)
    for addr, acct in held["accounts"].items():
        boa.env.set_code(Address(addr), bytes.fromhex(acct["code"][2:]))
        for slot, value in acct["storage"].items():
            boa.env.evm.set_storage(Address(addr), int(slot, 16), int(value, 16))
    return held


def test_the_seed_is_mainnet_nox_at_the_fork_block():
    with boa.env.anchor():
        held = seeded()
        assert held["block"] == devnet.FORK_BLOCK
        assert held["proxy"] == devnet.NOX.lower()
        assert held["implementation"] == deploy_plan.FINAL_PIN["deployed"]["address"].lower()
        t = deploy_plan.token_ok(devnet.NOX)
        assert t.totalSupply() > devnet.BOND + devnet.PRICE + devnet.DEPOSIT


def test_the_holder_can_pay_what_the_devnet_moves():
    with boa.env.anchor():
        seeded()
        data = devnet.calldata("balanceOf(address)", devnet.PAIR)
        held = int.from_bytes(boa.env.raw_call(devnet.NOX, data=data).output, "big")
        assert held >= devnet.BOND + devnet.PRICE + devnet.DEPOSIT


def test_a_slot_outside_the_seed_is_left_zero():
    with boa.env.anchor():
        seeded()
        data = devnet.calldata("balanceOf(address)", devnet.BUYER)
        assert int.from_bytes(boa.env.raw_call(devnet.NOX, data=data).output, "big") == 0


def test_the_recorder_reads_only_a_node_on_this_host():
    assert nox_seed.on_this_host("http://localhost:8545")
    assert not nox_seed.on_this_host("https://localhost:8545")
    assert not nox_seed.on_this_host("http://rpc.example.invalid:8545")
    assert not nox_seed.on_this_host("not a url")
