# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""NoxShieldPool: one transfer, one proof, one settle. Deposits, payouts,
fees and tips; every refusal; credits; the window of the root ring at exactly
8,191 and 8,192 later transfers; and a racing transfer refused as stale.
The stand-in verifier accepts only keccak256 of the 66 public words, so
every word the pool binds is tested to be bound."""

import os

import boa
import pytest
from eth_hash.auto import keccak

import shield_kit as K
import shield_record as sr
from conftest import load, nox_load

U = sr.UNIT


@pytest.fixture
def env():
    nox = load("token.vy", 0)
    pool, v = K.deploy(nox)
    boa.env.set_balance(boa.env.eoa, 10**24)
    return nox, pool


def me():
    return bytes.fromhex(boa.env.eoa[2:])


def bad(pool, rec, reason, **kw):
    with boa.reverts(reason):
        K.settle(pool, rec, **kw)


def test_deployment(env):
    nox, pool = env
    assert pool.TOKEN() == nox.address and pool.count() == 0
    assert pool.root(0) == K.EMPTY_ROOT and pool.EMPTY_ROOT() == K.EMPTY_ROOT


def test_deployment_refuses_other_verifier_code(env):
    nox, _ = env
    v = load("shield_verifier_stub.vy")
    with boa.reverts("verifier code"):
        nox_load(os.path.join(K.SRC, "NoxShieldPool.vy"), v.address, b"\x01" * 32, nox.address)


def test_the_empty_root_is_the_poseidon2_reference():
    """root_0 is a constant: NON-OS/STARKs' Poseidon2 empty tree at height 32."""
    import shield_poseidon as pos
    pos.check_vectors()
    nox = load("token.vy", 0)
    pool, _ = K.deploy(nox)
    assert pool.EMPTY_ROOT() == pos.to_word(pos.ZEROS[32]) == pool.root(0)
    assert pos.from_word(pool.EMPTY_ROOT()) == [13801854615941097936, 15181423310588834650,
                                                 6955463522302483544, 1844919903598424195]


def test_eth_deposit_transfer_withdrawal(env):
    _, pool = env
    K.settle(pool, K.record(pool, amount_in=7, to=me()), value=7 * U)
    rec = K.record(pool, fee=2, tip=1)
    payee = boa.env.generate_address("payee")
    K.settle(pool, rec, payee=payee)
    assert boa.env.get_balance(payee) == 3 * U and pool.spent(rec[sr.span("nf0")]) and pool.spent(rec[sr.span("nf1")])
    out = os.urandom(20)
    K.settle(pool, K.record(pool, amount_out=4, to=out))
    assert boa.env.get_balance("0x" + out.hex()) == 4 * U and pool.count() == 3
    assert boa.env.get_balance(pool.address) == 0


def test_token_deposit_and_withdrawal(env):
    nox, pool = env
    tok = bytes.fromhex(nox.address[2:])
    nox.mint(boa.env.eoa, 100 * U)
    nox.approve(pool.address, 100 * U)
    K.settle(pool, K.record(pool, amount_in=40, asset=tok, to=me()))
    assert nox.balanceOf(pool.address) == 40 * U
    out = os.urandom(20)
    K.settle(pool, K.record(pool, amount_out=15, asset=tok, to=out))
    assert nox.balanceOf("0x" + out.hex()) == 15 * U


def test_new_root_is_recorded_and_used(env):
    _, pool = env
    rec = K.record(pool)
    K.settle(pool, rec)
    assert pool.root(1) == rec[sr.span("new_root")]
    K.settle(pool, K.record(pool, root_index=1))
    K.settle(pool, K.record(pool, root_index=0))


def test_refusals(env):
    nox, pool = env
    r = K.record(pool)
    K.settle(pool, r)
    again = bytearray(K.record(pool))
    again[sr.span("nf0")] = r[sr.span("nf0")]
    bad(pool, bytes(again), "spent")
    twin = bytearray(K.record(pool))
    twin[sr.span("nf1")] = twin[sr.span("nf0")]
    bad(pool, bytes(twin), "spent")
    bad(pool, K.record(pool, insert_index=0), "stale")
    bad(pool, K.record(pool, root_index=2), "root window", proof_bytes=b"\0" * 32)
    bad(pool, K.record(pool, asset=b"\x02" * 20), "asset")
    bad(pool, K.record(pool, amount_in=1, to=b"\x03" * 20), "depositor", value=U)
    bad(pool, K.record(pool, amount_in=1, to=me()), "value", value=U - 1)
    bad(pool, K.record(pool, amount_out=1, to=me()), "value", value=1)
    good = K.record(pool)
    bad(pool, good, "proof", payee=boa.env.generate_address("other"), proof_bytes=K.proof(pool, good, boa.env.eoa))
    tampered = good[:-1] + bytes([good[-1] ^ 1])
    bad(pool, tampered, "proof", proof_bytes=K.proof(pool, good, boa.env.eoa))
    for name in ("new_root", "nf0", "fee", "counterparty"):
        t = bytearray(good)
        t[sr.span(name).stop - 1] ^= 1
        bad(pool, bytes(t), "proof", proof_bytes=K.proof(pool, good, boa.env.eoa))
    with boa.reverts("record shape"):
        pool.settle(good[:-1], K.proof(pool, good, boa.env.eoa), boa.env.eoa)
    assert pool.count() == 1


