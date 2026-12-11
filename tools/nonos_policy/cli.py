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
"""The boot-root verbs of nonos-policy-approve.

    nonos-policy-approve boot-root --root bootloader_attest_root.bin --epoch N \\
        --key policy_p256.pem --out boot_root.approval
    nonos-policy-approve boot-root-show --record boot_root.approval --pub policy_p256.pub.pem

The key is the P-256 policy key of the release, the one that approves kernels for the
device secret. Like every verb here, these never create a key.
"""

from . import boot_root, floor


def sign(args, read_root, load_key):
    key, _, _ = load_key(args.key, private=True)
    record = boot_root.sign(key, read_root(args.root), args.epoch)
    with open(args.out, "wb") as f:
        f.write(record)
    print(f"root      {record[:32].hex()}")
    print(f"epoch     {args.epoch}")
    print(f"message   {boot_root.message(record[:32], args.epoch).hex()}")
    print(f"wrote {args.out}")


def show(args, load_key):
    pub, _, _ = load_key(args.pub, private=False)
    root, epoch = boot_root.verify(pub, open(args.record, "rb").read())
    print(f"root      {root.hex()}")
    print(f"epoch     {epoch}")
    print("signature verifies under this key")


def add(sub, read_root, load_key):
    p = sub.add_parser("boot-root", help="sign the boot-root record for a bootloader tree")
    p.add_argument("--root", required=True, help="the 32-byte bootloader attestation root")
    p.add_argument("--epoch", required=True, type=int, help="the release's rollback index")
    p.add_argument("--key", required=True, help="P-256 policy key, PEM")
    p.add_argument("--out", required=True, help="where to write the 104-byte record")
    p.set_defaults(fn=lambda a: sign(a, read_root, load_key))
    p = sub.add_parser("boot-root-show", help="verify a boot-root record and print it")
    p.add_argument("--record", required=True, help="a boot_root.approval file")
    p.add_argument("--pub", required=True, help="P-256 policy public key, PEM")
    p.set_defaults(fn=lambda a: show(a, load_key))


def sign_floor(args, load_key):
    from cryptography.hazmat.primitives import hashes
    from cryptography.hazmat.primitives.asymmetric import ec, utils

    key, _, _ = load_key(args.key, private=True)

    def sign(digest):
        # The TPM verifies ECDSA over the digest as given: signed prehashed.
        der = key.sign(digest, ec.ECDSA(utils.Prehashed(hashes.SHA256())))
        key.public_key().verify(der, digest, ec.ECDSA(utils.Prehashed(hashes.SHA256())))
        r, s = utils.decode_dss_signature(der)
        return r.to_bytes(32, "big"), s.to_bytes(32, "big")

    pcr4s = [bytes.fromhex(h) for h in args.pcr4]
    if any(len(p) != 32 for p in pcr4s):
        raise SystemExit("--pcr4 takes a SHA-256 PCR value, 64 hex digits")
    data = floor.approvals(sign, pcr4s, dev=args.dev)
    with open(args.out, "wb") as f:
        f.write(data)
    for p in pcr4s:
        print(f"pcr4      {p.hex()}")
    print(f"entries   {(len(data) - len(floor.MAGIC)) // 100}")
    print(f"wrote {args.out}")


def add_floor(sub, load_key):
    p = sub.add_parser("floor", help="sign the rollback floor's write approvals")
    p.add_argument("--key", required=True, help="P-256 policy key, PEM")
    p.add_argument("--pcr4", required=True, action="append",
                   help="a PCR 4 value the enrolled loader leaves, per platform family")
    p.add_argument("--out", required=True, help="where to write floor.approval")
    p.add_argument("--dev", action="store_true",
                   help="mark the file as signed by a development scratch key (make dev-floor-approve)")
    p.set_defaults(fn=lambda a: sign_floor(a, load_key))
