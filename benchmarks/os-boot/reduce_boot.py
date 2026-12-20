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

"""Reduces the boot runs of both kernels to the O-K2 and O-K6 figures.

Each kernel is a directory of runs: one JSON line from city_time.py per boot
(boot-N.json) and, for Linux, the serial log of that boot (boot-N.serial.log)
holding the memory line linux_desktop_mark.sh writes. The NONOS memory figure
is read off the Terminal memory panel and given with --nonos-mem-kib. Times
are the median and maximum of city_lit_s; a boot that never lit is counted and
named, never left out, since dropping it would flatter the median."""

import argparse
import glob
import json
import os
import re
import sys

MEM = re.compile(r"city-mem-in-use-kib (\d+) total-kib (\d+)")


def boots(d):
    """[(name, city_lit_s or None)] in run order."""
    out = []
    paths = glob.glob(os.path.join(d, "boot-*.json"))
    for path in sorted(paths, key=lambda p: int(re.findall(r"\d+", os.path.basename(p))[0])):
        try:
            with open(path, encoding="utf-8") as f:
                lit = json.load(f).get("city_lit_s")
        except (OSError, ValueError):
            lit = None
        out.append((os.path.basename(path), lit))
    return out


def memory(d):
    """Memory in use from the last Linux serial line that carries it, in KiB."""
    found = None
    for path in sorted(glob.glob(os.path.join(d, "boot-*.serial.log"))):
        with open(path, encoding="utf-8", errors="replace") as f:
            for m in MEM.finditer(f.read()):
                found = (int(m[1]), int(m[2]))
    return found


def summary(runs):
    lit = sorted(x for _, x in runs if x is not None)
    return {
        "boots": len(runs),
        "never_lit": [n for n, x in runs if x is None],
        "median_s": lit[(len(lit) - 1) // 2] if lit else None,
        "max_s": lit[-1] if lit else None,
    }


def reduce(nonos_dir, linux_dir, nonos_mem_kib):
    nonos, linux = summary(boots(nonos_dir)), summary(boots(linux_dir))
    nonos["mem_in_use_kib"] = nonos_mem_kib
    mem = memory(linux_dir)
    linux["mem_in_use_kib"], linux["mem_total_kib"] = mem if mem else (None, None)
    ok2 = nonos["boots"] > 0 and not nonos["never_lit"] and nonos["max_s"] < 15.0
    return {"O-K2": "passed" if ok2 else "failing", "nonos": nonos, "linux": linux}


def main(argv):
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("nonos", help="directory of NONOS boot-N.json runs")
    ap.add_argument("linux", help="directory of Linux boot-N.json and boot-N.serial.log runs")
    ap.add_argument("--nonos-mem-kib", type=int, help="in use, from the Terminal memory panel")
    a = ap.parse_args(argv)
    json.dump(reduce(a.nonos, a.linux, a.nonos_mem_kib), sys.stdout, indent=2)
    sys.stdout.write("\n")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
