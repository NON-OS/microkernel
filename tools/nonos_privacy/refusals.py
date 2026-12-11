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
"""PV5: every refusal is logged. The attack suite report
(tools/nonos-selftest, target/selftest/report.txt) gives each attempt the
kernel line for it, or `kernel: no line; the refusal is the errno` when the
kernel said nothing. A refusal the person cannot see in the log fails the row,
and an attempt that escaped fails it outright."""

import os
import re

from . import evidence

ATTEMPT = re.compile(r"^attempt (\S+) (refused|ESCAPED|escaped)[:,]? ?(.*)$")
SILENT = "no line"


def attempts(lines):
    """(row, outcome, what, kernel line or None), one per attempt."""
    found, i = [], 0
    while i < len(lines):
        m = ATTEMPT.match(lines[i])
        if m:
            nxt = lines[i + 1] if i + 1 < len(lines) else ""
            kernel = nxt.strip()[len("kernel:"):].strip() if nxt.strip().startswith("kernel:") else None
            found.append((m.group(1), m.group(2).lower(), m.group(3), kernel))
        i += 1
    return found


def findings(found):
    for row, outcome, what, kernel in found:
        if outcome == "escaped":
            yield f"ESCAPED {row}: {what}"
        elif kernel is None or kernel.startswith(SILENT):
            yield f"unlogged {row}: {what}"


def add(sub):
    p = sub.add_parser("pv5", help="every refusal is in the kernel's log")
    p.add_argument("report", nargs="?", default=str(evidence.ROOT / "target/selftest/report.txt"))
    p.add_argument("--out", help="write pv5.json here")
    p.set_defaults(func=run)


def run(a):
    try:
        with open(a.report, encoding="utf-8", errors="replace") as f:
            lines = f.read().splitlines()
    except OSError as e:
        print(f"[pv5] cannot read {a.report}: {e.strerror}")
        return 2
    found = attempts(lines)
    if not found:
        print(f"[pv5] {a.report} names no attempt")
        return 2
    bad = list(findings(found))
    for line in bad:
        print(f"[pv5] {line}")
    verdict = "FAIL" if bad else "PASS"
    print(f"[pv5] {verdict}: {len(found)} attempts, {len(found) - len(bad)} logged, {len(bad)} not")
    if a.out:
        evidence.record(a.out, "PV5", verdict, report=os.path.abspath(a.report),
                        attempts=len(found), unlogged=len(bad))
    return 1 if bad else 0
