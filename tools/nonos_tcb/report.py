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
"""Turn the measurements of each profile into one report: per module, the
code lines rustc read, the lines that left machine code and the bytes of
that code; the crates linked, by bytes; and the files and functions that
left no code in any profile measured.

A module is the first two directories under `src/` (`arch/x86_64`,
`hardware/broker`), the size the work is planned at; a file one level down
counts to its directory, and a file at the top of `src/` to `(root)`."""

import sys
from pathlib import Path

from . import dwarf, functions, symbols

sys.path.insert(0, str(Path(__file__).resolve().parent.parent / "ratchets"))
from ring0 import code_lines, depinfo_sources  # noqa: E402


def module_of(rel):
    parts = Path(rel).parts
    if len(parts) == 1:
        return "(root)"
    return "/".join(parts[:2]) if len(parts) > 2 else parts[0]


class Profile:
    """One measured profile, read from the directory `measure` wrote."""

    def __init__(self, root, out):
        self.name = (out / "profile").read_text().strip()
        self.src = str(root.resolve() / "src")
        self.files = depinfo_sources(out / "kernel.d", root.resolve())
        dirs = dwarf.unit_dirs((out / "units.txt").read_text())
        ranges = dwarf.code_ranges((out / "sections.txt").read_text())
        rows = list(dwarf.rows((out / "lines.txt").read_text(), dirs, ranges))
        self.live = dwarf.live_lines(rows, self.src)
        self.funcs = symbols.functions((out / "nm.txt").read_text())
        placer = symbols.Placer(rows)
        self.placed = [(f, placer.file_of(f[0], f[1])) for f in self.funcs]

    def rel(self, path):
        return str(Path(path).relative_to(self.src))

    def modules(self):
        """{module: [code lines, live lines, bytes]}."""
        out = {}
        for f in self.files:
            row = out.setdefault(module_of(self.rel(f)), [0, 0, 0])
            row[0] += code_lines(f)
            row[1] += len(self.live.get(str(f), ()))
        prefix = self.src + "/"
        for (_, size, _), path in self.placed:
            if path and path.startswith(prefix):
                out.setdefault(module_of(self.rel(path)), [0, 0, 0])[2] += size
        return out

    def crates(self):
        return symbols.bytes_by(self.funcs, lambda f: symbols.crate_of(f[2]))


def without_code(measured):
    """(files, functions) with no machine code in any profile: every file
    some profile compiled, and every function with a body in one."""
    compiled = sorted({str(f) for p in measured for f in p.files})
    live = {}
    for p in measured:
        for path, lines in p.live.items():
            live.setdefault(path, set()).update(lines)
    src = measured[0].src
    files = [f for f in compiled if not live.get(f)]
    funcs = []
    for f in compiled:
        if not live.get(f):
            continue
        for name, first, last in functions.dead(Path(f).read_text(errors="replace"), live[f]):
            funcs.append((str(Path(f).relative_to(src)), first, last, name))
    return [str(Path(f).relative_to(src)) for f in files], funcs
