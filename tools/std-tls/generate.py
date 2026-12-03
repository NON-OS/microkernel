#!/usr/bin/env python3
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
#
# This program is free software: you can redistribute it and/or modify
# it under the terms of the GNU Affero General Public License as published by
# the Free Software Foundation, either version 3 of the License, or
# (at your option) any later version.
#
# This program is distributed in the hope that it will be useful,
# but WITHOUT ANY WARRANTY; without even the implied warranty of
# MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
# GNU Affero General Public License for more details.
#
# You should have received a copy of the GNU Affero General Public License
# along with this program. If not, see <https://www.gnu.org/licenses/>.
"""The std TLS proof's throwaway chain: a P-256 root and the one leaf it signs.

tls_proof, a development capsule, runs rustls over std's TcpStream against a
TLS server on the host at QEMU's 10.0.2.2, and trusts only root.der. This
chain is the std proof's own: the devnet chain (tools/devnet/tls) is for the
settle capsule's RPC and its README forbids reusing it. Each key is derived
from a fixed public label and ECDSA signs deterministically, so every run
writes the same bytes; --check says whether the files written here are these.
None of them is committed: run this before a build or a run that needs them.
    tools/std-tls/generate.py [--check]"""

import argparse
import datetime as dt
import hashlib
from pathlib import Path

from cryptography import x509
from cryptography.hazmat.primitives import hashes, serialization as ser
from cryptography.hazmat.primitives.asymmetric import ec
from cryptography.x509.oid import ExtendedKeyUsageOID, NameOID

HERE = Path(__file__).resolve().parent
# The capsule compiles the root in from beside its source (include_bytes).
CAPSULE_ROOT = HERE.parent.parent / "userland/capsule_spawn_proof/src/tls_root.der"
ROOT_CN = "NONOS-std-tls-proof-throwaway-root"
HOST = "tls-proof.std.nonos.test"
# The order of the P-256 group.
N = 0xFFFFFFFF00000000FFFFFFFFFFFFFFFFBCE6FAADA7179E84F3B9CAC2FC632551
DER = ser.Encoding.DER


def key(label):
    seed = hashlib.sha256(f"NONOS std-tls throwaway {label}, public on purpose".encode()).digest()
    return ec.derive_private_key(int.from_bytes(seed, "big") % (N - 1) + 1, ec.SECP256R1())


def name(cn):
    return x509.Name([x509.NameAttribute(NameOID.COMMON_NAME, cn)])


def cert(subject, issuer, pub, signer, serial, ca):
    usage = dict(content_commitment=False, key_encipherment=False, data_encipherment=False,
                 key_agreement=False, crl_sign=ca, encipher_only=False, decipher_only=False)
    b = (x509.CertificateBuilder().subject_name(subject).issuer_name(issuer).public_key(pub).serial_number(serial)
         .not_valid_before(dt.datetime(2026, 1, 1, tzinfo=dt.UTC))
         .not_valid_after(dt.datetime(2045, 12, 31, tzinfo=dt.UTC))
         .add_extension(x509.BasicConstraints(ca=ca, path_length=0 if ca else None), True)
         .add_extension(x509.KeyUsage(digital_signature=not ca, key_cert_sign=ca, **usage), True))
    if not ca:
        b = (b.add_extension(x509.ExtendedKeyUsage([ExtendedKeyUsageOID.SERVER_AUTH]), False)
             .add_extension(x509.SubjectAlternativeName([x509.DNSName(HOST)]), False))
    return b.sign(signer, hashes.SHA256(), ecdsa_deterministic=True)


def main():
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("--check", action="store_true")
    args = ap.parse_args()
    rk, lk = key("root"), key("leaf")
    rn = name(ROOT_CN)
    root = cert(rn, rn, rk.public_key(), rk, 1, True)
    leaf = cert(name(HOST), rn, lk.public_key(), rk, 2, False)
    out = {
        "root.der": root.public_bytes(DER),
        "leaf.der": leaf.public_bytes(DER),
        "leaf-key.throwaway.der": lk.private_bytes(DER, ser.PrivateFormat.PKCS8, ser.NoEncryption()),
    }
    if args.check:
        files = {HERE / n: b for n, b in out.items()} | {CAPSULE_ROOT: out["root.der"]}
        stale = [str(p.relative_to(HERE.parent.parent)) for p, b in files.items() if not p.is_file() or p.read_bytes() != b]
        print(f"std-tls: {'stale or missing: ' + ' '.join(stale) if stale else 'the files here are these'}")
        return 1 if stale else 0
    for n, b in out.items():
        (HERE / n).write_bytes(b)
    CAPSULE_ROOT.write_bytes(out["root.der"])
    spki = rk.public_key().public_bytes(DER, ser.PublicFormat.SubjectPublicKeyInfo)
    print(f"std-tls: root SPKI sha256 {hashlib.sha256(spki).hexdigest()}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
