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


"""Seed the fdt target with the real device trees the proofs already read:
QEMU virt with GICv2, GICv3 and an SMMUv3, and the Raspberry Pi 4; and one
made here, a device behind two IOMMUs, since none of those has `iommus`."""

import argparse
import pathlib
import struct

FIXTURES = pathlib.Path(__file__).resolve().parent.parent / "fixtures"


def two_iommus():
    """A root with units 1 and 2, and a device with a stream on each."""
    names = b"#iommu-cells\0phandle\0iommus\0"

    def prop(name, *cells):
        value = struct.pack(f">{len(cells)}I", *cells)
        return struct.pack(">3I", 3, len(value), names.index(name + b"\0")) + value

    def node(name, *body):
        padded = name + b"\0" * (4 - len(name) % 4)
        return struct.pack(">I", 1) + padded + b"".join(body) + struct.pack(">I", 2)

    units = [node(b"u%d" % p, prop(b"#iommu-cells", 1), prop(b"phandle", p)) for p in (1, 2)]
    tree = node(b"", *units, node(b"dev", prop(b"iommus", 1, 0, 2, 1))) + struct.pack(">I", 9)
    at = 56 + len(tree)
    head = (0xD00DFEED, at + len(names), 56, at, 40, 17, 16, 0, len(names), len(tree))
    return struct.pack(">10I", *head) + bytes(16) + tree + names


def main():
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--out", required=True, help="corpus/fdt")
    out = pathlib.Path(ap.parse_args().out)
    out.mkdir(parents=True, exist_ok=True)
    (out / "two-iommus.dtb").write_bytes(two_iommus())
    n = 1
    for f in sorted(FIXTURES.glob("*.dtb")):
        (out / f.name).write_bytes(f.read_bytes())
        n += 1
    print(f"wrote {n} seeds to {out}")


if __name__ == "__main__":
    main()
