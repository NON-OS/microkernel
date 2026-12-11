# pragma version 0.4.3
# pragma evm-version cancun
# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""
@title A shielded batch: admitted, proved and applied
@notice `admit` runs per record before the proof is accepted: the root must
        be known, both nullifiers fresh (and are claimed), every value in
        range, the asset ETH or the pool token, the record one-way.
        `verify` checks the proof against the batch digest. `apply` runs
        when the batch executes: nullifiers marked spent, subtrees inserted,
        payouts made, each record logged, and the root closed once.
"""

import shield_record as sr
import shield_tree as tree
import shield_spend as spend
import shield_reserve as gas
import shield_config as config

uses: (tree, spend, gas, config)

interface Verifier:
    def verify(proof: Bytes[PROOF_MAX], d: bytes32) -> bool: view

event Shielded:
    index: indexed(uint256)
    record: Bytes[sr.RECORD]

event Root:
    root: bytes32

PROOF_MAX: constant(uint256) = 90000
RECORDS_MAX: constant(uint256) = 1762 * 32


@internal
def admit(rec: bytes32[12]) -> uint256:
    """Checks the words of one record and claims its nullifiers; returns fee + tip in units."""
    assert tree.known[rec[0]], "root"
    spend.claim(rec[1])
    spend.claim(rec[2])
    fee: uint256 = sr.value_ok(convert(rec[6], uint256))
    tip: uint256 = sr.value_ok(convert(rec[7], uint256))
    asset: address = sr.address_ok(rec[8])
    assert asset == empty(address) or asset == config.TOKEN, "asset"
    sr.one_way(sr.value_ok(convert(rec[9], uint256)), sr.value_ok(convert(rec[10], uint256)))
    sr.address_ok(rec[11])
    return fee + tip


@internal
@view
def verify(proof: Bytes[PROOF_MAX], h: bytes32, gasbind: bytes32, payee: address):
    """The final-layer proof must accept the batch digest D."""
    assert staticcall Verifier(config.VERIFIER).verify(proof, sr.batch(h, gasbind, payee)), "proof"


@internal
@pure
def words(raw: Bytes[RECORDS_MAX], o: uint256) -> bytes32[12]:
    w: bytes32[12] = empty(bytes32[12])
    for k: uint256 in range(12):
        w[k] = extract32(raw, o + 32 * k)
    return w


@internal
def apply(records: Bytes[RECORDS_MAX], n: uint256):
    """Spends, inserts, pays and logs each record, then closes the root."""
    for i: uint256 in range(sr.NMAX):
        if i == n:
            break
        rec: bytes32[12] = self.words(records, i * sr.RECORD)
        spend.mark(rec[1])
        spend.mark(rec[2])
        tree.insert(rec[3], rec[4], rec[5])
        gas.pay(
            convert(convert(rec[8], uint256), address),
            convert(convert(rec[11], uint256), address),
            convert(rec[10], uint256) * sr.UNIT,
        )
        log Shielded(index=tree.count - 1, record=slice(records, i * sr.RECORD, sr.RECORD))
    log Root(root=tree.close())
