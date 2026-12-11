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
        pause, upgrade or setter; the verifier (pinned by code hash) and the
        token are fixed at deployment, the root of the empty tree in the source.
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

# Emitted once per settled transfer, with its insert index and the keccak256 of the record.
event Transfer:
    index: indexed(uint256)
    record: bytes32

PROOF_MAX: constant(uint256) = 16384
# The gas a claim of ETH passes to the recipient (review S1): above the
# payout, enough for a wallet that writes storage on receive, and under the
# bound of the privilege check.
CLAIM_GAS: constant(uint256) = 100000

VERIFIER: public(immutable(address))
TOKEN: public(immutable(address))


@deploy
def __init__(verifier: address, verifier_codehash: bytes32, token: address):
    assert verifier.codehash == verifier_codehash, "verifier code"
    VERIFIER = verifier
    TOKEN = token


@external
@payable
@nonreentrant
def settle(record: Bytes[sr.RECORD], proof: Bytes[PROOF_MAX], payee: address):
    """
    @notice Settles one transfer: checks the record and its proof, spends both
            nullifiers and records the new root. Takes a deposit from the
            sender, pays fee plus tip in ETH to `payee`, and pays the amount
            out to the counterparty, crediting it if the payment fails.
    @param record The 1,506-byte transfer record.
    @param proof The proof of the public words of the record.
    @param payee The recipient of fee and tip, bound into the public words.
    @dev Reverts if the record is not 1,506 bytes, an index, field word or
         value is out of range, the insert index is not `count`, the
         membership root is outside the root window, the record moves value
         both in and out, the asset is neither ETH nor TOKEN, a depositor is
         not the sender, `msg.value` differs from the ETH deposit, a
         nullifier is already spent, the verifier rejects the proof, the
         token deposit fails, or the fee and tip payment fails.
    """
    assert len(record) == sr.RECORD, "record shape"
    w: bytes32[14] = empty(bytes32[14])
    # The packed header (sr.OFFSET, sr.SIZE), unrolled: a loop over the
    # constant tables costs about 5,000 gas more.
    w[0] = convert(convert(extract32(record, 0), uint256) >> 224, bytes32)
    w[1] = convert(convert(extract32(record, 4), uint256) >> 224, bytes32)
    w[2] = extract32(record, 8)
    w[3] = extract32(record, 40)
    w[4] = extract32(record, 72)
    w[5] = extract32(record, 104)
    w[6] = extract32(record, 136)
    w[7] = extract32(record, 168)
    w[8] = convert(convert(extract32(record, 200), uint256) >> 192, bytes32)
    w[9] = convert(convert(extract32(record, 208), uint256) >> 192, bytes32)
    w[10] = convert(convert(extract32(record, 216), uint256) >> 96, bytes32)
    w[11] = convert(convert(extract32(record, 236), uint256) >> 192, bytes32)
    w[12] = convert(convert(extract32(record, 244), uint256) >> 192, bytes32)
    w[13] = convert(convert(extract32(record, 252), uint256) >> 96, bytes32)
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
    asset: address = sr.address_of(w[sr.ASSET])
    assert asset == empty(address) or asset == TOKEN, "asset"
    who: address = sr.address_of(w[sr.COUNTERPARTY])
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
    """
    @notice Pays `to` its whole credit in `asset` and clears it. Anyone may
            call it. ETH goes with CLAIM_GAS, not the 2,300 of the payout:
            a credit exists because `to` refused the bounded payout, so a
            claim bounded the same way could never pay it.
    @param to The credited recipient.
    @param asset The token address, or the zero address for ETH.
    @dev Reverts if nothing is owed, or the ETH call or token transfer
         fails. The credit is cleared before the call and the function
         holds the lock, so `to` cannot claim twice.
    """
    amount: uint256 = payout.take(to, asset)
    if asset == empty(address):
        ok: bool = raw_call(to, b"", value=amount, gas=CLAIM_GAS, revert_on_failure=False)
        assert ok, "claim"
    else:
        assert extcall Token(asset).transfer(to, amount), "transfer"
