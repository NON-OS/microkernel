# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""Shared set-up for the tests of the shielded pool: the pool with the stand-in
verifier, records, and the stand-in proofs it accepts."""

import os

import boa
from eth_hash.auto import keccak

import shield_record as sr
from conftest import HERE, load

SRC = os.path.join(HERE, "..", "src")
EMPTY = "0x" + "00" * 20
# A canonical Goldilocks word standing in for the Poseidon2 empty-tree root
# until NON-OS/STARKs publishes it.
EMPTY_ROOT = bytes(32)


def word():
    """A random canonical Goldilocks word: each 64-bit limb below p."""
    return b"".join((int.from_bytes(os.urandom(8), "big") % sr.P).to_bytes(8, "big") for _ in range(4))


def deploy(token, verifier=None, empty_root=EMPTY_ROOT):
    v = verifier or load("shield_verifier_stub.vy")
    pool = boa.load(os.path.join(SRC, "NoxShieldPool.vy"), v.address, keccak(boa.env.get_code(v.address)),
                    token.address, empty_root)
    return pool, v


def record(pool, fee=0, tip=0, amount_in=0, amount_out=0, asset=bytes(20), to=bytes(20), root_index=None,
           insert_index=None):
    n = pool.count() if insert_index is None else insert_index
    return sr.encode({"insert_index": n, "root_index": n if root_index is None else root_index,
                      "new_root": word(), "nf0": word(), "nf1": word(),
                      "cm0": word(), "cm1": word(), "cm2": word(),
                      "fee": fee, "tip": tip, "amount_in": amount_in, "amount_out": amount_out,
                      "asset": asset, "counterparty": to, "notes": os.urandom(sr.NOTES)})


def proof(pool, raw, payee, chain_id=None, r_old=None, r_mem=None):
    """The stand-in proof for `raw` settled by this pool now, fees to `payee`.
    The roots are read from the pool unless given."""
    rec = sr.decode(raw)
    r_old = pool.root(pool.count()) if r_old is None else r_old
    r_mem = pool.root(rec["root_index"]) if r_mem is None else r_mem
    words = sr.public_words(raw, chain_id or boa.env.evm.patch.chain_id, bytes.fromhex(pool.address[2:]),
                            bytes.fromhex(str(payee)[2:]), r_old, r_mem)
    return sr.stand_in_proof(words)


def settle(pool, raw, payee=None, value=0, sender=None, proof_bytes=None):
    payee = payee or boa.env.eoa
    p = proof(pool, raw, payee) if proof_bytes is None else proof_bytes
    pool.settle(raw, p, payee, value=value, sender=sender or boa.env.eoa)


def new_tx():
    """Ethereum clears transient storage at the end of every transaction; the
    local EVM does not between top-level calls, so tests that step from one
    transaction to the next say so."""
    boa.env.evm.vm.state.clear_transient_storage()
