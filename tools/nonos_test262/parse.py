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
"""A run-test262 log (its errors on stdout, run without an errorfile, and
its Result line on stderr, both in one log) as the set of failing tests and
the totals. A test is named from test/ on, whatever prefix the run gave
its directory (/pkg/test262/ on NONOS), and once more with " [strict]" when
it failed in strict mode."""

import re

ERROR = re.compile(r"(?:^|\s)(?:\S*?/)?(test/\S+?\.js):\d+: (strict mode: )?")
RESULT = re.compile(r"Result: (\d+)/(\d+) errors?(?:, (\d+) excluded)?(?:, (\d+) skipped)?")


def read(text):
    """(failing names, {"failed", "tests", "excluded", "skipped"} or None)."""
    failing, totals = set(), None
    for line in text.splitlines():
        m = RESULT.search(line)
        if m:
            failed, tests, excluded, skipped = (int(g or 0) for g in m.groups())
            totals = {"failed": failed, "tests": tests, "excluded": excluded, "skipped": skipped}
            # The Result line goes to stderr unbuffered and the errors to a
            # buffered stdout, so it can land inside an error line.
            line = line[:m.start()] + "\n" + line[m.end():]
        e = ERROR.search(line)
        if e:
            failing.add(e.group(1) + (" [strict]" if e.group(2) else ""))
    return failing, totals
