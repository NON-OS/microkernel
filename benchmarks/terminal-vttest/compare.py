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
"""The vttest screens of two terminals, walked the same way, compared screen
by screen: per test, how many screens both reached, how many of those are
equal, and which screens only one reached; then each screen that differs,
by name. Equal means the same characters in the same cells. Trailing
blanks of a line and blank lines after the last are not compared, and a
no-break space counts as a space: DEC special graphics draws one blank
cell for both, and terminals write that blank either way.

    python3 compare.py NONOS_SCREENS XTERM_SCREENS"""

import os
import re
import sys

NAME = re.compile(r"^t(\d+)-(\d+)\.txt$")


def norm(text):
    lines = [l.rstrip().replace("\u00a0", " ") for l in text.split("\n")]
    while lines and not lines[-1]:
        lines.pop()
    return lines


def screens(path):
    """{(test, n): text} of a screens directory; stop screens are not steps."""
    out = {}
    for f in os.listdir(path):
        m = NAME.match(f)
        if m:
            with open(os.path.join(path, f), errors="replace") as fh:
                out[(int(m[1]), int(m[2]))] = fh.read()
    return out


def compare(a, b):
    """The table and the differing screens of `a` against `b`."""
    tests = sorted({t for t, _ in a} | {t for t, _ in b})
    rows = ["| Test | Both reached | Equal | Only the first | Only the second |", "|---|---|---|---|---|"]
    differ = []
    for t in tests:
        ka, kb = {k for k in a if k[0] == t}, {k for k in b if k[0] == t}
        both = sorted(ka & kb)
        equal = [k for k in both if norm(a[k]) == norm(b[k])]
        differ += [f"t{k[0]:02d}-{k[1]:03d}" for k in both if k not in equal]
        rows.append(f"| {t} | {len(both)} | {len(equal)} | {len(ka - kb)} | {len(kb - ka)} |")
    return "\n".join(rows) + "\n", differ


def main():
    if len(sys.argv) != 3:
        sys.exit("usage: compare.py NONOS_SCREENS XTERM_SCREENS")
    table, differ = compare(screens(sys.argv[1]), screens(sys.argv[2]))
    print(table)
    print("Screens that differ: " + (", ".join(differ) if differ else "none"))


if __name__ == "__main__":
    main()
