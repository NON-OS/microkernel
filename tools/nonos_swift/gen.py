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
"""The cases of swift-embedded-test for userland/nonos_swift/suite/build.sh:
OUT/cases.c, the table of the program (the name, the entry point and the
CHECK directives of each run line, and the skip lines with their reasons),
and OUT/compile.txt, one line a run line: its index, the file of its test
and the frontend flags of its build, tab separated.

    python3 -m nonos_swift.gen TREE CASES OUT"""

import os
import sys

from . import checks, runs, select


def c_string(text):
    """TEXT as one C string literal, every byte outside printable ASCII,
    the quote and the backslash written as three octal digits."""
    out = []
    for b in text.encode("utf-8"):
        ch = chr(b)
        out.append(ch if 32 <= b < 127 and ch not in '"\\?' else f"\\{b:03o}")
    return '"' + "".join(out) + '"'


def parse(held):
    """The run names and (name, reason) skips of a case list."""
    run, skip = [], []
    for line in held.split("\n"):
        if line.startswith("run "):
            run.append(line[4:])
        elif line.startswith("skip "):
            name, why = line[5:].split(" ", 1)
            skip.append((name, why))
    return run, skip


def lines_of(tree, name):
    with open(os.path.join(tree, "test", "embedded", name), encoding="utf-8") as f:
        return f.read().split("\n")


def write(tree, held, out):
    select.check(tree, held)
    run, skip = parse(held)
    table, compile_lines = [], []
    for i, name in enumerate(run):
        test, _, k = name.partition("#")
        lines = lines_of(tree, test)
        flags = runs.plan(lines)[int(k or 1) - 1]
        expected = "".join(d + "\n" for d in checks.checks(lines))
        table.append(f"\t{{ {c_string(name)}, swift_case_{i}, {c_string(expected)} }},\n")
        compile_lines.append(f"{i}\t{test}\t{' '.join(flags)}\n")
    decls = "".join(f"int swift_case_{i}(int, char **);\n" for i in range(len(run)))
    skips = "".join(f"\t{{ {c_string(n)}, {c_string(w)} }},\n" for n, w in skip)
    with open(os.path.join(out, "cases.c"), "w", encoding="ascii") as f:
        f.write('#include "cases.h"\n' + decls + "const struct swift_case swift_cases[] = {\n"
                + "".join(table) + "};\nconst int swift_n_cases = "
                + f"{len(run)};\nconst struct swift_skip swift_skips[] = {{\n{skips}"
                + f"\t{{ 0, 0 }},\n}};\nconst int swift_n_skips = {len(skip)};\n")
    with open(os.path.join(out, "compile.txt"), "w", encoding="utf-8") as f:
        f.write("".join(compile_lines))
    return len(run), len(skip)


if __name__ == "__main__":
    tree, cases, out = sys.argv[1:4]
    with open(cases, encoding="utf-8") as f:
        n_run, n_skip = write(tree, f.read(), out)
    print(f"nonos_swift: {n_run} run lines, {n_skip} skip lines")
