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

"""nonos-keep-reboot: exit 0 only when a file kept on a boot behaves as the
boot's mode says: on an amnesic boot the keep is refused, the file is not on
the disk the boot left, and the next boot finds no such file; on a boot that
keeps, the keep is not refused, the file is on the disk, and the next boot
reads it back.

Each boot is the zero-state check's (boot.py): a live stick held at power
off, driven by steps in nonos-drive's words. The first boot walks setup in
the mode, writes this run's marker to /docs/keep-check from the Terminal,
keeps it there (nox keep) and powers off. The host then counts the marker on
the disk that boot left. The second boot starts from that disk, reaches the
Terminal and reads the file with CPython, whose output is on serial. Setup's
own fields are fixed words, so the marker is on the disk only as the file.
"""

import argparse
import shutil
import sys
from pathlib import Path

from . import leftovers
from .boot import ROOT, Boot
from .memscan import marker
from .runs import LEFT
from .script import drive, stop_for

STEPS = Path(__file__).resolve().parent / "steps"
MODES = {
    "amnesic": ("keep-amnesic-a.steps", "keep-amnesic-b.steps", False),
    "kept": ("keep-kept-a.steps", "keep-kept-b.steps", True),
}
REFUSED = "[VFS] refused persist: amnesic boot"
READ = "[KEEP-CHECK] "


def verdicts(kept, serial1, hits, serial2, secret):
    """[(what, got, want)] for a run in a mode that keeps (`kept`) or not."""
    return [
        ("the keep refused as an amnesic boot", REFUSED in serial1, not kept),
        ("the marker on the disk the boot left", hits, kept),
        ("the next boot read the file", f"{READ}{secret}" in serial2, kept),
        ("the next boot found no file", f"{READ}absent" in serial2, not kept),
    ]


def run(a, secret):
    first, second, kept = MODES[a.mode]
    b = Boot(a.image, a.out / "serial1.log", a.out / "qemu1.log", a.mem)
    try:
        drive(b.q, STEPS / first, secret, a.out, a.out / "serial1.log") or stop_for("a first-boot step")
        drive(b.q, STEPS / "off.steps", secret, a.out, a.out / "serial1.log") or stop_for("a power-off step")
        b.held(a.off_secs) or stop_for("the machine to power off")
    finally:
        b.stop()
    leftovers.said(a.out / "serial1.log", LEFT) or stop_for("power off to go through terminate")
    shutil.copyfile(ROOT / "target/qemu/stick.img", a.out / "boot1.img")
    hits = leftovers.disk_holds(a.out / "boot1.img", secret)
    b = Boot(a.out / "boot1.img", a.out / "serial2.log", a.out / "qemu2.log", a.mem)
    try:
        drive(b.q, STEPS / second, secret, a.out, a.out / "serial2.log") or stop_for("a second-boot step")
    finally:
        b.stop()
    text = lambda p: Path(p).read_text(errors="replace")
    return verdicts(kept, text(a.out / "serial1.log"), hits, text(a.out / "serial2.log"), secret)


def main():
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--image", type=Path, required=True)
    ap.add_argument("--out", type=Path, required=True)
    ap.add_argument("--mode", choices=list(MODES), required=True)
    ap.add_argument("--mem", default="3G")
    ap.add_argument("--off-secs", type=float, default=180)
    a = ap.parse_args()
    a.out.mkdir(parents=True, exist_ok=True)
    secret = marker()
    print(f"[KEEP-TEST] {a.mode}: this run's marker: {secret}", flush=True)
    bad = []
    for what, got, want in run(a, secret):
        ok = bool(got) == want
        print(f"[KEEP-TEST] {what}: {got} ({'as it must be' if ok else 'WRONG'})", flush=True)
        bad.extend([] if ok else [what])
    print(f"[KEEP-TEST] {a.mode}: {'PASS' if not bad else 'FAIL: ' + ', '.join(bad)}", flush=True)
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main())
