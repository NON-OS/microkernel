# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""NoxShieldPool: deployment, the direct path (deposits, payouts, fees and
tips), the ERC-4337 path through the real EntryPoint v0.8.0, and what each
refuses. The stand-in verifier accepts only the batch digest itself, so
every byte the pool binds is tested to be bound."""

import boa
import pytest

import shield_kit as K
import shield_record as sr
from conftest import load

U = sr.UNIT


@pytest.fixture
def env():
    ep = K.entrypoint()
    nox = load("token.vy", 0)
    pool, v = K.deploy(ep, nox)
    boa.env.set_balance(boa.env.eoa, 10**21)
    bundler = boa.env.generate_address("bundler")
    boa.env.set_balance(bundler, 10**21)
    return ep, nox, pool, bundler


def settle(pool, recs, payee, value=0, proof=None, sender=None):
    p = K.proof(pool, recs, payee) if proof is None else proof
    if len(recs) == 1:
        pool.settle(recs[0], p, payee, value=value, sender=sender or boa.env.eoa)
    else:
        pool.settle_batch(b"".join(recs), p, payee, value=value, sender=sender or boa.env.eoa)


def test_deployment_stakes_and_seeds(env):
    ep, nox, pool, _ = env
    assert pool.reserve() == K.SEED and pool.TOKEN() == nox.address
    assert pool.known(K.EMPTY_ROOT) and pool.count() == 0
    info = ep.getDepositInfo(pool.address)
    assert info[1] and info[2] == K.STAKE and info[3] == 86400


def test_deployment_refuses_a_verifier_of_other_code(env):
    ep, nox, _, _ = env
    other = load("shield_verifier_stub.vy")
    boa.env.set_balance(boa.env.eoa, 10**20)
    with boa.reverts("verifier code"):
        boa.load(K.os.path.join(K.SRC, "NoxShieldPool.vy"), ep.address, other.address, b"\x01" * 32,
                 nox.address, K.STAKE, 86400, value=K.STAKE)


def test_eth_deposit_then_withdrawal(env):
    _, _, pool, _ = env
    me = boa.env.eoa
    dep = K.record(amount_in=7, to=bytes.fromhex(me[2:]))
    settle(pool, [dep], me, value=7 * U)
    assert pool.spent(dep[32:64]) and pool.count() == 1
    out = boa.env.generate_address("out")
    w = K.record(fee=2, tip=1, amount_out=5, to=bytes.fromhex(out[2:]))
    payee = boa.env.generate_address("payee")
    settle(pool, [w], payee)
    assert boa.env.get_balance(out) == 5 * U and boa.env.get_balance(payee) == 3 * U


def test_token_deposit_and_withdrawal(env):
    _, nox, pool, _ = env
    me = boa.env.eoa
    nox.mint(me, 100 * U)
    nox.approve(pool.address, 100 * U)
    settle(pool, [K.record(amount_in=40, asset=bytes.fromhex(nox.address[2:]), to=bytes.fromhex(me[2:]))], me)
    assert nox.balanceOf(pool.address) == 40 * U
    out = boa.env.generate_address("out")
    settle(pool, [K.record(amount_out=15, asset=bytes.fromhex(nox.address[2:]), to=bytes.fromhex(out[2:]))], me)
    assert nox.balanceOf(out) == 15 * U


def test_direct_refusals(env):
    _, _, pool, _ = env
    me = boa.env.eoa
    r = K.record()
    settle(pool, [r], me)
    with boa.reverts("spent"):
        settle(pool, [r], me)
    with boa.reverts("claimed"):
        r2 = K.record()
        settle(pool, [r2, r2], me)
    with boa.reverts("root"):
        settle(pool, [K.record(root=b"\x01" * 32)], me)
    with boa.reverts("asset"):
        settle(pool, [K.record(asset=b"\x02" * 20)], me)
    with boa.reverts("depositor"):
        settle(pool, [K.record(amount_in=1, to=b"\x03" * 20)], me, value=U)
    with boa.reverts("value"):
        settle(pool, [K.record(amount_in=1, to=bytes.fromhex(me[2:]))], me, value=U - 1)
    good = K.record()
    with boa.reverts("proof"):
        settle(pool, [good], me, proof=K.proof(pool, [good], boa.env.generate_address("other")))
    tampered = good[:-1] + bytes([good[-1] ^ 1])
    with boa.reverts("proof"):
        settle(pool, [tampered], me, proof=K.proof(pool, [good], me))


def test_bundler_path_pays_from_the_reserve(env):
    ep, _, pool, bundler = env
    recs = [K.record(fee=K.fee_for(3)) for _ in range(3)]
    payee = boa.env.generate_address("payee")
    before = pool.reserve()
    ep.handleOps([K.user_op(pool, recs, payee)], bundler, sender=bundler)
    assert all(pool.spent(r[32:64]) and pool.spent(r[64:96]) for r in recs)
    assert pool.count() == 3
    assert pool.reserve() > before, "fees above the prefund raise the reserve"


@pytest.mark.parametrize("what", ["floor", "gas word", "deposit", "fee", "nonce", "payee"])
def test_bundler_path_refusals(env, what):
    ep, _, pool, bundler = env
    payee = boa.env.generate_address("payee")
    fee = K.fee_for(1)
    rec = K.record(fee=fee, amount_in=1 if what == "deposit" else 0)
    if what == "fee":
        rec = K.record(fee=fee - 1)
    tamper = {
        "floor": None,
        "gas word": lambda op: op.__setitem__(5, op[5] + 1),
        "nonce": lambda op: op.__setitem__(1, op[1] + 1),
        "payee": lambda op: op.__setitem__(3, op[3][:48] + b"\x01" + op[3][49:]),
    }.get(what)
    cgl = K.EXEC_BASE + K.EXEC_PER - 1 if what == "floor" else None
    op = K.user_op(pool, [rec], payee, cgl=cgl, tamper=tamper)
    with boa.reverts():
        ep.handleOps([op], bundler, sender=bundler)
    assert not pool.spent(rec[32:64])


def test_one_note_in_two_operations_of_one_bundle(env):
    ep, _, pool, bundler = env
    payee = boa.env.generate_address("payee")
    a = K.record(fee=K.fee_for(1))
    b = bytearray(K.record(fee=K.fee_for(1)))
    b[64:96] = a[64:96]
    with boa.reverts():
        ep.handleOps([K.user_op(pool, [a], payee), K.user_op(pool, [bytes(b)], payee)], bundler, sender=bundler)
    assert not pool.spent(a[64:96])


def test_refused_payout_is_credited_then_claimed(env):
    ep, _, pool, bundler = env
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
    boa.env.set_balance(pool.address, boa.env.get_balance(pool.address) + 10 * U)
    rec = K.record(fee=K.fee_for(1), amount_out=4, to=bytes.fromhex(rejecter.address[2:]))
    ep.handleOps([K.user_op(pool, [rec], boa.env.generate_address("p"))], bundler, sender=bundler)
    assert pool.spent(rec[32:64]) and pool.owed(rejecter.address, K.EMPTY) == 4 * U
    rejecter.open()
    pool.claim(rejecter.address, K.EMPTY)
    assert boa.env.get_balance(rejecter.address) == 4 * U and pool.owed(rejecter.address, K.EMPTY) == 0
    with boa.reverts("nothing owed"):
        pool.claim(rejecter.address, K.EMPTY)


def test_callData_layout_cannot_hide_unproved_records(env):
    """execute() decodes by ABI offsets; an offset pointing past the proved
    records at others must be refused in validation."""
    ep, _, pool, bundler = env
    payee = boa.env.generate_address("payee")
    proved = K.record(fee=K.fee_for(1))
    thief = boa.env.generate_address("thief")
    boa.env.set_balance(pool.address, boa.env.get_balance(pool.address) + 10**20)
    unproved = K.record(amount_out=10**10, to=bytes.fromhex(thief[2:]))

    def smuggle(op):
        cd = bytearray(op[3])
        pad = b"\0" * ((-len(proved)) % 32)
        tail_at = len(cd) - 4
        cd += sr.RECORD.to_bytes(32, "big") + unproved + pad
        cd[4:36] = tail_at.to_bytes(32, "big")
        op[3] = bytes(cd)

    for tamper in (smuggle, lambda op: op.__setitem__(3, op[3] + b"\0" * 32)):
        with boa.reverts():
            ep.handleOps([K.user_op(pool, [proved], payee, tamper=tamper)], bundler, sender=bundler)
    assert boa.env.get_balance(thief) == 0 and not pool.spent(unproved[32:64])


@pytest.mark.parametrize("word", [1, 2, 3, 4, 5])
def test_non_canonical_field_words_are_refused(env, word):
    """A nullifier or commitment limb at or above the Goldilocks modulus has a
    second encoding of the same value; the pool refuses it."""
    _, _, pool, _ = env
    raw = bytearray(K.record())
    raw[32 * word + 24 : 32 * word + 32] = (2**64 - 2**32 + 1).to_bytes(8, "big")
    with boa.reverts("field word"):
        settle(pool, [bytes(raw)], boa.env.eoa)


def test_batch_and_single_paths_agree(env):
    _, _, pool, _ = env
    recs = [K.record() for _ in range(3)]
    settle(pool, recs, boa.env.eoa)
    one = K.record()
    settle(pool, [one], boa.env.eoa)
    assert pool.count() == 4 and all(pool.spent(r[32:64]) for r in recs + [one])
    with boa.reverts("record shape"):
        pool.settle(one[:-1], K.proof(pool, [one], boa.env.eoa), boa.env.eoa)
