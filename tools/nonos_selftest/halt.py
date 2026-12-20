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

"""A boot the kernel stopped on purpose. Each bring-up step that cannot go
on prints one "[FATAL] <why>" line at the start of a line and goes no
further (src/boot/stop.rs), so a lane that sees one can never show its
patterns: it ends at once and names the line, rather than sitting out the
rest of its bound with the reason buried in the serial log."""

import re

FATAL = re.compile(r"^\[FATAL\] [^\n]*", re.M)


def fatal(body):
    """Why the boot stopped, or None."""
    m = FATAL.search(body)
    return f"the kernel stopped the boot: {m.group(0).strip()[:200]!r}" if m else None
