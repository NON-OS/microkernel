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
"""Writes src/unicode/letters.rs, numbers.rs, punctuation.rs, symbols.rs
and marks.rs: the code point ranges of the Unicode general categories L,
N, P, S and M, which \\p{L}, \\p{N}, \\p{P}, \\p{S} and \\p{M} name in the
pre-tokenizers. Generated from the Unicode 15.1 tables of Python, the version
the tables of llama.cpp hold, so a text splits as llama.cpp splits it.

    python3 unicode.py          rewrite the tables
    python3 unicode.py --check  fail if they differ from what is written
"""

import sys
import unicodedata
from pathlib import Path

HERE = Path(__file__).resolve().parent
HEADER = "".join(l for l in Path(__file__).read_text().splitlines(True)[1:16]).replace("# ", "// ").replace("#\n", "//\n")


def ranges(major):
    out, start = [], None
    for cp in range(0x110000):
        inside = unicodedata.category(chr(cp))[0] == major
        if inside and start is None:
            start = cp
        if not inside and start is not None:
            out.append((start, cp - 1))
            start = None
    return out


def table(name, what, rs):
    cells = [f"(0x{a:X}, 0x{b:X})," for a, b in rs]
    lines = [" ".join(cells[i : i + 6]) for i in range(0, len(cells), 6)]
    body = "\n".join("    " + l for l in lines)
    return (
        f"{HEADER}//! {what}, as (first, last) code points in order.\n"
        f"//! Written by userland/tide_text/unicode.py from Unicode "
        f"{unicodedata.unidata_version}; do not edit.\n\n"
        f"#[rustfmt::skip]\npub const {name}: &[(u32, u32)] = &[\n{body}\n];\n"
    )


def main():
    if unicodedata.unidata_version != "15.1.0":
        sys.exit(f"unicode.py: Python has Unicode {unicodedata.unidata_version}, not 15.1.0")
    files = {
        HERE / "src/unicode/letters.rs": table("LETTERS", "Unicode's letters (category L)", ranges("L")),
        HERE / "src/unicode/numbers.rs": table("NUMBERS", "Unicode's numbers (category N)", ranges("N")),
        HERE / "src/unicode/punctuation.rs": table("PUNCTUATION", "The punctuation of Unicode (category P)", ranges("P")),
        HERE / "src/unicode/symbols.rs": table("SYMBOLS", "The symbols of Unicode (category S)", ranges("S")),
        HERE / "src/unicode/marks.rs": table("MARKS", "The marks of Unicode (category M)", ranges("M")),
    }
    stale = [p for p, text in files.items() if not p.exists() or p.read_text() != text]
    if "--check" in sys.argv:
        if stale:
            sys.exit("unicode.py: stale: " + ", ".join(str(p) for p in stale))
        return
    for p in stale:
        p.write_text(files[p])


main()
