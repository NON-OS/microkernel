# pragma version 0.4.3
# pragma evm-version cancun
# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""
@title NOX shielded pool
@notice Private transfers of ETH and the NOX token, settled in batches of
        1 to 32 records under one transparent proof
        (docs/security/private-transfers.md). Three paths, none needing a
        trusted party: `settle` from any account (deposits included), or the
        pool as its own ERC-4337 account through any public bundler
        (shield_account.vy). No owner, pause, upgrade or setter.
"""

import shield_record as sr
import shield_tree as tree
import shield_spend as spend
import shield_reserve as gas
import shield_config as config
import shield_batch as batch
import shield_account as account

initializes: tree
initializes: spend
initializes: gas
initializes: config
initializes: batch[tree := tree, spend := spend, gas := gas, config := config]
initializes: account[gas := gas, batch := batch, config := config]

exports: (
    tree.count, tree.known, spend.spent, gas.reserve, gas.owed,
    config.ENTRY, config.VERIFIER, config.TOKEN,
    account.validateUserOp, account.execute,
)

interface EntryPoint:
    def addStake(unstake_delay_sec: uint32): payable

interface Token:
    def transferFrom(sender: address, receiver: address, amount: uint256) -> bool: nonpayable
    def transfer(receiver: address, amount: uint256) -> bool: nonpayable


@deploy
@payable
def __init__(entry: address, verifier: address, verifier_codehash: bytes32, token: address, stake: uint256, unstake_delay: uint32):
    """Stakes `stake` with the EntryPoint for good (nothing here unlocks it) and seeds the reserve with the rest."""
    assert stake <= msg.value, "stake"
    config.__init__(entry, verifier, verifier_codehash, token)
    tree.__init__()
    gas.seed(msg.value - stake)
    extcall EntryPoint(entry).addStake(unstake_delay, value=stake)


@external
@payable
def __default__():
    """EntryPoint withdrawals and refunds only; nothing else sends ETH here."""
    config.only_entry()


@external
@payable
@nonreentrant
def settle(records: Bytes[batch.RECORDS_MAX], proof: Bytes[batch.PROOF_MAX], payee: address):
    """Any account settles a batch; deposits are taken from it, fees and tips go to `payee`."""
    n: uint256 = sr.count(len(records))
    h: bytes32 = empty(bytes32)
    paid: uint256 = 0
    eth_in: uint256 = 0
    for i: uint256 in range(sr.NMAX):
        if i == n:
            break
        w: bytes32[12] = batch.words(records, i * sr.RECORD)
        paid += batch.admit(w)
        a_in: uint256 = convert(w[9], uint256) * sr.UNIT
        if a_in > 0:
            assert convert(convert(w[11], uint256), address) == msg.sender, "depositor"
            if convert(w[8], uint256) == 0:
                eth_in += a_in
            else:
                assert extcall Token(config.TOKEN).transferFrom(msg.sender, self, a_in), "deposit"
        h = sr.link(h, keccak256(slice(records, i * sr.RECORD, sr.RECORD)))
    assert msg.value == eth_in, "value"
    assert staticcall batch.Verifier(config.VERIFIER).verify(proof, sr.batch(h, empty(bytes32), payee)), "proof"
    batch.apply(records, n)
    if paid > 0:
        send(payee, paid * sr.UNIT)


@external
@nonreentrant
def claim(to: address, asset: address):
    """Pays a credited payout to its recipient; anyone may call it."""
    amount: uint256 = gas.take(to, asset)
    if asset == empty(address):
        send(to, amount)
    else:
        assert extcall Token(asset).transfer(to, amount), "transfer"
