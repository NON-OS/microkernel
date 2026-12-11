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
"""The Linux start figure, read from the lines of the kernel.

Under nonos-launch-trace the kernel writes one `[LAUNCH]` line for a launch
that ends before its first frame, with its status and the clock at its spawn
call and at its exit, in nanoseconds
(src/kernel_core/process_spawn/capsule_spawn/launch_trace/line.rs):

  [LAUNCH] app.linux.term pid=41 cert=400 ... end=exit status=0 spawn_ns=5000000 exit_ns=9250000

The Terminal `linux` command starts the Linux personality in the
`app.linux.term` role (src/userspace/capsule_linux/roles.rs), so each such
line with status 0 is one `linux true` from the spawn call to its end.

A launch that reaches its first frame ends its line `total=<us> end=frame`
instead, `total` from the spawn call to the frame: the start of an app as a
person sees it, the first_frame figures."""

import re

NAME = "app.linux.term"
FIGURE = "linux_start_true"
FIRST = "first_frame"
EXIT = re.compile(r"\[LAUNCH\] (\S+) pid=\d+ .* end=exit status=(-?\d+|-) "
                  r"spawn_ns=(\d+) exit_ns=(\d+)\s*$")
FRAMED = re.compile(r"\[LAUNCH\] (\S+) pid=\d+ .* total=(\d+) end=frame\s*$")


def ended(text, name=NAME):
    """(status, ms from spawn to exit) of each launch of `name` that ended
    before a frame, in order; the status is a string, `-` for a kill."""
    out = []
    for raw in text.splitlines():
        m = EXIT.search(raw)
        if m and m.group(1) == name:
            out.append((m.group(2), (int(m.group(4)) - int(m.group(3))) / 1e6))
    return out


def percentile(ordered, p):
    """The probe rank (userland/capsule_records/src/stats.rs): the
    ceil(p% of n)-th smallest, so p100 is the largest."""
    return ordered[-(-p * len(ordered) // 100) - 1]


def figure(text):
    """The figure over this boot runs that ended with status 0, as the
    probe gives a spread: its value is the p50. None with no such run."""
    return spread(t for status, t in ended(text) if status == "0")


def framed(text):
    """(name, ms from spawn to first frame) of each launch that drew one."""
    return [(m.group(1), int(m.group(2)) / 1e3)
            for m in map(FRAMED.search, text.splitlines()) if m]


def starts(text):
    """`first_frame.<name>`: each name that drew a first frame, its spread."""
    by = {}
    for name, ms in framed(text):
        by.setdefault(name, []).append(ms)
    return {f"{FIRST}.{name}": spread(ms) for name, ms in by.items()}


def spread(times):
    """The figure over `times` in ms, as the probe gives a spread: its value
    is the p50. None with no time."""
    ms = sorted(times)
    if not ms:
        return None
    p50, p99, peak = (percentile(ms, p) for p in (50, 99, 100))
    return {"value": p50, "unit": "ms", "n": len(ms), "p50": p50, "p99": p99, "max": peak}
