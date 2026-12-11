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
"""What safety_comments.py counts in one Rust file: unsafe blocks with no
SAFETY comment (bare), SAFETY comments under 20 characters (short), and ones
that give an address in place of a reason (email)."""

import re
import sys
from collections import Counter

UNSAFE = re.compile(r"\bunsafe\s*(\{|impl\b)")
COMMENT = re.compile(r"\s*(//|/\*|\*|#\[)")
SAFETY = re.compile(r"SAFETY\b:?")
EMAIL = re.compile(r"\b[\w.]+@[\w-]+\.[a-z]{2,}\b")
MIN_REASON = 20
MAX_CODE_UP = 8


def in_string(line, at):
    return line[:at].count('"') % 2 == 1


def reason(lines, i):
    """The text of the SAFETY comment starting on line i, continuation included."""
    text = SAFETY.split(lines[i], 1)[1]
    for nxt in lines[i + 1:]:
        if not re.match(r"\s*(//(?!/)|\*(?!/))", nxt) or "SAFETY" in nxt:
            break
        text += " " + re.sub(r"^\s*(//|\*)", "", nxt)
    return " ".join(text.replace("*/", "").split()).strip(" -:")


def explained(lines, i):
    if "SAFETY" in lines[i]:
        return True
    code = 0
    for k in range(i - 1, -1, -1):
        s = lines[k].strip()
        if not s:
            return False
        if COMMENT.match(lines[k]) or s.startswith("*/"):
            if "SAFETY" in s:
                return True
            continue
        code += 1
        if s.endswith((";", "}", "{")) or code > MAX_CODE_UP:
            return False
    return False


def scan(text):
    out = Counter()
    lines = text.split("\n")
    for i, line in enumerate(lines):
        if COMMENT.match(line):
            m = SAFETY.search(line)
            if m and not in_string(line, m.start()) and "# Safety" not in line:
                why = reason(lines, i)
                if EMAIL.search(why[:40]):
                    out["email"] += 1
                elif len(why) < MIN_REASON:
                    out["short"] += 1
            continue
        for m in UNSAFE.finditer(line.split("//", 1)[0]):
            if not in_string(line, m.start()) and not explained(lines, i):
                out["bare"] += 1
    return out


def self_test():
    cases = [("let x = 1;\nunsafe { f() };\n", "bare"),
             ("// SAFETY: as above.\nunsafe { f() };\n", "short"),
             ("// SAFETY: someone@example.org - it is fine here.\nunsafe { f() };\n", "email"),
             ("// SAFETY: the pointer is the live buffer this frame owns.\nunsafe { f() };\n", None),
             ("// SAFETY: the pointer is the live buffer\n// this frame owns.\nlet v =\n    unsafe { f() };\n", None)]
    bad = [(t, k) for t, k in cases if set(scan(t)) != ({k} if k else set())]
    for t, k in bad:
        print("self-test: expected %s for %r, got %s" % (k, t, dict(scan(t))), file=sys.stderr)
    return 1 if bad else 0
