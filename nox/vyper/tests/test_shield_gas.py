# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""The gas of one private transfer on NoxShieldPool
(docs/security/private-transfers/proofs.md). The execution of the pool E is
pinned in total and by part, in steady state: the ring slot already written,
a stand-in verifier that accepts anything, its own cost subtracted. Each part
is measured by compiling the pool without it. The whole transaction, by the
EIP-7623 formula, is measured for a range of proof sizes and verifier costs
with a stand-in that burns the modelled execution. Run with -s to print."""

import os
import shutil
import tempfile

import boa
import pytest
from eth_hash.auto import keccak

import shield_kit as K
from conftest import load, nox_load
from gas_fresh import fresh

ANY = """
# pragma version 0.4.3
@external
@view
def verify(proof: Bytes[16384], pub: uint256[66]) -> bool:
    return True
"""
C0 = 100_000
# part name -> (patches that remove it, cap in gas)
PARTS = {
    "nullifier writes": ([("shield_spend.vy", "    self.spent[nf] = True", "    pass")], 41_000),
    "root ring write and count": ([("shield_ring.vy", "    self.ring[(n + 1) % RING] = new_root\n    self.count = n + 1",
                                    "    pass")], 9_000),
    "public words": ([("NoxShieldPool.vy", "    pub: uint256[st.PUB] = st.words(payee, r_old, r_mem, w, c)",
                       "    pub: uint256[st.PUB] = empty(uint256[st.PUB])")], 15_000),
    "verifier call": ([("NoxShieldPool.vy", '    assert staticcall Verifier(VERIFIER).verify(proof, pub), "proof"',
                        "    pass")], 10_000),
    "event": ([("NoxShieldPool.vy", "    log Transfer(index=n, record=keccak256(record))\n", "")], 2_000),
}
E_TRANSFER, E_WITHDRAWAL = 90_000, 125_000


def build(patches):
    d = tempfile.mkdtemp()
    shutil.copytree(K.SRC, os.path.join(d, "src"))
    for f, a, b in patches:
        p = os.path.join(d, "src", f)
        s = open(p).read()
        assert a in s, (f, a)
        open(p, "w").write(s.replace(a, b))
    return os.path.join(d, "src", "NoxShieldPool.vy")


def steady_execution(path, verifier, withdraw=False):
    nox = load("token.vy", 0)
    pool = nox_load(path, verifier.address, keccak(boa.env.get_code(verifier.address)), nox.address)
    boa.env.set_balance(boa.env.eoa, 10**24)
    boa.env.set_balance(pool.address, 10**24)
    boa.env.set_storage(pool.address, 1, C0)
    for k in (C0, C0 + 1, C0 - 5):
        slot = int.from_bytes(keccak((0).to_bytes(32, "big") + (k % 8192).to_bytes(32, "big")), "big")
        boa.env.set_storage(pool.address, slot, int.from_bytes(K.word(), "big"))
    kw = {"amount_out": 10**6, "to": os.urandom(20)} if withdraw else {}
    fresh()
    K.settle(pool, K.record(pool, root_index=C0 - 5, **kw))
    return pool._computation.get_gas_used()


@pytest.mark.ignore_isolation
def test_pool_execution_in_total_and_by_part():
    v = boa.loads(ANY)
    fresh()
    v.verify(b"\0" * 32, [0] * 66)
    stand_in = v._computation.get_gas_used()
    full = steady_execution(build([]), v)
    e = full - stand_in
    w = steady_execution(build([]), v, withdraw=True) - stand_in
    print(f"\nE transfer {e:,}, withdrawal to a new account {w:,}")
    assert e <= E_TRANSFER and w <= E_WITHDRAWAL
    for name, (patches, cap) in PARTS.items():
        part = full - steady_execution(build(patches), v)
        print(f"  {name:28s} {part:>7,}")
        assert 0 < part <= cap, f"{name}: {part:,} over {cap:,}"


def tx_gas(data, execution):
    nz = sum(1 for b in data if b)
    z = len(data) - nz
    return max(21_000 + 16 * nz + 4 * z + execution, 21_000 + 10 * (z + 4 * nz))


@pytest.mark.parametrize("size", [8192, 12288, 16384])
@pytest.mark.parametrize("burn", [250_000, 350_000, 450_000])
@pytest.mark.ignore_isolation
def test_whole_transaction(size, burn):
    """One transfer as a whole transaction, by proof size and verifier cost."""
    nox = load("token.vy", 0)
    pool, _ = K.deploy(nox, verifier=load("shield_verifier_burn.vy", burn))
    boa.env.set_balance(boa.env.eoa, 10**24)
    K.settle(pool, K.record(pool))
    K.new_tx()
    rec = K.record(pool)
    proof = K.proof(pool, rec, boa.env.eoa) + os.urandom(size - 32)
    data = pool.settle.prepare_calldata(rec, proof, boa.env.eoa)
    fresh()
    pool.settle(rec, proof, boa.env.eoa)
    total = tx_gas(data, pool._computation.get_gas_used())
    print(f"\nproof {size:,} B, verifier {burn:,}: {total:,}")
    if size == 8192 and burn == 250_000:
        assert total < 600_000, "the single-transfer budget is reachable at 8 KB and 250k"
    if size == 16384 and burn == 450_000:
        assert total > 600_000, "a 16 KB proof at 450k is over the budget"
