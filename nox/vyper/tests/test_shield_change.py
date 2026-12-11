# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""The outgoing seal (shield_change.py): a sender, holding only its spending
secret, recovers every change note from settled records alone; a recipient,
holding its own keys and the opening of the payment, learns nothing about the
change it did not already have; and no seal key serves two proof attempts."""

import os

import shield_change as ch
import shield_kit as K
import shield_poseidon as pos
import shield_record as sr
from conftest import load

U = sr.UNIT


def secret():
    return [int.from_bytes(os.urandom(8), "big") % ch.P for _ in range(4)]


def make(pool, tree, sender, pk_to, values, asset=bytes(20), rho0=None, nfs=None):
    """An honest record from `sender` (a secret): its outputs, seal and new root."""
    nk, pk = ch.keys(sender)
    nf0, nf1 = nfs or (K.word(), K.word())
    cm0, cm1, cm2, seal = ch.outputs(nk, pk, pk_to, nf0, nf1, values, asset, rho0 or secret())
    return sr.encode({"insert_index": pool.count() if pool else 0, "root_index": pool.count() if pool else 0,
                      "new_root": tree.insert(cm0, cm1, cm2) if tree else K.word(), "nf0": nf0, "nf1": nf1,
                      "cm0": cm0, "cm1": cm1, "cm2": cm2, "fee": 0, "tip": 0, "amount_in": 0, "amount_out": 0,
                      "asset": asset, "counterparty": bytes(20), "notes": os.urandom(sr.PAYMENT) + seal})


def test_a_sender_recovers_its_change_from_settled_records_alone():
    nox = load("token.vy", 0)
    pool, _ = K.deploy(nox)
    tok = bytes.fromhex(nox.address[2:])
    alice, bob = secret(), secret()
    _, bob_pk = ch.keys(bob)
    tree, chain, made = pos.Tree(), [], []
    for k in range(6):
        values = [10 + k, 1000 * k + 7, 3 * k]
        sender = alice if k % 2 == 0 else secret()  # alice transfers among others'
        raw = make(pool, tree, sender, bob_pk, values, asset=tok if k % 3 == 0 else bytes(20))
        K.settle(pool, raw)
        chain.append(raw)
        if sender is alice:
            made.append(values)
    # A fresh wallet: alice secret and the records, nothing else.
    found = ch.scan(alice, chain)
    assert [(f["paid"], f["value"]) for f in found] == [(v[0], v[i]) for v in made for i in (1, 2)]
    leaves = pos.Tree()
    for raw in chain:
        leaves.insert(*(raw[sr.span(f"cm{j}")] for j in range(3)))
    for f in found:
        n, slot = divmod(f["position"], 4)
        assert chain[n][sr.span(f"cm{slot}")] == f["cm"]
        assert not pool.spent(f["nullifier"])
    assert leaves.root() == pool.root(pool.count())
    # Spending a recovered change note marks exactly the nullifier the wallet computed.
    spend = bytearray(K.record(pool))
    spend[sr.span("nf0")] = found[0]["nullifier"]
    K.settle(pool, bytes(spend))
    assert pool.spent(found[0]["nullifier"])


def test_the_recipient_learns_nothing_new_about_the_change():
    """Bob holds his keys, the payment opening and every byte of the record,
    and the holder tag of even the sender. No key he can derive opens the seal, and
    no blinding he can derive confirms any guess of the change value, while
    the derivation of the sender confirms the true one."""
    alice, bob = secret(), secret()
    a_nk, a_pk = ch.keys(alice)
    b_nk, b_pk = ch.keys(bob)
    rec = sr.decode(make(None, None, alice, b_pk, [500, 37, 2]))
    seal = rec["notes"][-ch.SEAL :]
    for o in (ch.ovk(b_nk), ch._hkdf(pos.to_word(b_pk), b"", b"NONOS shield ovk v1", 32), bytes(32)):
        key, rho1, _ = ch.change_secrets(o, rec["nf0"], rec["nf1"], rec["cm0"])
        assert ch.open_seal(key, seal) is None
        assert all(ch.commit(a_pk, v, 0, rho1) != rec["cm1"] for v in range(200))
    key, rho1, _ = ch.change_secrets(ch.ovk(a_nk), rec["nf0"], rec["nf1"], rec["cm0"])
    assert ch.open_seal(key, seal) == [500, 37, 2]
    assert [v for v in range(200) if ch.commit(a_pk, v, 0, rho1) == rec["cm1"]] == [37]
    assert ch.scan(bob, [sr.encode(rec)]) == []


def test_no_seal_key_serves_two_proof_attempts():
    """A transfer re-proved after a stale root spends the same inputs; its
    payment blinding is drawn afresh, so its seal key and change differ."""
    alice, bob = secret(), secret()
    _, b_pk = ch.keys(bob)
    nfs = (K.word(), K.word())
    first = sr.decode(make(None, None, alice, b_pk, [5, 6, 7], nfs=nfs))
    again = sr.decode(make(None, None, alice, b_pk, [5, 6, 8], nfs=nfs))
    o = ch.ovk(ch.keys(alice)[0])
    k1 = ch.change_secrets(o, first["nf0"], first["nf1"], first["cm0"])
    k2 = ch.change_secrets(o, again["nf0"], again["nf1"], again["cm0"])
    assert k1[0] != k2[0] and k1[1] != k2[1] and first["cm1"] != again["cm1"]


def test_a_changed_seal_does_not_open():
    alice, bob = secret(), secret()
    nk, _ = ch.keys(alice)
    rec = sr.decode(make(None, None, alice, ch.keys(bob)[1], [1, 2, 3]))
    key = ch.change_secrets(ch.ovk(nk), rec["nf0"], rec["nf1"], rec["cm0"])[0]
    seal = bytearray(rec["notes"][-ch.SEAL :])
    for i in (0, 23, 31, 47):
        bad = bytearray(seal)
        bad[i] ^= 1
        assert ch.open_seal(key, bytes(bad)) is None
    assert ch.open_seal(key, bytes(seal)) == [1, 2, 3]
