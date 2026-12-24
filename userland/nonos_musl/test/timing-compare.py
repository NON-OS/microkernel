#!/usr/bin/env python3
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""The lines of nonos/user_timing from two boots, side by side.

    python3 userland/nonos_musl/test/timing-compare.py BEFORE.log AFTER.log

Each log is a serial log of a boot that ran timing.steps. For each call
timed in both, it prints the median and the 99th percentile of each boot
and how far the second moved from the first, in percent. It exits 1 when
either log has no line of a call the other has, so a boot that never
reached the test is not read as one that changed nothing.
"""
import re
import sys

LINE = re.compile(r"nonos/user_timing: (?P<call>.+?) median (?P<p50>\d+) ns p99 (?P<p99>\d+) ns over (?P<n>\d+)")


def read(text):
    """{call: (median, p99)} of a serial log; the last line of a call wins."""
    out = {}
    for line in text.replace("\r", "").splitlines():
        m = LINE.search(line)
        if m:
            out[m["call"]] = (int(m["p50"]), int(m["p99"]))
    return out


def moved(before, after):
    """How far `after` moved from `before`, in percent, or None from zero."""
    return None if before == 0 else 100.0 * (after - before) / before


def table(before, after):
    """The rows of the comparison, and the calls only one boot timed."""
    rows, lone = [], sorted(set(before) ^ set(after))
    for call in sorted(set(before) & set(after)):
        (b50, b99), (a50, a99) = before[call], after[call]
        rows.append((call, b50, a50, moved(b50, a50), b99, a99, moved(b99, a99)))
    return rows, lone


def pct(v):
    return "   n/a" if v is None else f"{v:+6.1f}%"


def main(argv):
    if len(argv) != 3:
        sys.stderr.write(__doc__)
        return 2
    with open(argv[1], errors="replace") as f:
        before = read(f.read())
    with open(argv[2], errors="replace") as f:
        after = read(f.read())
    rows, lone = table(before, after)
    print(f"{'call':32} {'median':>16} {'moved':>7}   {'p99':>16} {'moved':>7}")
    for call, b50, a50, m50, b99, a99, m99 in rows:
        print(f"{call:32} {b50:>7} -> {a50:>6} {pct(m50)}   {b99:>7} -> {a99:>6} {pct(m99)}")
    for call in lone:
        print(f"{call}: timed in only one boot", file=sys.stderr)
    return 1 if lone or not rows else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
