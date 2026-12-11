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
"""The start path of the City as the serial log shows it, and where a boot that
never paints stopped. Pure: the gate prints `trail` and raises `Stopped`."""

import re

# In the order a boot passes them: (stage, the serial text that marks it).
STAGES = [
    ("kernel", "[NONOS]"),
    # The splash steps aside once the first frame of the shell is up; the shell
    # installer offer waits on the policy store and may never come.
    ("desktop", "stepped aside at"),
    ("city frame", "[CITY-FT]"),
]

# A line that says why the path stopped: an app with no window, a panic, an
# endpoint the kernel refused at spawn for capabilities the capsule lacks, or
# the Terminal unable to open an app by its name (its [TERM-OPEN] lines).
FAULT = re.compile(
    r"^.*(\[APP-FAIL\]|\[PANIC\]|\[SPAWN\][^\n]*missing 0x|panicked at"
    r"|\[TERM-OPEN\][^\n]*(?:not opened|the list failed|no app by that name))[^\n]*$",
    re.M,
)


class Stopped(RuntimeError):
    pass


def reached(log):
    """The stages `log` shows, in order, up to the first it does not."""
    out = []
    for name, mark in STAGES:
        if mark not in log:
            break
        out.append(name)
    return out


def faults(log):
    """Every fault line in `log`, stripped, in order."""
    return [m.group(0).strip() for m in FAULT.finditer(log)]


def trail(log):
    """One line per stage: reached, or the one it stopped at; then each fault."""
    done = reached(log)
    lines = [f"[CITY-PATH] {name}: reached" for name in done]
    if len(done) < len(STAGES):
        lines.append(f"[CITY-PATH] {STAGES[len(done)][0]}: not reached")
    lines += [f"[CITY-PATH] fault: {f}" for f in faults(log)]
    return lines


def stopped(log, waited_s, what=None):
    """The error a gate raises when `what` did not come in `waited_s`: the
    stage it stopped before, or, past every stage, the step itself."""
    done = reached(log)
    why = faults(log)
    cause = why[-1] if why else "no fault line on the serial log"
    if len(done) < len(STAGES):
        return Stopped(f"stopped before {STAGES[len(done)][0]} after {waited_s} s: {cause}")
    step = what or "the next step"
    return Stopped(f"{step} did not come within {waited_s} s, every stage reached: {cause}")
