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

"""The time line of one boot, printed as it runs: when its serial log got a
first line and when each attack first showed, in seconds from the start of
the boot command. A boot command that builds before QEMU starts shows that
build as the wait for the first line. The run that reached its bound with
no personality attack left only its total, so where the hour went could
not be read from it."""

import re
import time

ATTACK = re.compile(r"\[ATTACK\] ([a-z0-9-]+) (?:refused|ESCAPED)")


class Marks:
    """Called with the log so far on each poll; says each mark once."""

    def __init__(self, name, clock=None, say=None):
        self.clock = clock or time.monotonic
        self.say = say or (lambda line: print(line, flush=True))
        self.name, self.start = name, self.clock()
        self.first, self.seen = False, set()

    def __call__(self, body):
        if not body.strip():
            return
        after = self.clock() - self.start
        if not self.first:
            self.first = True
            self.say(f"selftest: {self.name}: first serial line after {after:.0f} s")
        for m in ATTACK.finditer(body):
            if m.group(1) not in self.seen:
                self.seen.add(m.group(1))
                self.say(f"selftest: {self.name}: {m.group(1)} after {after:.0f} s")
