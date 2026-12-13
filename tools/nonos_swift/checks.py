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
"""The CHECK lines of a test of test/embedded, the expected output its run
is held to, as the matcher of userland/nonos_swift/suite/check.h reads
them: one directive a line, its kind letter, a space and its text.

    C TEXT   CHECK and CHECK-LABEL: TEXT after the last match
    N TEXT   CHECK-NEXT: TEXT on the line after that of the last match
    S TEXT   CHECK-SAME: TEXT on the line of the last match
    E        CHECK-EMPTY: the line after that of the last match is empty
    X TEXT   CHECK-NOT: no TEXT between the last match and the next

Only the default prefix CHECK is read, as `%FileCheck %s` reads it; a
directive of another prefix (CHECK-IR of a compile line) is not one of
the run. A directive this matcher does not hold (CHECK-DAG, CHECK-COUNT,
a pattern of {{ }} or [[ ]]) makes the test a skip.

    python3 -m nonos_swift.checks TEST     print the directives of TEST"""

import re
import sys

from .runs import Skip

KINDS = {"": "C", "-LABEL": "C", "-NEXT": "N", "-SAME": "S", "-EMPTY": "E", "-NOT": "X"}
DIRECTIVE = re.compile(r"(?<![\w-])CHECK(-[A-Z]+(?:-\d+)?)?:(.*)$")


def checks(lines):
    """The directives of LINES, as the lines of the format above."""
    out = []
    for line in lines:
        m = DIRECTIVE.search(line)
        if not m:
            continue
        suffix = m.group(1) or ""
        text = " ".join(m.group(2).split())
        if suffix not in KINDS:
            if suffix in ("-DAG",) or suffix.startswith("-COUNT"):
                raise Skip(f"a CHECK{suffix} line, which the runner does not match")
            continue
        if "{{" in text or "[[" in text:
            raise Skip("a CHECK line with a pattern, which the runner does not match")
        kind = KINDS[suffix]
        if (kind == "E") != (text == ""):
            raise Skip(f"a CHECK{suffix} line the runner does not read")
        out.append(kind if kind == "E" else f"{kind} {text}")
    if not any(d[0] != "X" for d in out):
        raise Skip("no CHECK line its run is held to")
    return out


if __name__ == "__main__":
    with open(sys.argv[1], encoding="utf-8") as f:
        sys.stdout.write("".join(d + "\n" for d in checks(f.read().split("\n"))))
