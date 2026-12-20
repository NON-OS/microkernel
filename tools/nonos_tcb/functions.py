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
"""Rust functions with a body, by line span, and which of them left no
machine code.

A function is live when any line of its span has a line-table row in some
profile; code inlined elsewhere keeps its own rows, so an `#[inline]`
helper is live wherever it was inlined. The scan reads text, not syntax:
it finds `fn name` at the start of a line and matches braces with strings,
characters and `//` comments taken out. That is enough for this tree and
it errs towards live, since a span that runs long can only take in more
rows. A function a macro writes is not seen, and a `const fn` used only in
constants is reported, which is true: it left no code."""

import re

FN = re.compile(
    r"^\s*(?:pub(?:\([^)]*\))?\s+)?(?:default\s+)?(?:const\s+)?(?:async\s+)?"
    r"(?:unsafe\s+)?(?:extern\s+(?:\"[^\"]*\"\s+)?)?fn\s+([A-Za-z_][A-Za-z0-9_]*)")
STRING = re.compile(r'"(?:\\.|[^"\\])*"')
CHAR = re.compile(r"'(?:\\.|[^'\\])'")


def _bare(line):
    # The ABI string of `extern "C"` goes with the rest, so the pattern
    # takes `extern` with or without one.
    return STRING.sub("", CHAR.sub("", line)).split("//", 1)[0]


def spans(text):
    """[(name, first line, last line)], 1-based, of every function with a
    body; a declaration ending in `;` has none and is left out."""
    lines = [_bare(l) for l in text.split("\n")]
    out = []
    for i, line in enumerate(lines):
        m = FN.match(line)
        if not m:
            continue
        end = _body_end(lines, i)
        if end is not None:
            out.append((m.group(1), i + 1, end + 1))
    return out


def _body_end(lines, start):
    depth = 0
    opened = False
    for j in range(start, len(lines)):
        s = lines[j]
        if not opened and s.rstrip().endswith(";"):
            return None
        for ch in s:
            if ch == "{":
                depth += 1
                opened = True
            elif ch == "}":
                depth -= 1
                if opened and depth == 0:
                    return j
    return None


def dead(text, live):
    """Spans of `text` with no line in the set `live`."""
    return [s for s in spans(text) if not any(s[1] <= n <= s[2] for n in live)]
