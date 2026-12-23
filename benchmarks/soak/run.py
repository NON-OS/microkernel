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
        [--piece-hours 2] [--fail-text TEXT ...] [--out target/soak]

With --piece-hours, each call runs one piece and the next call, with the
same OUT, resumes the guest where the last left it (checkpoint.py)."""

import argparse
import re
import os
import sys
import time
from pathlib import Path

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.normpath(os.path.join(HERE, "..", ".."))
sys.path.insert(0, os.path.join(ROOT, "tools"))
sys.path.insert(0, os.path.join(ROOT, "userland/capsule_install/e2e"))
sys.path.insert(0, HERE)

import checkpoint  # noqa: E402
import fresh  # noqa: E402
from judge import line  # noqa: E402
from loop import soak  # noqa: E402
from nonos_drive import machine  # noqa: E402
from nonos_drive.step import run as step  # noqa: E402
from qmp import Qmp  # noqa: E402

QMP = Path(ROOT) / "target/qemu/qmp.sock"


def main():
    ap = argparse.ArgumentParser(description=__doc__.split("\n", 1)[0])
    ap.add_argument("--image", required=True)
    ap.add_argument("--steps", required=True, help="one cycle of the load, a nonos-drive steps file")
    ap.add_argument("--setup", help="steps run once, on the first piece, before the first cycle")
    ap.add_argument("--hours", type=float, default=24.0, help="hours of the whole soak")
    ap.add_argument("--piece-hours", type=float, help="hours of this call, the soak resumed by the next")
    ap.add_argument("--fail-text", action="append", default=[],
                    help="a line the image prints when one of its programs dies (repeatable)")
    ap.add_argument("--out", default=os.path.join(ROOT, "target", "soak"))
    a = ap.parse_args()
    out = Path(a.out)
    out.mkdir(parents=True, exist_ok=True)
    serial = out / "serial.log"
    done = checkpoint.load(out)
    hours, last = checkpoint.plan(done, a.hours, a.piece_hours or a.hours)
    image_sha = checkpoint.sha256(a.image)
    if done and done["image"] != image_sha:
        sys.exit("soak: the image is not the one the earlier pieces ran")
    if not done:
        serial.write_text("")
    lines = (l.strip() for l in Path(a.steps).read_text().splitlines())
    steps = [l for l in lines if l and not l.startswith("#")]
    QMP.unlink(missing_ok=True)
    log = open(out / "soak.log", "a" if done else "w")

    def note(msg):
        print(msg, flush=True)
        log.write(msg + "\n")
        log.flush()

    before = (done or {}).get("hours", 0.0), (done or {}).get("cycles", 0)
    piece = (done or {}).get("pieces", 0) + 1
    note(f"image: {a.image} sha256 {image_sha}")
    note(f"load: {a.steps}, {len(steps)} steps a cycle; hours: {a.hours}; piece {piece}, {hours:.2f} h")
    note(f"start: {time.strftime('%Y-%m-%dT%H:%M:%SZ', time.gmtime())}")
    qemu = machine.start(Path(ROOT), a.image, out, serial, checkpoint.incoming(out) if done else [])
    verdict = line(False, before[0], before[1], "QEMU did not answer")
    try:
        q = Qmp(str(QMP), wait=600)
        if done:
            checkpoint.resume(q)
        text = lambda: serial.read_text(errors="replace")
        base = lambda q, s: step(q, s, out, str(serial))
        once = [] if done or not a.setup else [l.strip() for l in Path(a.setup).read_text().splitlines()]
        stuck = next((s for s in once if s and not s.startswith("#") and not base(q, s)), None)
        got = line(False, 0.0, 0, f"setup stopped at step {stuck!r}") if stuck else \
            soak(q, steps, fresh.step(base, text), text, hours, a.fail_text, note)
        h, c = (float(x) for x in re.search(r"hours=([\d.]+) cycles=(\d+)", got).groups())
        total = before[0] + h, before[1] + int(c)
        record = {"hours": total[0], "cycles": total[1], "pieces": piece, "image": image_sha}
        if not got.startswith("SOAK: PASS"):
            verdict = line(False, *total, got.split("FAIL ", 1)[1].split(";", 1)[0])
        elif last:
            verdict = line(True, *total)
        else:
            try:
                checkpoint.suspend(q, out)
                verdict = f"SOAK: PIECE {piece} done; hours={total[0]:.2f} of {a.hours} cycles={total[1]}"
            except SystemExit as e:
                verdict = line(False, *total, str(e))
        # A soak that failed stays failed: the next piece refuses to start.
        checkpoint.save(out, dict(record, failed=verdict) if verdict.startswith("SOAK: FAIL") else record)
        q.quit()
    finally:
        machine.stop(qemu)
    note(f"end: {time.strftime('%Y-%m-%dT%H:%M:%SZ', time.gmtime())}")
    note(verdict)
    return 0 if verdict.startswith(("SOAK: PASS", "SOAK: PIECE")) else 1


if __name__ == "__main__":
    sys.exit(main())
