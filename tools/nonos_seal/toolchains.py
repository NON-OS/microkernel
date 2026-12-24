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

"""The toolchains an image ships in NONOS-TOOLS (adr/0024): each tree named
with --toolchain packed by tools/nonos_toolchain to the budget it keeps, and
laid on the stick past the ESP and the store. The kernel serves a bundle only
when its root is in the records it bakes from the tree, so the seal holds the
records of the bundles to that file, which it never writes, and a stick never
carries a region its own kernel would refuse. With no --toolchain the image
has no region, and a records file that names bundles stops the seal."""

import os
import struct
import sys

RECORDS = "nonos-data/toolchains/records.bin"
RECORD_LEN = 80
# The live plan the stick tier is imported by (tools/nonos_data_plan/image.py).
PLAN_LBA, SECTOR = 245_760, 512


def option(ap):
    """`ap` with --toolchain, which names none by default."""
    ap.add_argument("--toolchain", action="append", default=[], metavar="NAME=TREE[,PART...]",
                    help="pack TREE as the toolchain NAME into NONOS-TOOLS (repeatable; adr/0024)")
    return ap


def specs(given):
    """(name, tree, parts) for each NAME=TREE[,PART...], parts packed first."""
    out = {}
    for spec in given:
        name, eq, rest = spec.partition("=")
        tree, *parts = rest.split(",")
        if not eq or not name or not tree:
            sys.exit(f"  --toolchain {spec}: give NAME=TREE[,PART...]")
        if name in out:
            sys.exit(f"  --toolchain {name}: given twice")
        out[name] = (name, os.path.abspath(tree), parts)
    for name, _, parts in out.values():
        for part in parts:
            if part == name or part not in out or out[part][2]:
                sys.exit(f"  --toolchain {name}: part {part} is no other toolchain without parts")
    return sorted(out.values(), key=lambda s: (bool(s[2]), s[0]))


def baked():
    """The records file the kernel bakes, or b"" when the tree has none."""
    try:
        with open(RECORDS, "rb") as f:
            return f.read()
    except FileNotFoundError:
        return b""


def pack(step, tools, given, work):
    """The bundle files of the toolchains `given`, packed and held to the
    records the kernel bakes; [] when none is given. The seal calls it before
    anything is built, so records the kernel would not hold stop it at once."""
    wanted, kernel = specs(given), baked()
    if not wanted:
        if kernel:
            sys.exit(f"  {RECORDS} names {len(kernel) // RECORD_LEN} bundles and the image ships no "
                     "toolchain; give each with --toolchain")
        return []
    out = os.path.join(work, "toolchains")
    os.makedirs(out, exist_ok=True)
    bundles = {}
    for name, tree, parts in wanted:
        budget = step.run(tools.toolchain, "budget", name, capture=True)
        bundles[name] = os.path.join(out, f"{name}.tc")
        step.run(tools.toolchain, "pack", name, tree, bundles[name], budget,
                 *[x for part in parts for x in ("--part", bundles[part])])
    made = os.path.join(out, "records.bin")
    step.run(tools.toolchain, "records", made, *bundles.values())
    with open(made, "rb") as f:
        if f.read() != kernel:
            sys.exit(f"  the records of the bundles ({made}) differ from {RECORDS}, which the kernel "
                     f"bakes; write them with `nonos_toolchain records {RECORDS} "
                     f"{' '.join(bundles.values())}` and commit it")
    return list(bundles.values())


def stick(step, tools, img, bundles, records=None):
    """Lay the region of `bundles` on `img`: (first, last) sector, or None.
    `stick` touches nothing unless the records of the bundles are `records`,
    the file the kernel of the image bakes (RECORDS when None); the region is then read back from
    the image the way that kernel and its vfs read it, every chunk against its
    hash and every hash against the root, and the seal stops on any refusal."""
    if not bundles:
        return None
    records = records or RECORDS
    said = dict(line.split() for line in step.run(tools.toolchain, "stick", img, records, *bundles,
                                                  capture=True).splitlines())
    step.run(tools.toolchain, "check", img, records)
    return int(said["first"]), int(said["last"])


def refuse_meeting(img, extent):
    """Stop the seal when an import of the live plan meets the region: the
    kernel checks imports only against the volume and each other
    (src/fs/blockfs_volume/plan_read.rs), so nothing else would."""
    if extent is None:
        return
    with open(img, "rb") as f:
        f.seek(PLAN_LBA * SECTOR)
        plan = f.read(SECTOR)
    if plan[:8] != b"NONOSDP1":
        sys.exit(f"  {img}: no live plan at LBA {PLAN_LBA}")
    count = struct.unpack_from("<Q", plan, 24)[0]
    if count > (SECTOR - 32) // 16:
        sys.exit(f"  {img}: live plan of {count} imports")
    first, last = extent
    for i in range(count):
        lba, size = struct.unpack_from("<2Q", plan, 32 + 16 * i)
        if lba <= last and first < lba + (size + SECTOR - 1) // SECTOR:
            sys.exit(f"  import {i} at LBA {lba} meets NONOS-TOOLS at {first}..{last}")
