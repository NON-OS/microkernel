# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""tools/deploy_plan.py, on the local EVM only: the seven transactions of the plan, sent from the deployer at the planned nonces, deploy the set
on an existing token (here the test ERC-20, on mainnet $NOX) at the planned addresses with the pairing check of every constructor passing,
and the self-check confirms the code, the pairings and the parameters. A
nonce spent before the plan, or other code at a planned address, fails the
check. No transaction leaves the test EVM."""

import os
import sys

import boa
import pytest

from conftest import load

sys.path.insert(0, os.path.join(os.path.dirname(__file__), "..", "tools"))
import deploy_plan  # noqa: E402


def config(token):
    me = boa.env.generate_address("deployer")
    return {
        "deployer": str(me),
        "nonce": boa.env.evm.vm.state.get_nonce(bytes.fromhex(str(me)[2:])),
        "token": str(token.address),
        "treasury": str(boa.env.generate_address("treasury")),
        "team": str(boa.env.generate_address("team")),
        "enrol_roots": ["ab" * 32],
        "genesis_images": [{"pcr_select_hash": "01" * 32, "pcr_digest": "02" * 32,
                            "capsule_measurements": ["51" * 32, "52" * 32]}],
        "min_bond": 10**18, "bond_cap_start": 10**22, "bond_cap_ceiling": 10**24,
        "cap_start": 10**24, "cap_ceiling": 10**27, "jury_fee": 10**17,
        "registry_jury_fee": 10**17, "registry_stake": 10**18,
    }


def send(p):
    for tx in p["transactions"]:
        with boa.env.prank(p["deployer"]):
            addr, _ = boa.env.deploy_code(bytecode=bytes.fromhex(tx["data"][2:]))
        assert str(addr) == tx["address"]


def test_the_plan_deploys_and_checks_itself():
    c = config(load("token.vy", 0))
    p = deploy_plan.plan(c)
    assert [t["contract"] for t in p["transactions"]] == deploy_plan.ORDER
    assert p["genesis_releases"] == ["0x" + deploy_plan.genesis_release(c["genesis_images"][0]).hex()]
    send(p)
    assert len(deploy_plan.self_check(p)) == 23


def test_a_spent_nonce_or_other_code_fails_the_check():
    c = config(load("token.vy", 0))
    p = deploy_plan.plan(c)
    with boa.env.prank(c["deployer"]):
        load("token.vy", 0)  # the nonce of the deployer spent elsewhere first
    for tx in p["transactions"][:1]:
        with boa.env.prank(p["deployer"]):
            addr, _ = boa.env.deploy_code(bytecode=bytes.fromhex(tx["data"][2:]))
        assert str(addr) != tx["address"]
    with pytest.raises((AssertionError, Exception)):
        deploy_plan.self_check(p)


def test_the_plan_refuses_a_token_the_shield_cannot_hold():
    """$NOX must have 18 decimals and a supply below 2**61 * 10**9 base
    units: NOX Shield records values in units of 10**9, each below 2**61."""
    t = load("token.vy", 0)
    deploy_plan.token_ok(str(t.address))
    t.mint(str(boa.env.generate_address("holder")), deploy_plan.SUPPLY_BOUND)
    with pytest.raises(SystemExit):
        deploy_plan.token_ok(str(t.address))
