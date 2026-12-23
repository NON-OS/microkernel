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
"""The results of a sel4bench boot, read from its serial line: the JSON it
prints between `JSON OUTPUT` and `END JSON OUTPUT`, one object a benchmark
with a row of statistics for each case (for the IPC benchmark, one row a
function and direction). Rows are named by their fields that are not
statistics, so a row reads the same on every boot. Figures are cycles, as
sel4bench reports them."""

import json

START, END = "JSON OUTPUT", "END JSON OUTPUT"
STATS = {"Min", "Max", "Mean", "Stddev", "Variance", "Mode", "Median", "1st quantile",
         "3rd quantile", "Samples", "Raw results"}


# What the seL4 kernel prints when it cannot go on: a processor feature its
# configuration needs and the processor lacks, a failed boot, a call to
# fail or a failed assertion, and the halt that follows each.
STOPS = ("not supported by the processor", "failed for some reason", "seL4 called fail",
         "seL4 failed assertion", "halting...", "Halting...")


def stopped(serial):
    """The first line of `serial` that says the kernel stopped, or None."""
    for line in serial.splitlines():
        if any(s in line for s in STOPS):
            return line.strip()
    return None


def results(serial):
    """{(benchmark, row name): median cycles} of one boot; {} when the boot
    printed no complete JSON block. Anything in the block not in the shape
    sel4bench prints, a row that is not an object or a median that is not
    a number, is left out rather than read. A log with CRLF line ends, as
    a serial line sends them, reads the same as one with LF."""
    serial = serial.replace("\r\n", "\n")
    start, end = serial.find(START + "\n"), serial.find(END)
    if start < 0 or end < start:
        return {}
    try:
        sets = json.loads(serial[start + len(START) + 1:end])
    except ValueError:
        return {}
    out = {}
    for s in sets if isinstance(sets, list) else []:
        rows = s.get("Results") if isinstance(s, dict) else None
        for row in rows if isinstance(rows, list) else []:
            median = row.get("Median") if isinstance(row, dict) else None
            if isinstance(median, (int, float)) and not isinstance(median, bool):
                name = ", ".join(f"{k} {row[k]}" for k in row if k not in STATS)
                out[(str(s.get("Benchmark", "?")), name)] = median
    return out


def table(boots):
    """Per benchmark row: the boots that gave it, and the median of the
    per-boot medians with their range, in cycles."""
    rows = {}
    for b in boots:
        for key, median in b.items():
            rows.setdefault(key, []).append(median)
    out = ["| Benchmark | Case | Boots | Median cycles, median (range) |", "|---|---|---|---|"]
    for (bench, name), v in sorted(rows.items()):
        v = sorted(v)
        out.append(f"| {bench} | {name or 'all'} | {len(v)} of {len(boots)} | "
                   f"{v[len(v) // 2]:.0f} ({v[0]:.0f}-{v[-1]:.0f}) |")
    return "\n".join(out) + "\n"
