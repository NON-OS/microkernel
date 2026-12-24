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
"""The NO-CARD run: boot an image with no network device through
tools/nonos-drive, walk no-card.steps, and judge its serial log.

    python3 benchmarks/no-card/run.py --image IMG [--out DIR]

It prints `NO-CARD: PASS`, or `NO-CARD: FAIL <why>`, and exits 0 or 1. The
screenshots the steps take, and the serial log, are in OUT."""

import argparse
import os
import subprocess
import sys
from pathlib import Path

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.normpath(os.path.join(HERE, "..", ".."))
STEPS = os.path.join(HERE, "no-card.steps")

SAID = "[NET-CORE] no network card started"
LEASE = "[NET-CORE] lease "
CRASH = ("[PANIC", "[FATAL]", "[TRAP] fault while reporting a fault")


def argv(image, out):
    """The nonos-drive call: the machine with no network device."""
    return [os.path.join(ROOT, "tools", "nonos-drive"), "--image", str(image), "--out", str(out),
            "--qemu-arg=--net", "--qemu-arg=off", "--steps", STEPS]


def verdict(drove, serial):
    """The line for a drive that walked every step or not, over its log."""
    lines = serial.splitlines()
    crashed = [l for l in lines if any(m in l for m in CRASH)]
    if crashed:
        return f"NO-CARD: FAIL a crash: {crashed[0].strip()}"
    if not drove:
        return "NO-CARD: FAIL a step of no-card.steps did not happen"
    if not any(SAID in l for l in lines):
        return f"NO-CARD: FAIL the log never said {SAID}"
    if any(LEASE in l for l in lines):
        return "NO-CARD: FAIL a lease was taken with no network device"
    return "NO-CARD: PASS"


def main():
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("--image", required=True)
    ap.add_argument("--out", type=Path, default=Path(ROOT) / "target" / "no-card")
    a = ap.parse_args()
    drove = subprocess.run(argv(a.image, a.out)).returncode == 0
    serial = a.out / "serial.log"
    text = serial.read_text(errors="replace") if serial.exists() else ""
    line = verdict(drove, text)
    print(line)
    sys.exit(0 if line == "NO-CARD: PASS" else 1)


if __name__ == "__main__":
    main()
