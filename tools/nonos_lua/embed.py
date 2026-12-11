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
"""The files of a suite directory as one C table, for a program that
carries its suite and writes it out where it runs:

    python3 -m nonos_lua.embed DIR > suite_data.c

Every plain file directly in DIR, in name order, as a byte array, then
`suite_files`, the table of names, arrays and lengths that ends with a null
name (userland/nonos_lua/suite/suite.h declares it)."""

import sys
from pathlib import Path


def names(directory):
    """The files of `directory` itself, links and directories left out, in name order."""
    found = sorted(p.name for p in Path(directory).iterdir() if p.is_file() and not p.is_symlink())
    for name in found:
        if not all(c.isalnum() or c in "._-" for c in name):
            raise SystemExit(f"{directory}: {name!r} is not a plain file name")
    if not found:
        raise SystemExit(f"{directory}: no file")
    return found


def table(directory):
    """The C source of the table of `directory`."""
    out = ['#include "suite.h"', ""]
    rows = []
    for i, name in enumerate(names(directory)):
        data = (Path(directory) / name).read_bytes()
        out.append(f"static const unsigned char f{i}[] = {{")
        for at in range(0, len(data), 20):
            out.append("\t" + ",".join(str(b) for b in data[at:at + 20]) + ",")
        out.append("\t0};")
        rows.append(f'\t{{"{name}", f{i}, {len(data)}}},')
    out += ["", "const struct suite_file suite_files[] = {", *rows, "\t{0, 0, 0},", "};", ""]
    return "\n".join(out)


def main(argv=None):
    args = sys.argv[1:] if argv is None else argv
    if len(args) != 1:
        print(__doc__.split("\n\n")[0], file=sys.stderr)
        return 2
    sys.stdout.write(table(args[0]))
    return 0


if __name__ == "__main__":
    sys.exit(main())
