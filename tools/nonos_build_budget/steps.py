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
"""The [STEP] lines of a build log as one table: each step, how far the disk
grew in it, and the peak the disk had reached once it ended, counted from
the start of the build. It only reads the log.

    python3 -m nonos_build_budget.steps BUILD.LOG   (or - for stdin)

A step's growth is net: the disk it used and gave back inside the step is
not in it, so the peak of the table is the highest the disk stood at any
step's end. The [BUDGET] line, when the log has one, is the peak sampled
all through the build, and the table ends with it.

Each tool that prints steps (the first word: seal, dev-image) gets a table
of its own, since a step of one can hold the steps of another (dev-image
seal holds the six of the seal) and one sum would count them twice. A step
name its run already printed starts a new run of that tool, from zero."""

import re
import sys

STEP = re.compile(r"\[STEP\] (?P<name>.+?) wall=(?P<wall>[0-9.]+)s disk=(?P<disk>[+-][0-9.]+)GB")
BUDGET = re.compile(r"\[BUDGET\] wall=(?P<wall>[0-9.]+)s peak=(?P<rss>[0-9.]+)GiB disk=(?P<disk>[0-9.]+)GB")


def parse(text):
    """([(tool, [(name, wall, growth)])] in the order the runs began,
    [(wall, rss, disk)] of the [BUDGET] lines)."""
    runs, budgets, last = [], [], {}
    for line in text.splitlines():
        m = STEP.search(line)
        if m:
            tool = m["name"].split()[0]
            run = last.get(tool)
            if run is None or any(n == m["name"] for n, _, _ in run[1]):
                run = (tool, [])
                runs.append(run)
                last[tool] = run
            run[1].append((m["name"], float(m["wall"]), float(m["disk"])))
            continue
        m = BUDGET.search(line)
        if m:
            budgets.append((float(m["wall"]), float(m["rss"]), float(m["disk"])))
    return runs, budgets


def rows(steps):
    """[(name, wall, growth, total after, peak so far)] of one build."""
    out, total, peak = [], 0.0, 0.0
    for name, wall, grew in steps:
        total += grew
        peak = max(peak, total)
        out.append((name, wall, grew, total, peak))
    return out


def table(text):
    runs, budgets = parse(text)
    if not runs:
        return "No [STEP] lines in the log.\n"
    out, seen = [], {}
    for tool, steps in runs:
        seen[tool] = seen.get(tool, 0) + 1
        out.append(f"{tool}, run {seen[tool]}\n")
        out.append("| step | wall | growth | disk after | peak |")
        out.append("|---|---:|---:|---:|---:|")
        r = rows(steps)
        for name, wall, grew, total, peak in r:
            out.append(f"| {name} | {wall:.1f}s | {grew:+.2f} GB | {total:.2f} GB | {peak:.2f} GB |")
        big = max(r, key=lambda x: x[2])
        out.append(f"| all {len(r)} steps | {sum(x[1] for x in r):.1f}s | {r[-1][3]:+.2f} GB | {r[-1][3]:.2f} GB | {r[-1][4]:.2f} GB |")
        out.append("")
        out.append(f"Largest step: {big[0]}, {big[2]:+.2f} GB.")
        out.append("")
    for wall, rss, disk in budgets:
        out.append(f"[BUDGET] sampled peak: disk {disk:.2f} GB, memory {rss:.2f} GiB, wall {wall:.1f}s.")
    return "\n".join(out).rstrip("\n") + "\n"


def main(argv=None):
    argv = sys.argv[1:] if argv is None else argv
    if len(argv) != 1:
        print(__doc__.splitlines()[0], file=sys.stderr)
        print("usage: python3 -m nonos_build_budget.steps BUILD.LOG|-", file=sys.stderr)
        return 2
    if argv[0] == "-":
        text = sys.stdin.read()
    else:
        with open(argv[0], encoding="utf-8", errors="replace") as f:
            text = f.read()
    sys.stdout.write(table(text))
    return 0


if __name__ == "__main__":
    sys.exit(main())
