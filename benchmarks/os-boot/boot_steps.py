#!/usr/bin/env python3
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
"""Time boots of one image to the first lit desktop frame, and where the time
goes: the clock of city_time.py around each boot, and the kernel's boot
marks (`[BENCH] <uptime ms> <event>`, sys::bench::mark) read from the part of
the serial log each boot wrote.

    python3 benchmarks/os-boot/boot_steps.py --serial target/qemu/serial.log \\
        --shot <out>/city.ppm [--runs 5] -- <the boot command>

Prints one JSON line per boot, then the median city_lit_s, each step between
two consecutive marks with its median milliseconds, slowest first, and
`BOOT: median <s> s over <n> runs; slowest step <from> -> <to> <ms> ms`.
Exits 1 when a boot never lit, since a median without it would flatter."""

import argparse
import json
import os
import re
import statistics
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
MARK = re.compile(r"\[BENCH\] (\d+) ([A-Za-z0-9_:.-]+)")


def marks(text):
    """[(uptime ms, event)] of the boot marks in `text`, in the order printed."""
    return [(int(ms), ev) for ms, ev in MARK.findall(text)]


def steps(ms):
    """{"from -> to": ms} between consecutive marks; a step seen twice keeps
    the first, so a mark printed again later does not stand for a boot step."""
    out = {}
    for (t0, a), (t1, b) in zip(ms, ms[1:]):
        out.setdefault(f"{a} -> {b}", max(0, t1 - t0))
    return out


def reduce(runs):
    """(median city_lit_s or None, [(step, median ms)] slowest first, unlit)
    of runs, each {"city_lit_s": float or None, "steps": {step: ms}}. A step
    is given the median of the runs that printed it."""
    lit = [r["city_lit_s"] for r in runs if r["city_lit_s"] is not None]
    unlit = len(runs) - len(lit)
    every = {}
    for r in runs:
        for k, v in r["steps"].items():
            every.setdefault(k, []).append(v)
    ranked = sorted(((k, statistics.median(v)) for k, v in every.items()), key=lambda kv: (-kv[1], kv[0]))
    return (statistics.median(lit) if lit else None), ranked, unlit


def line(median, ranked, n, unlit):
    if median is None or unlit:
        return f"BOOT: FAIL {unlit} of {n} runs never lit"
    slow = f"; slowest step {ranked[0][0]} {ranked[0][1]:.0f} ms" if ranked else "; no boot marks"
    return f"BOOT: median {median:.2f} s over {n} runs{slow}"


def one(serial, shot, cmd):
    start = os.path.getsize(serial) if os.path.exists(serial) else 0
    p = subprocess.run([sys.executable, os.path.join(HERE, "city_time.py"), "--serial", serial,
                        "--shot", shot, "--", *cmd], capture_output=True, text=True)
    try:
        out = json.loads(p.stdout)
    except json.JSONDecodeError:
        out = {"city_lit_s": None, "verdict": "no clock line"}
    with open(serial, "rb") as f:
        f.seek(start)
        text = f.read().decode(errors="replace")
    out["steps"] = steps(marks(text))
    return out


def main(argv):
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("--serial", required=True)
    ap.add_argument("--shot", required=True)
    ap.add_argument("--runs", type=int, default=5)
    ap.add_argument("cmd", nargs=argparse.REMAINDER, help="-- then the boot command")
    a = ap.parse_args(argv)
    cmd = a.cmd[1:] if a.cmd[:1] == ["--"] else a.cmd
    if not cmd:
        ap.error("no boot command after --")
    runs = []
    for _ in range(a.runs):
        r = one(a.serial, a.shot, cmd)
        print(json.dumps(r, sort_keys=True), flush=True)
        runs.append(r)
    median, ranked, unlit = reduce(runs)
    for k, v in ranked:
        print(f"step {v:8.0f} ms  {k}")
    print(line(median, ranked, len(runs), unlit))
    return 1 if unlit or median is None else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
