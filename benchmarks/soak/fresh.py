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
"""The steps of a soak cycle. A cycle runs the same steps again and again,
and an `until:TEXT:SECS` step of nonos-drive is met by TEXT anywhere in the
serial log, so from the second cycle on it would pass on the line the
first left. Here it waits for one more TEXT than the log held when the
step began, so each cycle needs a line of its own; every other step is
nonos-drive's."""

import time


def until(serial, text, secs, clock=time.monotonic, sleep=time.sleep):
    """Whether one more `text` than `serial()` holds now appears in `secs`."""
    seen, end = serial().count(text), clock() + secs
    while clock() < end:
        if serial().count(text) > seen:
            return True
        sleep(1)
    return False


def step(base, serial):
    """A step function for the soak: `until:` steps fresh, others `base`."""

    def run(q, s):
        kind, _, arg = s.partition(":")
        if kind == "until":
            text, _, secs = arg.rpartition(":")
            return until(serial, text, float(secs))
        return base(q, s)

    return run
