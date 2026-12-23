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
"""The desktop on the slowest machine it meets: one core and a plain
framebuffer, no GPU. Boots the image with tools/nonos-drive on that machine,
runs benchmarks/desktop/drag-trace.steps (Calculator opened,
dragged, made full screen and back, closed, with the compositor's frame
trace on), and reads the `[FTRACE]` rows the compositor prints for each
frame it hands out: the median and 99th percentile of each stage, and the
stage that takes the most of a frame. Writes one line to
OUT/desktop-one-core.txt and prints it:

    DESKTOP-ONE-CORE: PASS frames=<n> frame_ms=<p50>/<p99> slowest=<stage> <stage>_ms=<p50>/<p99> ...
    DESKTOP-ONE-CORE: FAIL <why>

    python3 benchmarks/desktop/one_core.py --image IMG [--out target/desktop-one-core]"""

import argparse
import os
import re
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.normpath(os.path.join(HERE, "..", ".."))
sys.path.insert(0, os.path.join(ROOT, "tools"))

from nonos_test_image.judge import verdict  # noqa: E402

STEPS = "benchmarks/desktop/drag-trace.steps"
# One core, and ramfb in virtio-vga's place (tools/nonos_qemu/lane_devices.py).
MACHINE = ["--qemu-arg=--smp=1", "--qemu-arg=--lane", "--qemu-arg=gpu=gop-only"]
PASS = [
    r"regex:\[WIN-OPEN\] Calculator opened: pid [0-9]+ window [0-9]+ at ",
    "line:[WIN-CLOSE] Calculator closed: pid ",
    "none:[APP-FAIL]",
    "none:[PANIC]",
    "none:panicked at",
]
# The compositor's row: frame,ready_ns,wake_ns,damage_ns,composite_ns,
# flip_ns,total_ns,rects,pixels (compositor frame_pacer/trace/line.rs); an
# empty field is a stage the frame did not have.
ROW = re.compile(r"\[FTRACE\] (\d+),(\d*),(\d*),(\d+),(\d+),(\d+),(\d+),(\d+),(\d+)\s*$", re.M)
STAGES = ("ready", "wake", "damage", "composite", "flip")
# Fewer frames than this say little about a spread.
LEAST = 30


def rows(log):
    """Each frame of the trace as {stage: ns, "total": ns, "pixels": n}."""
    out = []
    for m in ROW.finditer(log):
        f = {name: int(v) for name, v in zip(STAGES, m.groups()[1:6]) if v != ""}
        f["total"] = int(m.group(7))
        f["pixels"] = int(m.group(9))
        out.append(f)
    return out


def spread(values):
    """The median and the 99th percentile of `values`, which is not empty."""
    s = sorted(values)
    return s[len(s) // 2], s[min(len(s) - 1, len(s) * 99 // 100)]


def ms(ns):
    return f"{ns / 1e6:.2f}"


def judge(log):
    """The line a run's serial log earns."""
    ok, why = verdict(PASS, log)
    if not ok:
        return f"DESKTOP-ONE-CORE: FAIL {why}"
    frames = rows(log)
    if len(frames) < LEAST:
        return f"DESKTOP-ONE-CORE: FAIL {len(frames)} [FTRACE] frames, fewer than {LEAST}"
    total = spread([f["total"] for f in frames])
    parts, share = [], {}
    for stage in STAGES:
        had = [f[stage] for f in frames if stage in f]
        if not had:
            continue
        p50, p99 = spread(had)
        share[stage] = sum(had)
        parts.append(f"{stage}_ms={ms(p50)}/{ms(p99)}")
    slowest = max(share, key=share.get)
    return (f"DESKTOP-ONE-CORE: PASS frames={len(frames)} frame_ms={ms(total[0])}/{ms(total[1])} "
            f"slowest={slowest} " + " ".join(parts))


def main():
    ap = argparse.ArgumentParser(description=__doc__.split("\n", 1)[0])
    ap.add_argument("--image", required=True)
    ap.add_argument("--out", default=os.path.join(ROOT, "target", "desktop-one-core"))
    a = ap.parse_args()
    os.makedirs(a.out, exist_ok=True)
    drive = [os.path.join(ROOT, "tools", "nonos-drive"), "--image", a.image, "--out", a.out, *MACHINE,
             "--steps", os.path.join(ROOT, STEPS)]
    ran = subprocess.run(drive, cwd=ROOT)
    log = os.path.join(a.out, "serial.log")
    text = open(log, errors="replace").read() if os.path.exists(log) else ""
    line = judge(text) if text else f"DESKTOP-ONE-CORE: FAIL no serial log (nonos-drive exit {ran.returncode})"
    with open(os.path.join(a.out, "desktop-one-core.txt"), "w") as f:
        f.write(line + "\n")
    print(line)
    return 0 if " PASS " in line else 1


if __name__ == "__main__":
    sys.exit(main())
