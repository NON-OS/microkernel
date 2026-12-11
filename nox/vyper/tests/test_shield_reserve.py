# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""The gas reserve keeps shielded value whole. A normal operation moves each
fee from shielded value into the reserve. In a pool misconfigured with a
floor too low to cover execution, the only way execution can fail, the
failed execution leaves nullifiers, tree and shielded ETH as they were, and
the reserve alone pays its gas, once."""

import os
import shutil

import boa
import pytest

import shield_kit as K
from conftest import load

U = 10**9


def shielded_eth(pool):
    return boa.env.get_balance(pool.address) - pool.reserve() - pool.owed(K.EMPTY, K.EMPTY)


@pytest.fixture
def env():
    ep = K.entrypoint()
    nox = load("token.vy", 0)
    bundler = boa.env.generate_address("bundler")
    boa.env.set_balance(bundler, 10**22)
    return ep, nox, bundler


def test_a_normal_operation_moves_the_fee_into_the_reserve(env):
    ep, nox, bundler = env
    pool, _ = K.deploy(ep, nox)
    boa.env.set_balance(pool.address, boa.env.get_balance(pool.address) + 10**21)
    fee = K.fee_for(1)
    rec = K.record(fee=fee)
    before = shielded_eth(pool)
    ep.handleOps([K.user_op(pool, [rec], boa.env.generate_address("payee"))], bundler, sender=bundler)
    assert pool.spent(rec[32:64]) and pool.count() == 1
    assert shielded_eth(pool) == before - fee * U


def test_a_failed_execution_costs_only_the_reserve(env, tmp_path):
    ep, nox, bundler = env
    src = tmp_path / "src"
    shutil.copytree(K.SRC, src)
    acct = src / "shield_account.vy"
    text = acct.read_text()
    assert "EXEC_BASE: constant(uint256) = 200000" in text
    acct.write_text(text.replace("EXEC_BASE: constant(uint256) = 200000", "EXEC_BASE: constant(uint256) = 1")
                        .replace("EXEC_PER: constant(uint256) = 175000", "EXEC_PER: constant(uint256) = 1"))
    v = load("shield_verifier_stub.vy")
    boa.env.set_balance(boa.env.eoa, boa.env.get_balance(boa.env.eoa) + 10**20)
    from eth_hash.auto import keccak
    pool = boa.load(str(src / "NoxShieldPool.vy"), ep.address, v.address, keccak(boa.env.get_code(v.address)),
                    nox.address, K.STAKE, 86400, value=K.STAKE + K.SEED)
    boa.env.set_balance(pool.address, boa.env.get_balance(pool.address) + 10**21)
    fee = K.fee_for(1, cgl=5_000)
    rec = K.record(fee=fee, amount_out=3, to=os.urandom(20))
    shielded, reserve, count = shielded_eth(pool), pool.reserve(), pool.count()
    ep.handleOps([K.user_op(pool, [rec], boa.env.generate_address("payee"), cgl=5_000)], bundler, sender=bundler)
    assert not pool.spent(rec[32:64]) and not pool.spent(rec[64:96]), "nullifiers as they were"
    assert pool.count() == count, "tree as it was"
    assert shielded_eth(pool) == shielded, "shielded ETH as it was"
    assert pool.reserve() < reserve, "the reserve paid"
    # The same operation again: its nonce is used, so the reserve cannot pay twice.
    K.new_tx()
    with boa.reverts():
        ep.handleOps([K.user_op(pool, [rec], boa.env.generate_address("payee"), cgl=5_000)], bundler, sender=bundler)
    # The notes stay spendable by the direct path.
    K.new_tx()
    pool.settle(rec, K.proof(pool, [rec], boa.env.eoa), boa.env.eoa)
    assert pool.spent(rec[32:64])
