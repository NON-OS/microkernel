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

"""Reduces the probe lines of both kernels to one table per row.

Reads Linux lines from run_linux.sh and the table the NONOS terminal `bench`
builtin prints, captured from serial or typed out of a screenshot. Each run
already holds its own nearest-rank percentiles, so across runs this reports
the median of the per-run p50 and of the per-run p99, plus the worst p99. It
never pools percentiles into a new one: that figure would not be measured."""

import json
import re
import sys

# Row, the NONOS probe, the Linux probe that answers the same question.
PAIRS = (("O-K3", "syscall", "syscall"), ("O-K4", "ipc", "pipe"), ("O-K5", "switch", "switch"))

LINUX = re.compile(r"^linux (\w+)\s+n=(\d+) p50=(\d+) p95=(\d+) p99=(\d+) max=(\d+)")
NONOS = re.compile(r"^(syscall|clock|yield|ipc|switch)\s+(\d+)\s+(\d+)\s+(\d+)\s+(\d+)\s*$")


def parse(lines):
    """{(kernel, probe): [(p50, p99), ...]} in the order the runs appear."""
    runs = {}
    for line in lines:
        line = line.strip()
        m = LINUX.match(line)
        if m:
            runs.setdefault(("linux", m[1]), []).append((int(m[3]), int(m[5])))
            continue
        m = NONOS.match(line)
        if m:
            runs.setdefault(("nonos", m[1]), []).append((int(m[2]), int(m[4])))
    return runs


def median(values):
    s = sorted(values)
    return s[(len(s) - 1) // 2] if s else None


def reduce(runs):
    table = []
    for row, ours, theirs in PAIRS:
        entry = {"row": row}
        for kernel, probe in (("nonos", ours), ("linux", theirs)):
            got = runs.get((kernel, probe), [])
            entry[kernel] = {
                "probe": probe,
                "runs": len(got),
                "p50_cycles": median([a for a, _ in got]),
                "p99_cycles": median([b for _, b in got]),
                "worst_p99_cycles": max((b for _, b in got), default=None),
            }
        table.append(entry)
    return table


def main(argv):
    if len(argv) < 2:
        raise SystemExit("usage: reduce.py <capture> [<capture> ...]")
    lines = []
    for path in argv[1:]:
        with open(path, encoding="utf-8", errors="replace") as f:
            lines.extend(f.read().splitlines())
    json.dump(reduce(parse(lines)), sys.stdout, indent=2)
    sys.stdout.write("\n")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
