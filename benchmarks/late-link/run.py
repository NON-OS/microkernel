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
"""The LATE-LINK run: boot an image whose network link is down until the
desktop is up, through tools/nonos-drive, walk late-link.steps, and judge
its serial log.

    python3 benchmarks/late-link/run.py --image IMG [--out DIR]

It prints `LATE-LINK: PASS`, or `LATE-LINK: FAIL <why>`, and exits 0 or 1.
The screenshots the steps take, and the serial log, are in OUT."""

import argparse
import os
import subprocess
import sys
from pathlib import Path

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.normpath(os.path.join(HERE, "..", ".."))
STEPS = os.path.join(HERE, "late-link.steps")

DESKTOP = "name=desktop_shell"
BIND = "[NET-CORE] bind: interface up on"
LEASE = "[NET-CORE] lease "
GATEWAY = "[NET-NYM] gateway bound"
CRASH = ("[PANIC", "[FATAL]", "[TRAP] fault while reporting a fault")


def argv(image, out):
    """The nonos-drive call: the machine with an IOMMU, so its card starts."""
    return [os.path.join(ROOT, "tools", "nonos-drive"), "--image", str(image), "--out", str(out),
            "--qemu-arg=--lane", "--qemu-arg=iommu=intel", "--steps", STEPS]


def first(lines, text):
    """The index of the first line holding `text`, or None."""
    return next((i for i, l in enumerate(lines) if text in l), None)


def verdict(drove, serial):
    """The line for a drive that walked every step or not, over its log: the
    stack bound and leased only once the link came up, after the desktop,
    and the mixnet gateway was reached after the lease."""
    lines = serial.splitlines()
    crashed = [l for l in lines if any(m in l for m in CRASH)]
    if crashed:
        return f"LATE-LINK: FAIL a crash: {crashed[0].strip()}"
    if not drove:
        return "LATE-LINK: FAIL a step of late-link.steps did not happen"
    desktop, bind, lease, gateway = (first(lines, t) for t in (DESKTOP, BIND, LEASE, GATEWAY))
    if desktop is None:
        return "LATE-LINK: FAIL the log never showed the desktop"
    if bind is None or lease is None:
        return "LATE-LINK: FAIL no bind or no lease once the link came up"
    if bind < desktop or lease < desktop:
        return "LATE-LINK: FAIL a bind or a lease before the link came up"
    if gateway is None or gateway < lease:
        return "LATE-LINK: FAIL the mixnet gateway was not reached after the lease"
    return "LATE-LINK: PASS"


def main():
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("--image", required=True)
    ap.add_argument("--out", type=Path, default=Path(ROOT) / "target" / "late-link")
    a = ap.parse_args()
    drove = subprocess.run(argv(a.image, a.out)).returncode == 0
    serial = a.out / "serial.log"
    text = serial.read_text(errors="replace") if serial.exists() else ""
    line = verdict(drove, text)
    print(line)
    sys.exit(0 if line == "LATE-LINK: PASS" else 1)


if __name__ == "__main__":
    main()
