# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""tools/verify_deployment.py and tools/deploy_commands.py, on the local EVM
only: the checks before a deployment pass on an untouched deployer and
refuse a spent nonce; the checks after pass on the sent plan, return the
pin of each contract and refuse a parameter the plan does not name; the
commands send each initcode at its own nonce, in order, and name no key."""

import json
import os
import sys

import boa
from boa.util.abi import Address
import pytest
from eth_utils import keccak

from conftest import load
from test_deploy_plan import CHECKS, config, send

sys.path.insert(0, os.path.join(os.path.dirname(__file__), "..", "tools"))
import deploy_commands  # noqa: E402
import deploy_plan  # noqa: E402
import verify_deployment  # noqa: E402


@pytest.fixture
def plan():
    return deploy_plan.plan(config(load("token.vy", 0)))


def test_before_passes_on_an_untouched_deployer(plan):
    out = verify_deployment.before(plan)
    assert out["deployer_nonce"] == plan["transactions"][0]["nonce"]
    assert out["addresses_empty"] == 13


def test_before_refuses_a_spent_nonce(plan):
    with boa.env.prank(plan["deployer"]):
        boa.env.deploy_code(bytecode=bytes.fromhex("600080f3"))
    with pytest.raises(SystemExit, match="deployer nonce is"):
        verify_deployment.before(plan)


def test_after_passes_on_the_sent_plan_and_pins_each_contract(plan):
    send(plan)
    out = verify_deployment.after(plan)
    assert out["self_check"] == CHECKS
    assert [p["contract"] for p in out["pins"]] == deploy_plan.ORDER
    for pin, tx in zip(out["pins"], plan["transactions"]):
        code = bytes(boa.env.evm.get_code(Address(tx["address"])))
        assert pin["deployed_runtime_keccak"] == "0x" + keccak(code).hex()
        assert pin["bytes"] == len(code) > 0


def test_after_refuses_a_parameter_other_than_the_plan(plan):
    send(plan)
    other = json.loads(json.dumps(plan))
    other["config"]["jury_fee"] = int(plan["config"]["jury_fee"]) + 1
    with pytest.raises(AssertionError, match="settlement jury fee"):
        verify_deployment.after(other)


def test_the_commands_send_each_initcode_at_its_nonce(plan, tmp_path):
    lines = deploy_commands.write(plan, str(tmp_path))
    assert len(lines) == 13
    sums = (tmp_path / "SHA3SUMS").read_text().split("\n")[:-1]
    for i, (line, tx, row) in enumerate(zip(lines, plan["transactions"], sums)):
        name = f"{i:02d}-{tx['contract']}.hex"
        assert f"--nonce {tx['nonce']} " in line and f"$(cat {name})" in line
        assert (tmp_path / name).read_text().strip() == tx["data"]
        assert row == keccak(bytes.fromhex(tx["data"][2:])).hex() + "  " + name
        assert "private" not in line and "--from " + plan["deployer"] in line
