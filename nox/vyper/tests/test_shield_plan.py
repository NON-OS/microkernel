# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""tools/shield_plan.py, on the local EVM only: the plan deployment lands
at the predicted address with the planned code, the deployed pool carries
the configured verifier, token and empty root, and a configuration that
could not be what it claims is refused. Nothing is sent anywhere."""

import os
import sys

import boa
import pytest

import shield_kit as K
from conftest import HERE, load

sys.path.insert(0, os.path.join(HERE, "..", "tools"))
import shield_plan  # noqa: E402

def config(**kw):
    v = load("shield_verifier_stub.vy")
    nox = load("token.vy", 0)
    cfg = {"chain_id": 11155111, "deployer": "0x" + "ab" * 20, "nonce": 3, "verifier": v.address,
           "verifier_code": "0x" + boa.env.get_code(v.address).hex(), "token": nox.address}
    cfg.update(kw)
    return cfg


def test_plan_deploys_what_it_predicts():
    cfg = config()
    p = shield_plan.plan(cfg)
    tx = p["transactions"][0]
    assert tx["to"] is None and tx["value"] == 0 and len(p["transactions"]) == 1
    boa.env.evm.vm.state.set_nonce(bytes.fromhex(tx["from"][2:]), tx["nonce"])
    addr, _ = boa.env.deploy(sender=tx["from"], bytecode=bytes.fromhex(tx["data"][2:]))
    assert str(addr).lower() == p["pool"].lower()
    assert shield_plan.self_check(p, boa.env.get_code(addr))
    pool = load_at(addr)
    assert pool.VERIFIER() == cfg["verifier"] and pool.TOKEN() == cfg["token"]
    assert pool.EMPTY_ROOT() == K.EMPTY_ROOT and pool.count() == 0
    assert not shield_plan.self_check(p, boa.env.get_code(addr) + b"\0")
    # A pool with the verifier and the token swapped is not the planned one
    # (review S9): the words are read in the order vyper lays them out.
    code = boa.env.get_code(addr)
    rt = len(bytes.fromhex(p["runtime"][2:]))
    swapped = code[:rt] + code[rt + 32:rt + 64] + code[rt:rt + 32]
    assert not shield_plan.self_check(p, swapped)


def load_at(addr):
    return boa.load_partial(os.path.join(HERE, "..", "src", "NoxShieldPool.vy")).at(addr)


@pytest.mark.parametrize("bad,reason", [
    ({"verifier": "0x07"}, "20 bytes"),
    ({"verifier_code": "0x"}, "empty"),
    ({"token": "0x1234"}, "20 bytes"),
    ({"nonce": -1}, "nonce"),
])
def test_refused_configurations(bad, reason):
    with pytest.raises(shield_plan.PlanError, match=reason):
        shield_plan.plan(config(**bad))


def test_a_plan_for_other_verifier_code_is_refused_on_chain():
    """Built for code the address of the verifier does not hold, the deployment
    constructor refuses it."""
    cfg = config()
    other = load("token.vy", 0)
    cfg["verifier_code"] = "0x" + boa.env.get_code(other.address).hex()
    p = shield_plan.plan(cfg)
    tx = p["transactions"][0]
    boa.env.evm.vm.state.set_nonce(bytes.fromhex(tx["from"][2:]), tx["nonce"])
    _, computation = boa.env.deploy(sender=tx["from"], bytecode=bytes.fromhex(tx["data"][2:]))
    assert computation.is_error
