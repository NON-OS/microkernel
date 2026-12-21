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
"""The CMP-TRM input latency run: boot an image the way tools/nonos-drive
does, take the steps that bring a terminal to the front with its cursor
in the box, then time key to frame (probe.py). The machine, the steps and
the box are the inputs; the line, the facts and the drive log go to OUT.

    python3 benchmarks/terminal-latency/run.py --image IMG --steps FILE \\
        --box X,Y,W,H [--keys 200] [--out target/terminal-latency]"""

import argparse
import os
import sys
import time

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.normpath(os.path.join(HERE, "..", ".."))
sys.path.insert(0, os.path.join(ROOT, "tools"))
sys.path.insert(0, os.path.join(ROOT, "userland/capsule_install/e2e"))
sys.path.insert(0, HERE)

import probe  # noqa: E402
from nonos_drive import machine  # noqa: E402
from nonos_drive.step import run as step  # noqa: E402
from qmp import Qmp  # noqa: E402
from pathlib import Path  # noqa: E402

QMP = Path(ROOT) / "target/qemu/qmp.sock"


def steps_of(path):
    """The steps of a steps file, as tools/nonos-drive reads one."""
    lines = (l.strip() for l in Path(path).read_text().splitlines())
    return [l for l in lines if l and not l.startswith("#")]


def main():
    ap = argparse.ArgumentParser(description=__doc__.split("\n", 1)[0])
    ap.add_argument("--image", required=True)
    ap.add_argument("--steps", required=True)
    ap.add_argument("--box", required=True, type=probe.parse_box)
    ap.add_argument("--keys", type=int, default=200)
    ap.add_argument("--out", default=os.path.join(ROOT, "target", "terminal-latency"))
    a = ap.parse_args()
    out = Path(a.out)
    out.mkdir(parents=True, exist_ok=True)
    serial = out / "serial.log"
    serial.write_text("")
    QMP.unlink(missing_ok=True)
    qemu = machine.start(Path(ROOT), a.image, out, serial, [])
    line = "TERM latency key to frame: FAIL the steps did not all happen"
    try:
        q = Qmp(str(QMP), wait=600)
        if all(step(q, s, out, str(serial)) for s in steps_of(a.steps)):
            line = probe.measure(q, str(out / "frame.ppm"), a.box, keys=a.keys)
        q.quit()
    finally:
        machine.stop(qemu)
    facts = (f"image: {a.image}\nbox: {a.box}\nkeys: {a.keys}\n"
             f"date: {time.strftime('%Y-%m-%dT%H:%M:%SZ', time.gmtime())}\n")
    (out / "latency.log").write_text(facts + line + "\n")
    print(line)
    return 0 if ": FAIL" not in line else 1


if __name__ == "__main__":
    sys.exit(main())
