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
"""The case list of swift-embedded-test: each executable test of
test/embedded of the pinned Swift source (a file with REQUIRES:
executable_test) is a run line, one case of the program, or a skip line
with the reason it is left out, in the order of the file names. A test
with K builds (runs.plan) is K run lines, NAME#1 to NAME#K.

    python3 -m nonos_swift.select TREE     print the list (cases.txt)"""

import os
import re
import sys

from . import checks, requires, runs

HEADER = """# The cases of swift-embedded-test (tools/nonos_swift/select.py made this list):
#   run NAME[#K]       a test of test/embedded (its build K), a module of the program
#   skip NAME REASON   a test swift-embedded-test leaves out, with the reason
"""


def tests(tree):
    """The executable tests of TREE/test/embedded: (name, lines)."""
    d = os.path.join(tree, "test", "embedded")
    for name in sorted(os.listdir(d)):
        path = os.path.join(d, name)
        if not name.endswith(".swift") or not os.path.isfile(path):
            continue
        with open(path, encoding="utf-8") as f:
            lines = f.read().split("\n")
        if any(re.match(r"//\s*REQUIRES:.*\bexecutable_test\b", line) for line in lines):
            yield name, lines


def why_not(lines):
    """None for a test the program runs, else the reason it is left out."""
    reason = requires.unmet(lines)
    if reason:
        return reason
    code = "\n".join(line for line in lines if not line.lstrip().startswith("//"))
    # One process holds every case: a case may not end it or name a C
    # symbol another case may name as well.
    if re.search(r"\bexit\(", code):
        return "it ends its process with exit"
    if "@_cdecl(" in code or re.search(r"@_silgen_name\([^)]*\)\s*(public\s+)?func[^\n]*\{", code):
        return "it defines a C symbol by name, which another case may define"
    try:
        runs.plan(lines)
        checks.checks(lines)
    except runs.Skip as e:
        return str(e)
    return None


def entries(tree):
    """(name, reason) for each skip and each build of a test the program
    runs, reason None for a run line."""
    out = []
    for name, lines in tests(tree):
        why = why_not(lines)
        n = 0 if why else len(runs.plan(lines))
        out += [(name, why)] if n < 2 else [(f"{name}#{k}", None) for k in range(1, n + 1)]
    return out


def text(tree):
    out = [HEADER]
    for name, why in entries(tree):
        out.append(f"run {name}\n" if why is None else f"skip {name} {why}\n")
    return "".join(out)


def check(tree, held):
    """Refuse a case list that is not the one this module makes of TREE."""
    if held != text(tree):
        raise SystemExit("nonos_swift: cases.txt is not the list select.py makes of the "
                         "pinned tree: python3 -m nonos_swift.select TREE > cases.txt")


if __name__ == "__main__":
    sys.stdout.write(text(sys.argv[1]))
