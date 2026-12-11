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

"""Proof holes in a Lean module: `sorry` and `admit` used as terms or tactics.

A generated module that contains one compiles, and every theorem over it is
then proved of nothing (Lean records it as sorryAx, which `#print axioms`
shows only for the theorems profiled). Aeneas writes `sorry` where it could
not translate a body, so the extraction tools refuse a module that holds one
before it is written or compared, and name the line.

Comments (`--` to the end of the line, and nested `/- ... -/`, doc comments
included) and string literals are skipped, so prose that names the word is
not a hole. Run as a script, it checks every .lean under the paths given and
exits 1 when any holds one."""

import re
import sys
from pathlib import Path

# Not part of a dotted or primed name: `Budget.admit` is a function the
# kernel calls admit, not the tactic.
WORD = re.compile(r"(?<![\w.'])(sorry|admit)(?![\w.'])")


def code_only(text):
    """`text` with comments and string literals blanked to spaces, newlines
    kept, so the offset of a match still gives its line."""
    out, i, n, depth = list(text), 0, len(text), 0
    while i < n:
        two = text[i:i + 2]
        if depth:
            if two == "/-":
                depth, step = depth + 1, 2
            elif two == "-/":
                depth, step = depth - 1, 2
            else:
                step = 1
        elif two == "/-":
            depth, step = 1, 2
        elif two == "--":
            end = text.find("\n", i)
            step = (n if end == -1 else end) - i
        elif text[i] == '"':
            j = i + 1
            while j < n and text[j] != '"':
                j += 2 if text[j] == "\\" else 1
            step = min(j + 1, n) - i
        else:
            i += 1
            continue
        for k in range(i, i + step):
            if out[k] != "\n":
                out[k] = " "
        i += step
    return "".join(out)


def holes(text):
    """Every hole in `text`, as (line, word), in order."""
    code = code_only(text)
    return [(code.count("\n", 0, m.start()) + 1, m.group(1)) for m in WORD.finditer(code)]


DEF = re.compile(r"^(?:(?:private|protected|noncomputable|partial|unsafe)\s+)*"
                 r"(?:def|theorem|lemma|abbrev|instance)\s+([^\s:(\[{]+)", re.M)


def holed_defs(text):
    """The name of every declaration whose body holds a hole, once each, in
    order: the declaration a hole belongs to is the last one begun above it."""
    code = code_only(text)
    starts = [(m.start(), m.group(1)) for m in DEF.finditer(code)]
    names = []
    for m in WORD.finditer(code):
        owner = None
        for at, name in starts:
            if at > m.start():
                break
            owner = name
        if owner and owner not in names:
            names.append(owner)
    return names


def refusal(name, text):
    """Why the module `name` cannot be used, or None."""
    found = holes(text)
    if not found:
        return None
    where = ", ".join("%s at line %d" % (w, ln) for ln, w in found[:5])
    more = " and %d more" % (len(found) - 5) if len(found) > 5 else ""
    return "proof hole in %s: %s%s" % (name, where, more)


def main(paths):
    bad = 0
    for p in paths:
        p = Path(p)
        for f in sorted([p] if p.is_file() else p.rglob("*.lean")):
            why = refusal(str(f), f.read_text(errors="replace"))
            if why:
                print(why)
                bad += 1
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:] or ["verification/extraction/lean"]))
