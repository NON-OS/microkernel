# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""The gas tables of docs/security/private-transfers/proofs.md and
bundler-path.md, measured on NoxShieldPool. The final layer is not built
yet: a stand-in verifier burns each modelled row execution gas and the
proof is the modelled size in near-random bytes. Pool execution, calldata
and the EIP-7623 floor are measured. Every transfer withdraws ETH to an
address with no balance, the costliest case. Run with -s to print the
table."""

import os

import boa
import pytest
from eth_hash.auto import keccak

import shield_kit as K
from conftest import load

# Rate, proof bytes, verifier execution: the model of the final layer.
ROWS = [("2^-4", 78_000, 1_000_000), ("2^-8", 50_000, 540_000),
        ("2^-12", 42_000, 420_000), ("2^-16", 37_000, 350_000)]
# The batch size from which each row is under 600,000 per transfer with margin.
# At 2^-16, N = 3 measures within about 10,000 of 600,000 and is left out.
UNDER_600K = {"2^-4": 6, "2^-8": 4, "2^-12": 4, "2^-16": 4}
CAP = 500_000


def tx_gas(data, execution):
    """Intrinsic + calldata + execution, or the EIP-7623 floor if higher."""
    nz = sum(1 for b in data if b)
    z = len(data) - nz
    return max(21_000 + 16 * nz + 4 * z + execution, 21_000 + 10 * (z + 4 * nz))


def batch_gas(size, burn, n):
    nox = load("token.vy", 0)
    ep = K.entrypoint()
    pool, _ = K.deploy(ep, nox, verifier=load("shield_verifier_burn.vy", burn))
    boa.env.set_balance(pool.address, boa.env.get_balance(pool.address) + 10**22)
    boa.env.set_balance(boa.env.eoa, 10**22)
    recs = [K.record(fee=1, amount_out=10**6, to=os.urandom(20)) for _ in range(n)]
    payee = boa.env.generate_address("payee")
    proof = K.proof(pool, recs, payee) + os.urandom(size - 32)
    if n == 1 and size <= 16384:
        data = pool.settle.prepare_calldata(recs[0], proof, payee)
        pool.settle(recs[0], proof, payee)
    else:
        data = pool.settle_batch.prepare_calldata(b"".join(recs), proof, payee)
        pool.settle_batch(b"".join(recs), proof, payee)
    return tx_gas(data, pool._computation.get_gas_used())


def validation_gas(size, burn, n):
    nox = load("token.vy", 0)
    ep = K.entrypoint()
    pool, _ = K.deploy(ep, nox, verifier=load("shield_verifier_burn.vy", burn))
    recs = [K.record(fee=K.fee_for(n)) for _ in range(n)]
    payee = boa.env.generate_address("payee")
    op = list(K.user_op(pool, recs, payee))
    op[8] = op[8] + os.urandom(size - 32)
    with boa.env.prank(ep.address):
        pool.validateUserOp(tuple(op), b"\0" * 32, 0)
    return pool._computation.get_gas_used()


@pytest.mark.parametrize("row", ROWS, ids=[r[0] for r in ROWS])
def test_per_transfer_gas(row):
    name, size, burn = row
    per = {n: batch_gas(size, burn, n) // n for n in (1, 2, 3, 4, 6, 8, 32)}
    print(f"\n{name}: " + ", ".join(f"N={n} {g:,}" for n, g in per.items()))
    k = UNDER_600K[name]
    assert per[k] < 600_000, f"{name}: N={k} is {per[k]:,} per transfer"
    assert per[2] >= 600_000, f"{name}: N=2 under 600,000 contradicts the page"


@pytest.mark.parametrize("row", ROWS, ids=[r[0] for r in ROWS])
def test_validation_against_the_bundler_cap(row):
    """Every modelled row exceeds the 500,000 validation cap of ERC-7562; the share of the pool at N = 1 leaves the verifier at most about 330,000."""
    name, size, burn = row
    v1, v8 = validation_gas(size, burn, 1), validation_gas(size, burn, 8)
    print(f"\n{name}: validation N=1 {v1:,} (pool {v1 - burn:,}), N=8 {v8:,} (pool {v8 - burn:,})")
    assert v1 > CAP
    assert CAP - (v1 - burn) >= 300_000, "the pool's share leaves the verifier under 300,000 at N = 1"


def test_pool_execution_for_one_transfer():
    """The execution E of the pool for one transfer by settle, steady state,
    the the cost of stand-in verifier subtracted. Pinned so a change that
    raises it fails here (docs/security/private-transfers/proofs.md)."""
    nox = load("token.vy", 0)
    ep = K.entrypoint()
    pool, v = K.deploy(ep, nox)
    boa.env.set_balance(boa.env.eoa, 10**22)
    boa.env.set_balance(pool.address, 10**22)
    boa.env.set_storage(pool.address, 1, 0b101101001110100110101100101011)
    for i in range(30):
        slot = int.from_bytes(keccak((0).to_bytes(32, "big") + i.to_bytes(32, "big")), "big")
        boa.env.set_storage(pool.address, slot, i + 1)
    d = os.urandom(32)
    v.verify(d, d)
    stub = v._computation.get_gas_used()
    warm = K.record()
    pool.settle(warm, K.proof(pool, [warm], boa.env.eoa), boa.env.eoa)
    K.new_tx()
    for kw, cap in (({}, 120_000), ({"amount_out": 10**6, "to": os.urandom(20)}, 160_000)):
        rec = K.record(**kw)
        pool.settle(rec, K.proof(pool, [rec], boa.env.eoa), boa.env.eoa)
        e = pool._computation.get_gas_used() - stub
        print(f"\nE {kw and 'withdrawal' or 'transfer'}: {e:,}")
        assert e <= cap, f"E {e:,} over {cap:,}"
        K.new_tx()
