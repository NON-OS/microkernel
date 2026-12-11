# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""Shared set-up for the tests of the shielded pool: the real EntryPoint v0.8.0,
the stand-in verifier, the pool, records, proofs and UserOperations."""

import hashlib
import json
import os

import boa
from eth_hash.auto import keccak

import shield_record as sr
from conftest import HERE, load

EP_JSON = os.path.join(HERE, "vectors", "entrypoint", "EntryPoint-v0.8.0.json")
EP_SHA256 = "143e73b797efcaecc4c7530007ce247e2984fc8a8a8342a065bceea648290dc4"
SRC = os.path.join(HERE, "..", "src")
STAKE = 10**18
SEED = 5 * 10**18
EMPTY = "0x" + "00" * 20
EXEC_BASE, EXEC_PER = 200_000, 175_000
EMPTY_ROOT = bytes.fromhex("27ae5ba08d7291c96c8cbddcc148bf48a6d68c7974b94356f53754ef6171d757")


def entrypoint():
    art = json.load(open(EP_JSON))
    code = bytes.fromhex(art["bytecode"][2:])
    assert hashlib.sha256(code).hexdigest() == EP_SHA256, "EntryPoint bytecode changed"
    addr, _ = boa.env.deploy(bytecode=code)
    return boa.loads_abi(json.dumps(art["abi"]), name="EntryPoint").at(addr)


def deploy(ep, token, verifier=None):
    v = verifier or load("shield_verifier_stub.vy")
    boa.env.set_balance(boa.env.eoa, boa.env.get_balance(boa.env.eoa) + STAKE + SEED)
    pool = boa.load(os.path.join(SRC, "NoxShieldPool.vy"), ep.address, v.address,
                    keccak(boa.env.get_code(v.address)), token.address, STAKE, 86400, value=STAKE + SEED)
    return pool, v


def record(fee=0, tip=0, amount_in=0, amount_out=0, asset=bytes(20), to=bytes(20), root=EMPTY_ROOT):
    return sr.encode({"root": root, "nf0": os.urandom(32), "nf1": os.urandom(32),
                      "cm0": os.urandom(32), "cm1": os.urandom(32), "cm2": os.urandom(32),
                      "fee": fee, "tip": tip, "amount_in": amount_in, "amount_out": amount_out,
                      "asset": asset, "counterparty": to, "notes": os.urandom(sr.NOTES)})


def proof(pool, records, payee, gasbind=bytes(32)):
    return sr.batch_digest(records, boa.env.evm.patch.chain_id, bytes.fromhex(pool.address[2:]), gasbind,
                           bytes.fromhex(str(payee)[2:]))


def user_op(pool, records, payee, cgl=None, vgl=1_000_000, pvg=100_000, maxfee=10**9, tamper=None):
    n = len(records)
    cgl = EXEC_BASE + EXEC_PER * n if cgl is None else cgl
    agl = (vgl << 128 | cgl).to_bytes(32, "big")
    gfs = (10**8 << 128 | maxfee).to_bytes(32, "big")
    raw = b"".join(records)
    calldata = pool.execute.prepare_calldata(raw, payee)
    sig = proof(pool, records, payee, sr.gasbind(agl, pvg, gfs))
    op = [pool.address, int.from_bytes(records[0][32:64], "big") >> 64 << 64, b"", calldata, agl, pvg, gfs, b"", sig]
    if tamper:
        tamper(op)
    return tuple(op)


def fee_for(n, cgl=None, vgl=1_000_000, pvg=100_000, maxfee=10**9):
    """Units each of n records must carry so the batch covers its gas limits."""
    cgl = EXEC_BASE + EXEC_PER * n if cgl is None else cgl
    need = (vgl + cgl + pvg) * maxfee
    return -(-need // (sr.UNIT * n))


def new_tx():
    """Ethereum clears transient storage at the end of every transaction; the
    local EVM does not between top-level calls, so tests that step from one
    transaction to the next say so."""
    boa.env.evm.vm.state.clear_transient_storage()
