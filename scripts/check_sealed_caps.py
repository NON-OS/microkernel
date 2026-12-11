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
"""The caps a sealed manifest grants, held to what tools/nix/capsules.json says.

The kernel embeds the signed manifest of each capsule from nonos-data/trust, and
the manifest required and optional caps are what the capsule is granted.
A Capsule.mk that narrows or widens a grant changes capsules.json at once,
but the sealed manifest only at the next seal; until then the image would
ship the old grant under the new code. Given the slugs a kernel ships, this
fails when any of their sealed manifests says other caps, so the seal has to
run first. --self-test builds manifests to check the decode and the verdict.
"""

import argparse
import json
import struct
import sys
from pathlib import Path

CAPSULES = Path("tools/nix/capsules.json")
# The seal of a development image adds the CAPSULE_DEV_OPTIONAL_CAPS of each capsule to
# its optional caps (tools/nonos_seal/capsules.py, dev_caps); with
# --development the check also accepts them as that seal wrote them; the
# release grant stays accepted, since it is the smaller one.
DEV_CAPS = Path("tools/nix/capsules-dev.json")
# The versions whose head this reads: 3, and 4, which adds the IPC peer list
# after the endpoints and keeps the head (INT-2026-001).
SCHEMAS = (3, 4)
SCHEMA = 4


class Undecodable(Exception):
    pass


def caps(blob):
    """(required, optional) from the header of a manifest (schema 3 or 4, big-endian)."""
    try:
        if struct.unpack_from(">H", blob)[0] not in SCHEMAS:
            raise Undecodable("not a schema 3 or 4 manifest")
        at = 2 + 32
        at += 1 + blob[at]
        at += 12
        at += 1 + blob[at]
        at += 32
        return struct.unpack_from(">QQ", blob, at)
    except (struct.error, IndexError) as e:
        raise Undecodable(f"cut short: {e}") from e


def with_dev_caps(entries, rows):
    """Each entry with its dev_optional_caps row as a second accepted grant."""
    extra = {r["slug"]: r.get("dev_optional_caps", "") for r in rows}
    return [{**e, "dev_optional_caps": extra[e["slug"]]} if extra.get(e["slug"]) else e
            for e in entries]


def stale(entries, read):
    """[(slug, sealed, wanted)] for each entry whose manifest grants other caps."""
    out = []
    for e in entries:
        blob = read(e["manifest"])
        if blob is None:
            continue
        sealed = caps(blob)
        wanted = (int(e["required_caps"], 16), int(e["optional_caps"], 16))
        dev = (wanted[0], wanted[1] | int(e.get("dev_optional_caps") or "0", 16))
        if sealed not in (wanted, dev):
            out.append((e["slug"], sealed, wanted))
    return out


def _manifest(required, optional, schema=SCHEMA):
    ns, triple = b"systems.nonos.x", b"x86_64-nonos-user"
    head = struct.pack(">H", schema) + bytes(32) + bytes([len(ns)]) + ns + bytes(12)
    return head + bytes([len(triple)]) + triple + bytes(32) + struct.pack(">QQ", required, optional)


def self_test():
    blobs = {"a.bin": _manifest(0x18, 0x100), "b.bin": _manifest(0x38, 0, schema=3)}
    entries = [{"slug": "a", "manifest": "a.bin", "required_caps": "0x18", "optional_caps": "0x100"},
               {"slug": "b", "manifest": "b.bin", "required_caps": "0x10000038", "optional_caps": "0x0"},
               {"slug": "c", "manifest": "c.bin", "required_caps": "0x8", "optional_caps": "0x0"}]
    got = stale(entries, blobs.get)
    assert got == [("b", (0x38, 0), (0x10000038, 0))], got
    dev = with_dev_caps(entries[:1], [{"slug": "a", "dev_optional_caps": "0x1000000000000"}])
    assert stale(dev, {"a.bin": _manifest(0x18, 0x1000000000100)}.get) == []
    assert stale(dev, blobs.get) == []
    assert stale(entries[:1], {"a.bin": _manifest(0x18, 0x1000000000100)}.get) != []
    assert stale(dev, {"a.bin": _manifest(0x18, 0x2000000000100)}.get) != []
    for bad in (b"", b"\x00\x02" + bytes(80), b"\x00\x05" + bytes(80), _manifest(1, 2)[:-3]):
        try:
            caps(bad)
        except Undecodable:
            continue
        raise AssertionError(f"{bad[:4]!r} decoded")
    print("check_sealed_caps: self-test passed")
    return 0


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__.split("\n", 1)[0])
    ap.add_argument("slugs", nargs="*", help="the capsules a kernel ships")
    ap.add_argument("--self-test", action="store_true")
    ap.add_argument("--development", action="store_true",
                    help="the image is not a release: expect the development seal's optional caps")
    a = ap.parse_args(argv)
    if a.self_test:
        return self_test()
    entries = [e for e in json.loads(CAPSULES.read_text()) if e["slug"] in set(a.slugs)]
    if a.development:
        entries = with_dev_caps(entries, json.loads(DEV_CAPS.read_text()))

    def read(path):
        p = Path(path)
        return p.read_bytes() if p.exists() else None

    try:
        found = stale(entries, read)
    except Undecodable as e:
        print(f"sealed caps: a manifest cannot be read: {e}", file=sys.stderr)
        return 2
    for slug, sealed, wanted in found:
        print(f"sealed caps: {slug}: the sealed manifest grants {sealed[0]:#x}/{sealed[1]:#x}, "
              f"Capsule.mk says {wanted[0]:#x}/{wanted[1]:#x}; reseal it", file=sys.stderr)
    return 1 if found else 0


if __name__ == "__main__":
    sys.exit(main())
