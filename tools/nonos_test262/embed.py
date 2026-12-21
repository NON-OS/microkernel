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
"""A suite tree as one C table, for the test262 tool that carries the
suite of QuickJS-ng and writes it out where it runs
(userland/nonos_js/test262/qjs_suite.c):

    python3 -m nonos_test262.embed DIR > suite_data.c

Every plain file under DIR, by its path from DIR in path order, as a byte
array, then `suite_files`, the table of paths, arrays and lengths that ends
with a null path (qjs_suite.h declares it). A path the writer could not
take as it stands is refused: only letters, digits and . _ - in each part."""

import sys
from pathlib import Path


def paths(directory):
    """The files under `directory`, links left out, as posix paths in order."""
    root = Path(directory)
    found = sorted(p.relative_to(root).as_posix() for p in root.rglob("*")
                   if p.is_file() and not p.is_symlink())
    for path in found:
        for part in path.split("/"):
            if not all(c.isalnum() or c in "._-" for c in part):
                raise SystemExit(f"{directory}: {path!r} is not a plain path")
    if not found:
        raise SystemExit(f"{directory}: no file")
    return found


def table(directory):
    """The C source of the table of `directory`."""
    out = ['#include "qjs_suite.h"', ""]
    rows = []
    for i, path in enumerate(paths(directory)):
        data = (Path(directory) / path).read_bytes()
        out.append(f"static const unsigned char f{i}[] = {{")
        for at in range(0, len(data), 20):
            out.append("\t" + ",".join(str(b) for b in data[at:at + 20]) + ",")
        out.append("\t0};")
        rows.append(f'\t{{"{path}", f{i}, {len(data)}}},')
    out += ["", "const struct suite_file suite_files[] = {", *rows, "\t{0, 0, 0},", "};", ""]
    return "\n".join(out)


def main(argv=None):
    args = sys.argv[1:] if argv is None else argv
    if len(args) != 1:
        print(__doc__.split("\n\n")[1].strip(), file=sys.stderr)
        return 2
    sys.stdout.write(table(args[0]))
    return 0


if __name__ == "__main__":
    sys.exit(main())
