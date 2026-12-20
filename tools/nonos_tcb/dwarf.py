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
"""Read the DWARF line table of a linked kernel, as `llvm-dwarfdump` prints
it, into rows of (address, source file, line).

The kernel is DWARF 4, where a line table names its files relative to the
compile directory of its unit and that directory lives in the unit, not in
the table. So the units are read first (`--debug-info --recurse-depth=0`)
and each table is joined to its unit by the offset the unit points at. A
relative name resolved against the wrong directory would hand the code of a
third-party `src/lib.rs` to the kernel's own, which is why the join is
exact and a table without a unit is skipped.

`--gc-sections` drops the code of every function nothing reaches, but not
its rows: the linker points them at address 0 instead. So a row counts only
inside an executable section of the kernel as linked (`llvm-readelf -S`),
which is what makes a dropped function read as no code."""

import os
import re

UNIT_OFFSET = re.compile(r"DW_AT_stmt_list\s+\((0x[0-9a-f]+)\)")
UNIT_DIR = re.compile(r'DW_AT_comp_dir\s+\("(.*)"\)')
TABLE = re.compile(r"^debug_line\[(0x[0-9a-f]+)\]")
INCLUDE = re.compile(r'^include_directories\[\s*(\d+)\] = "(.*)"')
FILE = re.compile(r"^file_names\[\s*(\d+)\]:")
FILE_NAME = re.compile(r'^\s+name: "(.*)"')
FILE_DIR = re.compile(r"^\s+dir_index: (\d+)")
SECTION = re.compile(r"^\s*\[\s*\d+\]\s+\S+\s+\S+\s+([0-9a-f]+)\s+[0-9a-f]+\s+([0-9a-f]+)\s+\S+\s+(\S+)")


def code_ranges(sections_text):
    """[(start, end)] of every executable section, from `llvm-readelf -S -W`."""
    out = []
    for line in sections_text.splitlines():
        m = SECTION.match(line)
        if m and "X" in m.group(3):
            start = int(m.group(1), 16)
            out.append((start, start + int(m.group(2), 16)))
    return out


def unit_dirs(units_text):
    """{line table offset: compile directory} from the unit dump."""
    out = {}
    offset = None
    for line in units_text.splitlines():
        if "DW_TAG_compile_unit" in line:
            offset = None
        m = UNIT_OFFSET.search(line)
        if m:
            offset = int(m.group(1), 16)
        m = UNIT_DIR.search(line)
        if m and offset is not None:
            out[offset] = m.group(1)
    return out


def rows(lines_text, dirs, ranges):
    """Yield (address, absolute path, line) for every row of every table
    whose unit is known and whose address is in one of `ranges`. Rows at
    line 0 carry no source position and the end of a sequence marks no
    code, so neither is yielded."""
    comp = None
    includes = {}
    files = {}
    current = None
    for line in lines_text.splitlines():
        m = TABLE.match(line)
        if m:
            comp = dirs.get(int(m.group(1), 16))
            includes, files, current = {}, {}, None
            continue
        if comp is None:
            continue
        if line.startswith("0x"):
            for row in _row(line, comp, includes, files):
                if any(a <= row[0] < b for a, b in ranges):
                    yield row
            continue
        m = INCLUDE.match(line)
        if m:
            includes[int(m.group(1))] = m.group(2)
            continue
        m = FILE.match(line)
        if m:
            current = int(m.group(1))
            files[current] = ["", 0]
            continue
        m = FILE_NAME.match(line)
        if m and current is not None:
            files[current][0] = m.group(1)
            continue
        m = FILE_DIR.match(line)
        if m and current is not None:
            files[current][1] = int(m.group(1))


def _row(line, comp, includes, files):
    parts = line.split()
    if "end_sequence" in parts or len(parts) < 4:
        return
    number, index = int(parts[1]), int(parts[3])
    if number == 0 or index not in files:
        return
    name, d = files[index]
    # Index 0 is the compile directory itself in DWARF 4.
    base = includes.get(d, "") if d else ""
    path = os.path.normpath(os.path.join(comp, base, name))
    yield int(parts[0], 16), path, number


def live_lines(row_iter, src):
    """{absolute path: set of lines with machine code} for files under src."""
    prefix = os.path.normpath(src) + os.sep
    out = {}
    for _, path, number in row_iter:
        if path.startswith(prefix):
            out.setdefault(path, set()).add(number)
    return out
