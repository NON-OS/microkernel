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
"""The CMP-NET table from the lines of a run, one row per client: the
bootstrap seconds, median and range over the runs; the time to first byte
of the fetches, p50 and p90 by the index rule of the kernel latency
figures; the rate, median and range; and every fetch or bootstrap that
failed, counted, never dropped. The live network varies from hour to
hour, so the range is part of the figure."""

import os
import re

NUM = r"(\d+(?:\.\d+)?)"
BOOT = re.compile(rf"^NET (\w+) bootstrap_s={NUM}$")
FETCH = re.compile(rf"^NET (\w+) fetch ttfb_ms={NUM} mib_s={NUM} bytes=(\d+)$")
FAIL = re.compile(r"^NET (\w+) .*FAIL")


def spread(v):
    v = sorted(v)
    return (v[len(v) // 2], v[len(v) * 9 // 10]) if v else (None, None)


def span(v):
    return f"{spread(v)[0]:.1f} ({min(v):.1f}-{max(v):.1f})" if v else "none"


def table(lines):
    rows = {}
    for line in lines:
        line = line.strip()
        if m := BOOT.match(line):
            rows.setdefault(m[1], ([], [], [], [0]))[0].append(float(m[2]))
        elif m := FETCH.match(line):
            r = rows.setdefault(m[1], ([], [], [], [0]))
            r[1].append(float(m[2]))
            r[2].append(float(m[3]))
        elif m := FAIL.match(line):
            rows.setdefault(m[1], ([], [], [], [0]))[3][0] += 1
    out = ["| Client | Bootstrap s, median (range) | Time to first byte ms, p50 / p90 | "
           "MiB/s, median (range) | Fetches | Failed |", "|---|---|---|---|---|---|"]
    for client, (boot, ttfb, rate, failed) in sorted(rows.items()):
        p50, p90 = spread(ttfb)
        first = f"{p50:.0f} / {p90:.0f}" if ttfb else "none"
        out.append(f"| {client} | {span(boot)} | {first} | {span(rate)} | {len(ttfb)} | {failed[0]} |")
    return "\n".join(out) + "\n"


def write(out, head, lines, done):
    """OUT/summary.md: `head`, how far the run got, and the table so far.
    A run writes it after each client run, so one stopped by a time cap
    still leaves the table of what it measured."""
    with open(os.path.join(out, "summary.md"), "w") as f:
        f.write(f"# CMP-NET run\n\n{head}- measured: {done}\n\n{table(lines)}")
