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
"""The verdict of a soak, kept apart from the machine so it can be tested:
what in a serial log counts as a crash, and when a run has passed.

A crash is a line the kernel prints when it cannot go on: a panic of any
kind (`[PANIC`, which `[PANIC PF]` and `[PANIC GP]` start with), a fatal
stop (`[FATAL]`), or a fault taken while reporting one. A hang or a dead
service prints nothing, so the soak also fails when a cycle of the load
does not finish its steps, or QEMU stops running."""

CRASH = ("[PANIC", "[FATAL]", "[TRAP] fault while reporting a fault")


def crashes(text, extra=()):
    """The lines of `text` that mark a crash: the kernel markers, and any
    text in `extra` the image prints when one of its programs dies."""
    marks = CRASH + tuple(extra)
    return [l for l in text.splitlines() if any(m in l for m in marks)]


def line(passed, hours, cycles, why=""):
    """`SOAK: PASS hours=<h> cycles=<n>`, or FAIL with the reason."""
    head = "SOAK: PASS" if passed else f"SOAK: FAIL {why};"
    return f"{head} hours={hours:.2f} cycles={cycles}"
