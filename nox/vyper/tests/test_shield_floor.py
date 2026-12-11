# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""The execution of a validated operation cannot fail: at a callGasLimit of
exactly the floor, 200,000 + 175,000 per record, the costliest batches the
pool can be given execute through the real EntryPoint, and one gas below is
refused. The costliest: a frontier that walks every level and a root that
reads all 30 nodes, ETH payouts that create accounts, and a token that burns
its whole gas bound and fails, so its payout is credited. The floor must stay
at least 10% above the costliest execution measured."""

import os

import boa
import pytest
from eth_hash.auto import keccak

import shield_kit as K
from conftest import load

TOP = 2**30


def seed(pool, n, frontier):
    """Sets the tree as if n subtrees were inserted: count at slot 1, branch at slot 0."""
    boa.env.set_storage(pool.address, 1, n)
    for i, node in enumerate(frontier):
        boa.env.set_storage(pool.address, int.from_bytes(keccak((0).to_bytes(32, "big") + i.to_bytes(32, "big")), "big"),
                            int.from_bytes(node, "big"))


def costly(n, kind, token, fee):
    recs = []
    for i in range(n):
        to = bytes.fromhex(boa.env.generate_address("to" + os.urandom(4).hex())[2:])
        asset = bytes.fromhex(token.address[2:]) if kind == "token" or (kind == "mixed" and i % 2) else bytes(20)
        recs.append(K.record(fee=fee, amount_out=10**6, asset=asset, to=to))
    return recs


@pytest.fixture(scope="module")
def env():
    ep = K.entrypoint()
    burner = load("shield_burner_token.vy")
    bundler = boa.env.generate_address("bundler")
    boa.env.set_balance(bundler, 10**22)
    return ep, burner, bundler


def fresh_pool(ep, burner, c0):
    pool, _ = K.deploy(ep, burner)
    boa.env.set_balance(pool.address, boa.env.get_balance(pool.address) + 10**24)
    front = [os.urandom(32) for _ in range(30)]
    seed(pool, c0, front)
    return pool


@pytest.mark.parametrize("n", [1, 2, 3, 8, 32])
def test_costliest_batches_execute_at_exactly_the_floor(env, n):
    ep, burner, bundler = env
    floor = K.EXEC_BASE + K.EXEC_PER * n
    worst = 0
    for kind in ("eth", "token", "mixed"):
        for c0 in (TOP - 1 - n, 2**29 - 1):
            pool = fresh_pool(ep, burner, c0)
            recs = costly(n, kind, burner, K.fee_for(n))
            with boa.env.prank(ep.address):
                with boa.env.anchor():
                    pool.execute(b"".join(recs), boa.env.generate_address("payee"))
                    worst = max(worst, pool._computation.get_gas_used())
            ep.handleOps([K.user_op(pool, recs, boa.env.generate_address("payee"), cgl=floor)], bundler, sender=bundler)
            assert all(pool.spent(r[32:64]) and pool.spent(r[64:96]) for r in recs), (kind, c0)
            assert pool.count() == c0 + n
    assert floor * 10 >= worst * 11, f"floor {floor} is not 10% above the costliest execution {worst}"


@pytest.mark.parametrize("n", [1, 8])
def test_one_gas_below_the_floor_is_refused(env, n):
    ep, burner, bundler = env
    pool = fresh_pool(ep, burner, 0)
    recs = costly(n, "eth", burner, K.fee_for(n))
    with boa.reverts():
        ep.handleOps([K.user_op(pool, recs, boa.env.generate_address("payee"), cgl=K.EXEC_BASE + K.EXEC_PER * n - 1)],
                     bundler, sender=bundler)
    assert not pool.spent(recs[0][32:64])


def test_seeded_frontier_closes_to_the_full_root(env):
    """The storage seeding above writes the frontier the pool reads."""
    ep, burner, bundler = env
    pool, _ = K.deploy(ep, burner)
    front = [os.urandom(32) for _ in range(30)]
    seed(pool, TOP - 1, front)
    rec = K.record()
    pool.settle(rec, K.proof(pool, [rec], boa.env.eoa), boa.env.eoa)
    node = keccak(keccak(rec[96:128] + rec[128:160]) + keccak(rec[160:192] + bytes(32)))
    for f in front:
        node = keccak(f + node)
    assert pool.known(node) and pool.count() == TOP
