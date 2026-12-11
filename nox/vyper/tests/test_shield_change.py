# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""The outgoing seal (shield_change.py): a sender, holding only its spending
secret, recovers every change note from settled records alone; a recipient,
holding its own keys and the opening of the payment, learns nothing about the
change it did not already have; and a seal key repeats only with its plaintext."""

import os

import shield_change as ch
import shield_kit as K
import shield_poseidon as pos
import shield_record as sr
from conftest import load

U = sr.UNIT


def secret():
    return [int.from_bytes(os.urandom(8), "big") % ch.P for _ in range(4)]


def make(pool, tree, sender, pk_to, values, asset=bytes(20), rho0=None, nfs=None, **public):
    """An honest record from `sender` (a secret): its outputs, new root and seal."""
    nk, pk = ch.keys(sender)
    nf0, nf1 = nfs or (K.word(), K.word())
    cm0, cm1, cm2 = ch.outputs(nk, pk, pk_to, nf0, nf1, values, asset, rho0 or secret())
    n = pool.count() if pool else 0
    rec = {"insert_index": n, "root_index": n, "new_root": tree.insert(cm0, cm1, cm2) if tree else K.word(),
           "nf0": nf0, "nf1": nf1, "cm0": cm0, "cm1": cm1, "cm2": cm2, "fee": 0, "tip": 0, "amount_in": 0,
           "amount_out": 0, "asset": asset, "counterparty": bytes(20), "notes": bytes(sr.NOTES), **public}
    header = sr.encode(rec)[: sr.HEADER]
    return header + os.urandom(sr.PAYMENT) + ch.sealed(nk, header, values)


def key_of(sk, raw):
    return ch.seal_key(ch.ovk(ch.keys(sk)[0]), raw[: sr.HEADER])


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
        assert ch.open_seal(ch.seal_key(o, sr.encode(rec)[: sr.HEADER]), seal) is None
        rho1, _ = ch.blindings(o, rec["nf0"], rec["nf1"], rec["cm0"])
        assert all(ch.commit(a_pk, v, bytes(20), rho1) != rec["cm1"] for v in range(200))
    assert ch.open_seal(key_of(alice, sr.encode(rec)), seal) == [500, 37, 2]
    rho1, _ = ch.blindings(ch.ovk(a_nk), rec["nf0"], rec["nf1"], rec["cm0"])
    assert [v for v in range(200) if ch.commit(a_pk, v, bytes(20), rho1) == rec["cm1"]] == [37]
    assert ch.scan(bob, [sr.encode(rec)]) == []


def test_a_seal_key_repeats_only_with_its_plaintext():
    """The key is taken over the whole header, which binds every output. Two
    records spending the same inputs that differ in any output, or in any
    public field, have different keys; a record made twice exactly is the
    same seal, byte for byte, and reveals only that it is the same record."""
    alice, bob = secret(), secret()
    b_pk = ch.keys(bob)[1]
    nfs, rho0 = (K.word(), K.word()), secret()
    base = {"nfs": nfs, "rho0": rho0, "new_root": K.word()}
    first = make(None, None, alice, b_pk, [5, 6, 7], **base)
    variants = [make(None, None, alice, b_pk, v, **base) for v in ([4, 6, 7], [5, 9, 7], [5, 6, 8])]
    variants += [make(None, None, alice, b_pk, [5, 6, 7], **base, **kw)
                 for kw in ({"fee": 1}, {"tip": 1}, {"amount_out": 1}, {"insert_index": 1}, {"asset": b"\x01" * 20})]
    variants.append(make(None, None, alice, b_pk, [5, 6, 7], nfs=nfs))  # a fresh payment blinding
    keys = {key_of(alice, raw) for raw in [first] + variants}
    assert len(keys) == 1 + len(variants)
    again = make(None, None, alice, b_pk, [5, 6, 7], **base)
    assert again[: sr.HEADER] == first[: sr.HEADER] and again[-ch.SEAL :] == first[-ch.SEAL :]


def test_a_changed_seal_does_not_open():
    alice, bob = secret(), secret()
    raw = make(None, None, alice, ch.keys(bob)[1], [1, 2, 3])
    key, seal = key_of(alice, raw), raw[-ch.SEAL :]
    for i in (0, 23, 31, 47):
        bad = bytearray(seal)
        bad[i] ^= 1
        assert ch.open_seal(key, bytes(bad)) is None
    assert ch.open_seal(key, seal) == [1, 2, 3]
