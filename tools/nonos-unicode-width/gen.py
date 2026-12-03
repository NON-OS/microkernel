#!/usr/bin/env python3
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
"""Write the shell's character-width table from the Unicode Character
Database that this Python carries (`unicodedata`).

Zero cells: the nonspacing and enclosing marks (General_Category Mn, Me),
which a terminal draws over the cell before. Two cells: East_Asian_Width W
(wide) and F (fullwidth), but for a mark, which stays zero. Every other character takes one cell, apart from
those the editor shows escaped, which it never measures here.

    gen.py           write userland/nonos_shell/src/edit/width_table.rs
    gen.py --check   fail if that file is not what this database gives

Run with `python3 -I`. The Unicode version is written into the table, so a
Python with another version makes --check fail rather than pass silently.
"""

import pathlib
import sys
import unicodedata

OUT = pathlib.Path(__file__).resolve().parents[2] / "userland/nonos_shell/src/edit/width_table.rs"

HEADER = """// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU Affero General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.
//
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
// GNU Affero General Public License for more details.
//
// You should have received a copy of the GNU Affero General Public License
// along with this program. If not, see <https://www.gnu.org/licenses/>.

//! Character widths, written by `tools/nonos-unicode-width/gen.py` from the
//! Unicode Character Database; do not edit by hand. ZERO holds the
//! nonspacing and enclosing marks (General_Category Mn, Me); WIDE holds
//! East_Asian_Width W and F that are not marks. Both are sorted, inclusive
//! and disjoint.
"""


def ranges(pred):
    out, start, prev = [], None, None
    for cp in range(0x110000):
        if 0xD800 <= cp <= 0xDFFF:
            continue
        if pred(chr(cp)):
            if start is None:
                start = cp
            elif cp != prev + 1:
                out.append((start, prev))
                start = cp
            prev = cp
        elif start is not None:
            out.append((start, prev))
            start = None
    if start is not None:
        out.append((start, prev))
    return out


def table(name, rs):
    lines = [f"pub const {name}: &[(u32, u32)] = &["]
    lines += [f"    (0x{a:04X}, 0x{b:04X})," for a, b in rs]
    lines.append("];")
    return "\n".join(lines)


def render():
    zero = ranges(lambda c: unicodedata.category(c) in ("Mn", "Me"))
    # A mark that is also wide (the ideographic tone marks, U+302A to
    # U+302D) is drawn over the cell before, as a mark: it is zero, not wide.
    wide = ranges(
        lambda c: unicodedata.east_asian_width(c) in ("W", "F")
        and unicodedata.category(c) not in ("Mn", "Me")
    )
    return (
        HEADER
        + f'\n/// The Unicode version these tables were written from.\npub const UNICODE: &str = "{unicodedata.unidata_version}";\n\n'
        + table("ZERO", zero)
        + "\n\n"
        + table("WIDE", wide)
        + "\n"
    )


def main():
    text = render()
    if sys.argv[1:] == ["--check"]:
        if OUT.read_text() != text:
            sys.exit(f"{OUT} is not what Unicode {unicodedata.unidata_version} gives; run gen.py")
        return
    if sys.argv[1:]:
        sys.exit("usage: gen.py [--check]")
    OUT.write_text(text)


main()
