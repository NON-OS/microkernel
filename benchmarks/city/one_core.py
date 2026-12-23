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
"""The City on the slowest machine it meets: one core and a plain
framebuffer, no GPU. Boots the image with tools/nonos-drive on that machine,
runs userland/city_proofs/boot/city-run.steps (the City from a clean start,
five minutes of play, then closed), and judges the serial log with the pass
lines of the test image's rows (tools/nonos_test_image/judge.py). Writes one
line to OUT/city-one-core.txt and prints it:

    CITY-ONE-CORE: PASS paint_fps=<f> at <w>x<h>
    CITY-ONE-CORE: FAIL <why>

    python3 benchmarks/city/one_core.py --image IMG [--out target/city-one-core]"""

import argparse
import os
import re
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.normpath(os.path.join(HERE, "..", ".."))
sys.path.insert(0, os.path.join(ROOT, "tools"))

from nonos_test_image.judge import verdict  # noqa: E402

STEPS = "userland/city_proofs/boot/city-run.steps"
# One core, and ramfb in virtio-vga's place (tools/nonos_qemu/lane_devices.py).
MACHINE = ["--qemu-arg=--smp=1", "--qemu-arg=--lane", "--qemu-arg=gpu=gop-only"]
PASS = [
    "line:[APP] City: first frame at",
    r"regex:\[CITY-FT\] .*paint_fps=",
    "line:[WIN-CLOSE] City closed: pid ",
    "none:[APP-FAIL]",
    "none:[PANIC]",
    "none:panicked at",
]
FT = re.compile(r"\[CITY-FT\] .*?paint_fps=(\S+) at (\d+x\d+)")


def judge(log):
    """The line a run's serial log earns."""
    ok, why = verdict(PASS, log)
    if not ok:
        return f"CITY-ONE-CORE: FAIL {why}"
    fps, size = FT.findall(log)[-1]
    return f"CITY-ONE-CORE: PASS paint_fps={fps} at {size}"


def main():
    ap = argparse.ArgumentParser(description=__doc__.split("\n", 1)[0])
    ap.add_argument("--image", required=True)
    ap.add_argument("--out", default=os.path.join(ROOT, "target", "city-one-core"))
    a = ap.parse_args()
    os.makedirs(a.out, exist_ok=True)
    drive = [os.path.join(ROOT, "tools", "nonos-drive"), "--image", a.image, "--out", a.out, *MACHINE,
             "--steps", os.path.join(ROOT, STEPS)]
    ran = subprocess.run(drive, cwd=ROOT)
    log = os.path.join(a.out, "serial.log")
    text = open(log, errors="replace").read() if os.path.exists(log) else ""
    line = judge(text) if text else f"CITY-ONE-CORE: FAIL no serial log (nonos-drive exit {ran.returncode})"
    with open(os.path.join(a.out, "city-one-core.txt"), "w") as f:
        f.write(line + "\n")
    print(line)
    return 0 if " PASS " in line else 1


if __name__ == "__main__":
    sys.exit(main())
