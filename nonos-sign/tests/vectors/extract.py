# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# Release signature vectors from the committed 0.9.4 trust chain
# (nonos-data/trust): each capsule certificate, signed by the trust anchor,
# and each manifest, signed by its publisher, give one Ed25519 and one
# ML-DSA-65 vector over the exact signed region; each then yields forged
# vectors. Then the ed25519_edge group of edge.py: the edge cases of the
# Ed25519 rule of NKA-2026-169 under a test key. Read only; needs the
# blake3 package for key ids.
#
#   python3 nonos-sign/tests/vectors/extract.py nonos-data/trust about crypto driver_e1000 \
#     > nonos-sign/tests/vectors/release-0.9.4.json
import json
import struct
import sys

import blake3

import edge

MANIFEST = 4  # SCHEMA_CAPSULE_MANIFEST; 3 is the earlier form, no peers
ORDER = 2**252 + 27742317777372353535851937790883648493
ALG = {1: ("ed25519", 32, 64), 3: ("mldsa65", 1952, 3309)}


class R:
    def __init__(self, b):
        self.b, self.i = b, 0

    def take(self, n):
        out = self.b[self.i:self.i + n]
        assert len(out) == n, "short"
        self.i += n
        return out

    def u8(self):
        return self.take(1)[0]

    def u16(self):
        return struct.unpack(">H", self.take(2))[0]

    def u32(self):
        return struct.unpack(">I", self.take(4))[0]

    def u64(self):
        return struct.unpack(">Q", self.take(8))[0]

    def str8(self):
        return self.take(self.u8())


def trailer(r, with_key_id):
    """The decoders of nonos-sign/src/verify/decode: a certificate trailer
    is (alg, len, sig); a manifest trailer names the key, (alg, key id,
    len, sig)."""
    region_end = r.i
    sigs = []
    for _ in range(r.u8()):
        alg = r.u8()
        key_id = r.take(16) if with_key_id else None
        sigs.append((alg, key_id, r.take(r.u16())))
    assert r.i == len(r.b), "trailing bytes"
    return region_end, sigs


def policy_keys(b):
    r = R(b)
    assert r.u16() == 1
    r.u64()
    keys = []
    for _ in range(r.u8()):
        alg = r.u8()
        keys.append((alg, r.take(r.u16())))
        r.u64(), r.u64()
    return keys


def cert(b):
    r = R(b)
    assert r.u16() == 2
    r.u64(), r.take(32)
    for _ in range(r.u8()):
        r.str8()
    r.u64(), r.str8(), r.u64(), r.u64(), r.u64()
    keys = []
    for _ in range(r.u8()):
        alg, _kid = r.u8(), r.take(16)
        keys.append((alg, r.take(r.u16())))
    end, sigs = trailer(r, False)
    return keys, end, sigs


def manifest(b):
    r = R(b)
    schema = r.u16()
    assert schema in (3, MANIFEST)
    r.take(32), r.str8(), r.u32(), r.u32(), r.u32(), r.str8(), r.take(32), r.u64(), r.u64()
    for _ in range(r.u8()):
        r.u8(), r.u32(), r.str8()
    if schema == MANIFEST:
        for _ in range(r.u8()):
            r.str8()
    return trailer(r, True)


def key_id(alg, pk):
    return blake3.blake3(bytes([alg]) + pk).digest()[:16]


def vectors(name, region, sigs, keys):
    by_id = {key_id(a, pk): (a, pk) for a, pk in keys}
    by_alg = {a: (a, pk) for a, pk in keys}
    out = []
    for alg, kid, sig in sigs:
        a, pk = by_id[kid] if kid is not None else by_alg[alg]
        assert a == alg and alg in ALG and len(pk) == ALG[alg][1] and len(sig) == ALG[alg][2]
        out.append({"name": name, "scheme": ALG[alg][0], "key": pk.hex(), "message": region.hex(), "signature": sig.hex()})
    assert {v["scheme"] for v in out} == {"ed25519", "mldsa65"}
    return out


def flip(hexs, bit):
    b = bytearray(bytes.fromhex(hexs))
    b[bit // 8 % len(b)] ^= 1 << (bit % 8)
    return b.hex()


def forged(v):
    other = "mldsa65" if v["scheme"] == "ed25519" else "ed25519"
    out = []
    for field in ("message", "signature", "key"):
        n = len(v[field]) * 4
        for bit in (0, n // 2 + 3, n - 1):
            out.append({**v, field: flip(v[field], bit), "expect": False, "forgery": f"{field} bit {bit}"})
    out.append({**v, "scheme": other, "expect": False, "forgery": "the other scheme"})
    out.append({**v, "message": v["message"] + "00", "expect": False, "forgery": "message plus one byte"})
    if v["scheme"] == "ed25519":
        sig = bytearray(bytes.fromhex(v["signature"]))
        s = int.from_bytes(sig[32:], "little") + ORDER
        if s < 2**256:
            sig[32:] = s.to_bytes(32, "little")
            out.append({**v, "signature": sig.hex(), "expect": False, "forgery": "S plus the group order"})
    return out


def main():
    trust, names = sys.argv[1], sys.argv[2:]
    anchor = policy_keys(open(f"{trust}/policy/nonos_trust_anchor.policy.bin", "rb").read())
    out = []
    for n in names:
        cb = open(f"{trust}/capsules/{n}.nonos_id_cert.bin", "rb").read()
        pub, end, sigs = cert(cb)
        out += vectors(f"{n} certificate", cb[:end], sigs, anchor)
        mb = open(f"{trust}/capsules/{n}.manifest.bin", "rb").read()
        end, sigs = manifest(mb)
        out += vectors(f"{n} manifest", mb[:end], sigs, pub)
    real = [{**v, "expect": True} for v in out]
    allv = real + [f for v in real for f in forged(v)]
    json.dump({"format": "nonos release signature vectors 1",
               "source": "nonos-data/trust of the 0.9.4 release chain",
               "schemes": {"ed25519": "RFC 8032 Ed25519 over the signed region",
                           "mldsa65": "FIPS 204 ML-DSA-65, pure, empty context, over the signed region"},
               "vectors": allv, "ed25519_edge": edge.group()}, sys.stdout, indent=1)


if __name__ == "__main__":
    main()