def test_a_racing_transfer_is_refused_as_stale(env):
    _, pool = env
    a, b = K.record(pool), K.record(pool)
    pa, pb = K.proof(pool, a, boa.env.eoa), K.proof(pool, b, boa.env.eoa)
    pool.settle(a, pa, boa.env.eoa)
    with boa.reverts("stale"):
        pool.settle(b, pb, boa.env.eoa)


@pytest.mark.parametrize("later,ok", [(8191, True), (8192, False)])
def test_root_window_boundary(env, later, ok):
    """root_i stays usable for exactly the next 8,191 transfers."""
    _, pool = env
    K.settle(pool, K.record(pool))
    boa.env.set_storage(pool.address, 1, 1 + later)  # count after `later` more transfers
    slot = int.from_bytes(keccak((0).to_bytes(32, "big") + ((1 + later) % 8192).to_bytes(32, "big")), "big")
    boa.env.set_storage(pool.address, slot, int.from_bytes(K.word(), "big"))
    rec = K.record(pool, root_index=1)
    if ok:
        K.settle(pool, rec)
    else:
        bad(pool, rec, "root window", proof_bytes=b"\0" * 32)


def test_refused_payout_is_credited_then_claimed(env):
    _, pool = env
    rejecter = boa.loads("""
# pragma version 0.4.3
accept: public(bool)
@external
def open():
    self.accept = True
@external
@payable
def __default__():
    assert self.accept
""")
    K.settle(pool, K.record(pool, amount_in=10, to=me()), value=10 * U)
    rec = K.record(pool, amount_out=4, to=bytes.fromhex(rejecter.address[2:]))
    K.settle(pool, rec)
    assert pool.spent(rec[sr.span("nf0")]) and pool.owed(rejecter.address, K.EMPTY) == 4 * U
    rejecter.open()
    pool.claim(rejecter.address, K.EMPTY)
    assert boa.env.get_balance(rejecter.address) == 4 * U
    with boa.reverts("nothing owed"):
        pool.claim(rejecter.address, K.EMPTY)


def test_a_credit_to_a_wallet_that_writes_on_receive_is_claimed(env):
    """The bounded payout cannot pay a wallet whose receive path writes
    storage, so the ETH is credited; the claim passes CLAIM_GAS and pays it
    (review S1)."""
    _, pool = env
    wallet = boa.loads("""
# pragma version 0.4.3
received: public(uint256)
@external
@payable
def __default__():
    self.received += msg.value
""")
    K.settle(pool, K.record(pool, amount_in=10, to=me()), value=10 * U)
    rec = K.record(pool, amount_out=4, to=bytes.fromhex(wallet.address[2:]))
    K.settle(pool, rec)
    assert pool.owed(wallet.address, K.EMPTY) == 4 * U and wallet.received() == 0
    pool.claim(wallet.address, K.EMPTY)
    assert wallet.received() == 4 * U and boa.env.get_balance(wallet.address) == 4 * U
    assert pool.owed(wallet.address, K.EMPTY) == 0


def test_a_claim_bounds_the_gas_of_the_recipient(env):
    """A recipient that needs more than CLAIM_GAS on receive is not paid:
    the claim reverts with "claim" and the credit stays for a later claim
    (review S1)."""
    _, pool = env
    hungry = boa.loads("""
# pragma version 0.4.3
slots: HashMap[uint256, uint256]
@external
@payable
def __default__():
    for i: uint256 in range(10):
        self.slots[i] = msg.value
""")
    K.settle(pool, K.record(pool, amount_in=10, to=me()), value=10 * U)
    K.settle(pool, K.record(pool, amount_out=4, to=bytes.fromhex(hungry.address[2:])))
    assert pool.owed(hungry.address, K.EMPTY) == 4 * U
    with boa.reverts("claim"):
        pool.claim(hungry.address, K.EMPTY)
    assert pool.owed(hungry.address, K.EMPTY) == 4 * U
    assert boa.env.get_balance(hungry.address) == 0
