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
"""The SOAK run: boot an image the way tools/nonos-drive does, then repeat
a steps file as the load (loop.py) for the hours asked, 24 for the
release row. The line, the facts and the serial log go to OUT.

    python3 benchmarks/soak/run.py --image IMG --steps LOAD [--hours 24] \\
        [--fail-text TEXT ...] [--out target/soak]"""

import argparse
import hashlib
import os
import sys
import time
from pathlib import Path

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.normpath(os.path.join(HERE, "..", ".."))
sys.path.insert(0, os.path.join(ROOT, "tools"))
sys.path.insert(0, os.path.join(ROOT, "userland/capsule_install/e2e"))
sys.path.insert(0, HERE)

from loop import soak  # noqa: E402
from nonos_drive import machine  # noqa: E402
from nonos_drive.step import run as step  # noqa: E402
from qmp import Qmp  # noqa: E402

QMP = Path(ROOT) / "target/qemu/qmp.sock"


def sha256(path):
    h = hashlib.sha256()
    with open(path, "rb") as f:
        for block in iter(lambda: f.read(1 << 20), b""):
            h.update(block)
    return h.hexdigest()


def main():
    ap = argparse.ArgumentParser(description=__doc__.split("\n", 1)[0])
    ap.add_argument("--image", required=True)
    ap.add_argument("--steps", required=True, help="one cycle of the load, a nonos-drive steps file")
    ap.add_argument("--hours", type=float, default=24.0)
    ap.add_argument("--fail-text", action="append", default=[],
                    help="a line the image prints when one of its programs dies (repeatable)")
    ap.add_argument("--out", default=os.path.join(ROOT, "target", "soak"))
    a = ap.parse_args()
    out = Path(a.out)
    out.mkdir(parents=True, exist_ok=True)
    serial = out / "serial.log"
    serial.write_text("")
    lines = (l.strip() for l in Path(a.steps).read_text().splitlines())
    steps = [l for l in lines if l and not l.startswith("#")]
    QMP.unlink(missing_ok=True)
    log = open(out / "soak.log", "w")

    def note(msg):
        print(msg, flush=True)
        log.write(msg + "\n")
        log.flush()

    note(f"image: {a.image} sha256 {sha256(a.image)}")
    note(f"load: {a.steps}, {len(steps)} steps a cycle; hours: {a.hours}")
    note(f"start: {time.strftime('%Y-%m-%dT%H:%M:%SZ', time.gmtime())}")
    qemu = machine.start(Path(ROOT), a.image, out, serial, [])
    verdict = "SOAK: FAIL QEMU did not answer; hours=0.00 cycles=0"
    try:
        q = Qmp(str(QMP), wait=600)
        verdict = soak(q, steps, lambda q, s: step(q, s, out, str(serial)),
                       lambda: serial.read_text(errors="replace"), a.hours, a.fail_text, note)
        q.quit()
    finally:
        machine.stop(qemu)
    note(f"end: {time.strftime('%Y-%m-%dT%H:%M:%SZ', time.gmtime())}")
    note(verdict)
    return 0 if verdict.startswith("SOAK: PASS") else 1


if __name__ == "__main__":
    sys.exit(main())
