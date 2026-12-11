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
"""PV6: an amnesic session leaves no trace on the disk, checked by a disk diff.

Every boot is amnesic until first-boot setup records the choice to keep data
(docs/overview/glossary-amnesic-boot.md), so the boot of a fresh image is the
session. The data disk QEMU boots on (target/qemu/data.img, the one
tools/nonos-qemu keeps between boots) is laid from the image, copied aside,
booted without --fresh, and compared after the boot sector by sector. Every
changed sector is named; the table of the store is checked as well
(tools/nonos-amnesic-check). Writes the design makes on purpose are passed
with --allow-range, each one named in the verdict."""

import os
import shutil
import subprocess
import sys

from . import evidence

SECTOR, CHUNK = 512, 1 << 20
QEMU = evidence.ROOT / "target/qemu"


def changed(before, after):
    """The sector ranges (first, last) where two disks differ."""
    ranges, sector = [], 0
    with open(before, "rb") as a, open(after, "rb") as b:
        while True:
            x, y = a.read(CHUNK), b.read(CHUNK)
            if not x and not y:
                return ranges
            if x != y:
                x, y = x.ljust(len(y), b"\0"), y.ljust(len(x), b"\0")
                for i in range(0, max(len(x), len(y)), SECTOR):
                    if x[i:i + SECTOR] != y[i:i + SECTOR]:
                        s = sector + i // SECTOR
                        if ranges and ranges[-1][1] == s - 1:
                            ranges[-1] = (ranges[-1][0], s)
                        else:
                            ranges.append((s, s))
            sector += max(len(x), len(y)) // SECTOR


def outside(ranges, allowed):
    return [(a, b) for a, b in ranges if not any(lo <= a and b <= hi for lo, hi in allowed)]


def span(text):
    lo, _, hi = text.partition(":")
    return int(lo), int(hi or lo)


def add(sub):
    p = sub.add_parser("pv6", help="an amnesic boot changes no sector of its disk")
    p.add_argument("--image", required=True, help="the sealed USB image to boot")
    p.add_argument("--out", required=True)
    p.add_argument("--minutes", type=float, default=10.0, help="how long the session runs")
    p.add_argument("--allow-range", action="append", default=[], type=span, metavar="LBA:LBA",
                   help="a write the design makes on purpose; named in the verdict")
    p.set_defaults(func=run)


def run(a):
    if not os.path.isfile(a.image):
        print(f"[pv6] no image at {a.image}")
        return 2
    sys.path.insert(0, str(evidence.ROOT / "tools"))
    from nonos_qemu import disk
    os.makedirs(a.out, exist_ok=True)
    data, before = str(QEMU / "data.img"), os.path.join(a.out, "before.img")
    os.makedirs(QEMU, exist_ok=True)
    disk.prepare(a.image, str(QEMU / "esp"), data, True, [])
    shutil.copyfile(data, before)
    check = [sys.executable, str(evidence.ROOT / "tools/nonos-amnesic-check"), data]
    rows = os.path.join(a.out, "rows.json")
    subprocess.run(check + ["--record", rows], check=False)
    subprocess.run(["nix", "run", ".#qemu", "--", "--image", a.image, "--headless", "--net", "off",
                    "--serial", os.path.join(a.out, "serial.log"), "--timeout", str(int(a.minutes * 60))],
                   cwd=evidence.ROOT, check=False)
    ranges = changed(before, data)
    bad = outside(ranges, a.allow_range)
    for lo, hi in ranges:
        why = "FAIL" if (lo, hi) in bad else "allowed"
        print(f"[pv6] changed sectors {lo}..{hi} ({hi - lo + 1}): {why}")
    table = subprocess.run(check + ["--against", rows], check=False).returncode
    verdict = "PASS" if not bad and table == 0 else "FAIL"
    print(f"[pv6] {verdict}: {len(ranges)} changed ranges, {len(bad)} not allowed, store table exit {table}")
    evidence.record(a.out, "PV6", verdict, image_sha256=evidence.sha256(a.image), changed=ranges,
                    not_allowed=bad, allowed=a.allow_range, store_table_exit=table)
    os.remove(before)
    return 0 if verdict == "PASS" else 1
