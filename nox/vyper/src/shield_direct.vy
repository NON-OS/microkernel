# pragma version 0.4.3
# pragma evm-version cancun
# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""
@title The shielded pool direct path
@notice Any account settles a transfer it holds the proof of, and pays its
        own gas: `settle`, one record, is the primary path; `settle_batch`
        settles 1 to 32 records under one proof. Deposits are taken here
        only, from the sender, who must be each depositing record
        counterparty. Fees and tips go to `payee`. The two entries are
        separate because Vyper pays memory gas for an argument declared
        maximum: a single transfer must not pay for those of a batch.
"""

import shield_record as sr
import shield_batch as batch
import shield_config as config

uses: (batch, config)

interface Token:
    def transferFrom(sender: address, receiver: address, amount: uint256) -> bool: nonpayable

PROOF_ONE: constant(uint256) = 16384


@internal
def _deposit(w: bytes32[12]) -> uint256:
    """Takes the deposit of a record from the sender; returns the ETH it must send."""
    a_in: uint256 = convert(w[9], uint256) * sr.UNIT
    if a_in == 0:
        return 0
    assert convert(convert(w[11], uint256), address) == msg.sender, "depositor"
    if convert(w[8], uint256) == 0:
        return a_in
    assert extcall Token(config.TOKEN).transferFrom(msg.sender, self, a_in), "deposit"
    return 0


@external
@payable
@nonreentrant
def settle(record: Bytes[sr.RECORD], proof: Bytes[PROOF_ONE], payee: address):
    """One transfer, one proof, one transaction."""
    assert len(record) == sr.RECORD, "record shape"
    w: bytes32[12] = empty(bytes32[12])
    for k: uint256 in range(12):
        w[k] = extract32(record, 32 * k)
    paid: uint256 = batch.admit(w)
    assert msg.value == self._deposit(w), "value"
    d: bytes32 = sr.batch(sr.link(empty(bytes32), keccak256(record)), empty(bytes32), payee)
    assert staticcall batch.Verifier(config.VERIFIER).verify(proof, d), "proof"
    batch.apply_one(w, record)
    batch.close()
    if paid > 0:
        send(payee, paid * sr.UNIT)


@external
@payable
@nonreentrant
def settle_batch(records: Bytes[batch.RECORDS_MAX], proof: Bytes[batch.PROOF_MAX], payee: address):
    """1 to 32 transfers under one proof."""
    n: uint256 = sr.count(len(records))
    h: bytes32 = empty(bytes32)
    paid: uint256 = 0
    eth_in: uint256 = 0
    for i: uint256 in range(sr.NMAX):
        if i == n:
            break
        w: bytes32[12] = empty(bytes32[12])
        for k: uint256 in range(12):
            w[k] = extract32(records, i * sr.RECORD + 32 * k)
        paid += batch.admit(w)
        eth_in += self._deposit(w)
        h = sr.link(h, keccak256(slice(records, i * sr.RECORD, sr.RECORD)))
    assert msg.value == eth_in, "value"
    assert staticcall batch.Verifier(config.VERIFIER).verify(proof, sr.batch(h, empty(bytes32), payee)), "proof"
    for i: uint256 in range(sr.NMAX):
        if i == n:
            break
        w: bytes32[12] = empty(bytes32[12])
        for k: uint256 in range(12):
            w[k] = extract32(records, i * sr.RECORD + 32 * k)
        batch.apply_one(w, slice(records, i * sr.RECORD, sr.RECORD))
    batch.close()
    if paid > 0:
        send(payee, paid * sr.UNIT)
