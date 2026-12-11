# pragma version 0.4.3
# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""
@title NOX shielded pool
@notice Private transfers of ETH and the NOX token. One transfer is one
        record, one transparent proof and one transaction, sent by anyone
        who holds the proof, from any account: no relayer, operator or
        trusted setup (docs/security/private-transfers.md). No owner,
        pause, upgrade or setter; the verifier (pinned by code hash), the
        token and the root of the empty tree are fixed at deployment.
"""

import shield_record as sr
import shield_statement as st
import shield_ring as ring
import shield_spend as spend
import shield_payout as payout

initializes: ring
initializes: spend
initializes: payout

exports: (ring.count, ring.root, ring.EMPTY_ROOT, spend.spent, payout.owed)

interface Verifier:
    def verify(proof: Bytes[PROOF_MAX], pub: uint256[st.PUB]) -> bool: view

interface Token:
    def transferFrom(sender: address, receiver: address, amount: uint256) -> bool: nonpayable
    def transfer(receiver: address, amount: uint256) -> bool: nonpayable

event Transfer:
    index: indexed(uint256)
    record: bytes32

PROOF_MAX: constant(uint256) = 16384

VERIFIER: public(immutable(address))
TOKEN: public(immutable(address))


@deploy
def __init__(verifier: address, verifier_codehash: bytes32, token: address, empty_root: bytes32):
    assert verifier.codehash == verifier_codehash, "verifier code"
    sr.field_ok(empty_root)
    VERIFIER = verifier
    TOKEN = token
    ring.__init__(empty_root)


@external
@payable
@nonreentrant
def settle(record: Bytes[sr.RECORD], proof: Bytes[PROOF_MAX], payee: address):
    """Settles one transfer. A deposit is taken from the sender, who must be
    its counterparty; fee and tip go to `payee`; a payout goes to the
    counterparty, or is credited to it if refused."""
    assert len(record) == sr.RECORD, "record shape"
    w: bytes32[14] = empty(bytes32[14])
    for k: uint256 in range(14):
        w[k] = extract32(record, 32 * k)
    n: uint256 = sr.index_ok(w[sr.INSERT_INDEX])
    assert n == ring.count, "stale"
    r_mem: bytes32 = ring.root_at(sr.index_ok(w[sr.ROOT_INDEX]))
    r_old: bytes32 = ring.root_at(n)
    for k: uint256 in range(sr.NEW_ROOT, sr.CM2 + 1):
        sr.field_ok(w[k])
    fee: uint256 = sr.value_ok(w[sr.FEE])
    tip: uint256 = sr.value_ok(w[sr.TIP])
    a_in: uint256 = sr.value_ok(w[sr.AMOUNT_IN]) * sr.UNIT
    a_out: uint256 = sr.value_ok(w[sr.AMOUNT_OUT]) * sr.UNIT
    sr.one_way(a_in, a_out)
    asset: address = sr.address_ok(w[sr.ASSET])
    assert asset == empty(address) or asset == TOKEN, "asset"
    who: address = sr.address_ok(w[sr.COUNTERPARTY])
    if a_in > 0:
        assert who == msg.sender, "depositor"
    assert msg.value == (a_in if asset == empty(address) else 0), "value"
    spend.spend(w[sr.NF0])
    spend.spend(w[sr.NF1])
    c: bytes32 = keccak256(slice(record, sr.CIPHER, sr.NOTES))
    pub: uint256[st.PUB] = st.words(payee, r_old, r_mem, w, c)
    assert staticcall Verifier(VERIFIER).verify(proof, pub), "proof"
    ring.push(n, w[sr.NEW_ROOT])
    log Transfer(index=n, record=keccak256(record))
    if a_in > 0 and asset != empty(address):
        assert extcall Token(TOKEN).transferFrom(msg.sender, self, a_in), "deposit"
    payout.pay(asset, who, a_out)
    if fee + tip > 0:
        send(payee, (fee + tip) * sr.UNIT)


@external
@nonreentrant
def claim(to: address, asset: address):
    """Pays a credited payout to its recipient; anyone may call it."""
    amount: uint256 = payout.take(to, asset)
    if asset == empty(address):
        send(to, amount)
    else:
        assert extcall Token(asset).transfer(to, amount), "transfer"
