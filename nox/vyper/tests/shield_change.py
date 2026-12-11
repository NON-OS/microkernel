# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""The sender side of the ciphertext of a record: one 48-byte outgoing seal, and
change notes whose secrets the sender derives instead of sealing them
(docs/security/private-transfers/notes.md, "Change and the outgoing seal").

  ovk    = HKDF-SHA256(nk as its 32-byte word, info "NONOS shield ovk v1")
  s1, s2 = HKDF-SHA256(ovk, salt nf0 || nf1 || cm0, info "NONOS shield change v1")
  rho_k  = s_k as four big-endian 64-bit limbs, each reduced mod p
  key    = HKDF-SHA256(ovk, salt the whole 272-byte header of the record,
                       info "NONOS shield seal v1")
  seal   = ChaCha20-Poly1305(key, nonce 0^12, v0 || v1 || v2 || 0^8)

The header binds every output through cm0, cm1 and cm2, so a seal key can
repeat only with the same outputs, that is, the same plaintext.

The note hashes are those of shield_notes.py."""

from cryptography.exceptions import InvalidTag
from cryptography.hazmat.primitives.ciphers.aead import ChaCha20Poly1305
from cryptography.hazmat.primitives.hashes import SHA256
from cryptography.hazmat.primitives.kdf.hkdf import HKDF

import shield_poseidon as pos
import shield_record as sr
from shield_notes import commit, keys, nullifier

P = pos.P
SEAL = 48
NONCE = bytes(12)


def _hkdf(ikm, salt, info, n):
    """RFC 5869 with SHA-256; an empty salt is HashLen zero bytes."""
    return HKDF(SHA256(), n, salt or None, info).derive(ikm)


def ovk(nk):
    return _hkdf(pos.to_word(nk), b"", b"NONOS shield ovk v1", 32)


def blindings(ovk_, nf0, nf1, cm0):
    """The two change blindings, from the sender outgoing key and data the
    chain carries."""
    okm = _hkdf(ovk_, nf0 + nf1 + cm0, b"NONOS shield change v1", 64)
    return [[int.from_bytes(okm[k + 8 * i : k + 8 * i + 8], "big") % P for i in range(4)] for k in (0, 32)]


def seal_key(ovk_, header):
    return _hkdf(ovk_, header, b"NONOS shield seal v1", 32)


def seal(key, values):
    return ChaCha20Poly1305(key).encrypt(NONCE, b"".join(v.to_bytes(8, "big") for v in values) + bytes(8), b"")


def open_seal(key, blob):
    """The three output values, or None when the seal is not under this key."""
    try:
        body = ChaCha20Poly1305(key).decrypt(NONCE, blob, b"")
    except InvalidTag:
        return None
    return None if body[24:] != bytes(8) else [int.from_bytes(body[8 * i : 8 * i + 8], "big") for i in range(3)]


def outputs(nk, pk, pk_to, nf0, nf1, values, asset, rho0):
    """The three commitments of a transfer: the payment of values[0] to pk_to with
    the blinding rho0 of the recipient, change values[1] in the transfer asset
    and values[2] in ETH back to the sender."""
    cm0 = commit(pk_to, values[0], asset, rho0)
    rho1, rho2 = blindings(ovk(nk), nf0, nf1, cm0)
    return cm0, commit(pk, values[1], asset, rho1), commit(pk, values[2], bytes(20), rho2)


def sealed(nk, header, values):
    """The outgoing seal for a record whose header is final."""
    return seal(seal_key(ovk(nk), header), values)


def scan(sk, records):
    """Every change note of the holder of sk, from settled records alone: the
    seal opened, both commitments recomputed and matched, each note leaf
    position and nullifier."""
    nk, pk = keys(sk)
    o, found = ovk(nk), []
    for raw in records:
        rec = sr.decode(raw)
        values = open_seal(seal_key(o, raw[: sr.HEADER]), rec["notes"][-SEAL:])
        if values is None:
            continue
        rho1, rho2 = blindings(o, rec["nf0"], rec["nf1"], rec["cm0"])
        a, n = rec["asset"], rec["insert_index"]
        notes = [(rec["cm1"], values[1], a, rho1, 4 * n + 1), (rec["cm2"], values[2], bytes(20), rho2, 4 * n + 2)]
        for cm, v, aid, rho, position in notes:
            if commit(pk, v, aid, rho) != cm:
                raise ValueError("a seal under this key whose change does not match its commitment")
            found.append({"cm": cm, "value": v, "asset": aid, "rho": rho, "position": position,
                          "nullifier": nullifier(nk, cm, position), "paid": values[0]})
    return found
