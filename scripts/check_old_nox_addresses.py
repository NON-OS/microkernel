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
"""Fail when any tracked file names one of the eight Solidity contracts NOX
deployed on mainnet before the Vyper set: as hex text in either case, with
or without 0x, as a byte array of 0xNN or \\xNN literals, or as the raw
20 bytes. The OS reads no address of that earlier set; the token proxy is
the only mainnet contract it pins (userland/nonos_nox_config). The list
is held as SHA-256 digests of the 20 bytes, each found by its first four
bytes, so this file names none of them.
    scripts/check_old_nox_addresses.py [--self-test] [--root DIR]
"""

import argparse
import hashlib
import os
import re
import subprocess
import sys
from pathlib import Path

# First four bytes and SHA-256 of each earlier address.
OLD = {
    "6dffb5d9": "bdf5bab05e7054a05985f4a7f504f59abcc71e942ff34c7dfbd2a5034a17bc17",
    "6d7e47c3": "188169305cbbd5321c92793fc5065deaca50dbb6c1fc8299baaf221e230d34d5",
    "fc2dc45f": "3ee9bb6387b17523c2f2809750373e4152b65627c153d6bf820d2428e5d747ab",
    "f3154056": "fe0efa9ab846dcb0e389538c5bd09d50bd2527daf342a62bb8177f181fb854dc",
    "056cd20f": "935412d16603e640bafebf774d6e8a59a951887b6dc5577f5918427b24887758",
    "05527a86": "e93dc8b5c646f19d41cbcb3db280e90c81f00fb2029df3a14cd4eef1a968763c",
    "2ba3b28f": "6192489aa46c4664810089982d76189a1ba808e90ebd1b8073e5719084c2d763",
    "eb84f1a4": "224ee8d6a753a6f8898f2d5b51537bcfafc3643080b2da03931b800c0be9ac84",
}
RAW = {bytes.fromhex(p): d for p, d in OLD.items()}
TOKEN = re.compile(rb"(?:0x|\\x)([0-9a-fA-F]{1,2})(?![0-9a-fA-F])")


def _old(b):
    return len(b) == 20 and RAW.get(b[:4]) == hashlib.sha256(b).hexdigest()


def _scan_raw(data):
    for p in RAW:
        at = data.find(p)
        while at >= 0:
            if _old(data[at : at + 20]):
                return True
            at = data.find(p, at + 1)
    return False


def found(data):
    """Whether `data` names an earlier address in any of the forms."""
    if _scan_raw(data):
        return True
    lower = data.lower()
    if any(p.hex().encode() in lower for p in RAW):
        for run in re.sub(rb"[^0-9a-f]", b" ", lower).split():
            for at in (0, 1):
                part = run[at:]
                if len(part) >= 40 and _scan_raw(bytes.fromhex(part[: len(part) // 2 * 2].decode())):
                    return True
    if lower.count(b"0x") + lower.count(b"\\x") < 20:
        return False
    literals = b"".join(t.rjust(2, b"0") for t in TOKEN.findall(data))
    return len(literals) >= 40 and _scan_raw(bytes.fromhex(literals.decode()))


def failures(root):
    names = subprocess.run(["git", "-C", str(root), "ls-files", "-z"], capture_output=True, check=True).stdout
    bad = []
    for name in names.split(b"\0"):
        path = Path(root) / name.decode()
        if name and path.is_file() and not path.is_symlink() and found(path.read_bytes()):
            bad.append(name.decode())
    return bad


def self_test():
    # A fresh address put on the list for the test alone: every form of it
    # must be found, and a one-bit neighbour must not.
    probe = os.urandom(20)
    RAW[probe[:4]] = hashlib.sha256(probe).hexdigest()
    h = probe.hex()
    forms = [
        h.encode(), h.upper().encode(), b"0x" + h.encode(), b'a = "0X' + h.upper().encode() + b'"',
        b"a" + h.encode(), b"ab" + h.encode() + b"cd", b"[" + b", ".join(b"0x%02x" % c for c in probe) + b"]",
        b"[" + b",".join(b"0x%X" % c for c in probe) + b"]", b"".join(b"\\x%02x" % c for c in probe),
        b"\0\1" + probe + b"\2",
    ]
    try:
        for f in forms:
            assert found(f), f"missed a form: {f[:24]!r}"
        near = bytearray(probe)
        near[19] ^= 1
        for f in [bytes(near).hex().encode(), bytes(near), h[:38].encode(), b"0x" + b"0" * 40]:
            assert not found(f), f"false match: {f[:24]!r}"
    finally:
        del RAW[probe[:4]]
    print("old-nox-addresses: self-test passed")
    return 0


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--self-test", action="store_true")
    ap.add_argument("--root", default=".")
    args = ap.parse_args()
    if args.self_test:
        return self_test()
    bad = failures(args.root)
    for name in bad:
        print(f"old-nox-addresses: {name} names a contract of the earlier NOX set")
    if not bad:
        print("old-nox-addresses: no tracked file names a contract of the earlier NOX set")
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main())
