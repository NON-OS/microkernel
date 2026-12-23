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
"""The CMP-APP run on NONOS: the one test image (make test-image) booted
fresh for each repetition, as the GNOME side is, walked to the Terminal
console by the walk the rows of the test image share
(benchmarks/soak/setup.steps), then every app of nonos.py opened and closed
in turn. The summary is the table of the GNOME side (summary.py): each figure
with its median and range over the repetitions, and a walk that stopped
counted.

    make test-image
    python3 benchmarks/app-start/nonos_run.py --image IMG [--reps 5] [--out DIR]"""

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
# Last: this directory has a run.py and a steps.py of its own, and the
# drive imports those of the installer tests.
sys.path.append(HERE)

import nonos  # noqa: E402
from summary import table  # noqa: E402
from nonos_drive import machine  # noqa: E402
from nonos_drive.step import run as drive_step  # noqa: E402
from qmp import Qmp  # noqa: E402

QMP = Path(ROOT) / "target/qemu/qmp.sock"
SETUP = Path(HERE).parent / "soak" / "setup.steps"


def steps(path):
    return [l.strip() for l in path.read_text().splitlines() if l.strip() and not l.strip().startswith("#")]


def one(image, out):
    """The figures of one boot, with where the walk stopped, if it did."""
    out.mkdir(parents=True, exist_ok=True)
    serial = out / "serial.log"
    serial.write_text("")
    QMP.unlink(missing_ok=True)
    qemu = machine.start(Path(ROOT), image, out, serial, [])
    try:
        q = Qmp(str(QMP), wait=600)
        step = lambda s: drive_step(q, s, out, str(serial))
        stuck = next((s for s in steps(SETUP) if not step(s)), None)
        if stuck:
            return [], f"the setup, at step {stuck!r}"
        figures, stopped = nonos.walk(step, lambda: serial.read_text(errors="replace"))
        q.quit()
        return figures, stopped
    finally:
        machine.stop(qemu)


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__.split("\n", 1)[0])
    ap.add_argument("--image", required=True)
    ap.add_argument("--reps", type=int, default=5)
    ap.add_argument("--out", default=os.path.join(ROOT, "target", "app-start-nonos"))
    a = ap.parse_args(argv)
    out = Path(a.out)
    with open(a.image, "rb") as f:
        sha = hashlib.file_digest(f, "sha256").hexdigest()
    head = (f"- date: {time.strftime('%Y-%m-%dT%H:%M:%SZ', time.gmtime())}\n- image: {a.image} sha256 {sha}\n"
            f"- figure: Return at the console to the first frame the app says, polled every {nonos.POLL_S} s\n")
    runs = []
    for i in range(a.reps):
        figures, stopped = one(a.image, out / f"rep{i + 1}")
        runs.append((figures, [] if stopped is None else [f"stopped at {stopped}"]))
        print(f"app-start: repetition {i + 1}: {runs[-1]}", flush=True)
        with open(out / "summary.md", "w") as f:
            f.write(f"# CMP-APP run, NONOS\n\n{head}\n{table(runs, a.reps)}")
    print(table(runs, a.reps))
    return 0


if __name__ == "__main__":
    sys.exit(main())
