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
"""The soak loop: the steps of the load, cycle after cycle, until the
hours are up or something fails. After each cycle the new part of the
serial log is read for crash lines (judge.py) and QEMU is asked whether
the guest still runs; once a minute or so a progress line goes to the
log, so a run that ends early shows how far it got."""

import time

from judge import crashes, line


def soak(q, steps, step, serial, hours, extra=(), log=print, clock=time.monotonic):
    """Run the load until `hours` pass; the SOAK line. `step(q, s)` takes one
    step and says whether it happened; `serial` returns the log so far."""
    if not steps:
        return line(False, 0.0, 0, "the load has no steps")
    start, seen, cycles, noted = clock(), 0, 0, clock()
    while True:
        elapsed = (clock() - start) / 3600
        if elapsed >= hours:
            return line(True, elapsed, cycles)
        for s in steps:
            if not step(q, s):
                return line(False, (clock() - start) / 3600, cycles,
                            f"cycle {cycles + 1} stopped at step {s!r}")
        cycles += 1
        # Only whole lines: a line still being written is read next cycle,
        # so a marker is never split across two reads.
        text = serial()
        cut = text.rfind("\n") + 1
        bad = crashes(text[seen:cut], extra)
        seen = max(seen, cut)
        if bad:
            return line(False, (clock() - start) / 3600, cycles, f"crash: {bad[0].strip()}")
        status = q.cmd("query-status").get("return", {}).get("status")
        if status != "running":
            return line(False, (clock() - start) / 3600, cycles, f"QEMU status {status!r}")
        if clock() - noted >= 60:
            noted = clock()
            log(f"soak: cycle {cycles}, {(noted - start) / 3600:.2f} h")
