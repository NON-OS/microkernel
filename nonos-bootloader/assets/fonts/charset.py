# NØNOS Operating System
# Copyright (C) 2026 NØNOS Contributors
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
"""The characters the loader can draw, read from its own string literals, so
the atlas holds no glyph that no screen asks for. Every byte string literal
under src/ counts, with its \\xNN escapes, plus what runtime values bring:
digits, hexadecimal and capitals."""

import glob
import os
import re

HERE = os.path.dirname(os.path.abspath(__file__))
SRC = os.path.join(HERE, "..", "..", "src")
RUNTIME = "0123456789abcdefABCDEFGHIJKLMNOPQRSTUVWXYZ .:-/%"
LITERAL = re.compile(r'b"((?:[^"\\]|\\.)*)"')


def literal_bytes():
    """Every byte the loader source writes in a byte string literal."""
    seen = set()
    for path in glob.glob(os.path.join(SRC, "**", "*.rs"), recursive=True):
        text = open(path, encoding="utf-8").read()
        for m in LITERAL.finditer(text):
            s = re.sub(r"\\x([0-9A-Fa-f]{2})", lambda x: chr(int(x.group(1), 16)), m.group(1))
            s = s.replace("\\n", "").replace('\\"', '"').replace("\\\\", "\\")
            seen |= {ord(c) for c in s if ord(c) < 256}
    return seen


def drawn():
    """The byte codes a screen can draw: the literals and the runtime set."""
    return literal_bytes() | {ord(c) for c in RUNTIME}
