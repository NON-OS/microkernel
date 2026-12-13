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
"""Rust source as check_tool_start_caps.py reads it: every comment gone, line
and block (nested too), and every string literal whose text could be read
as code, plain, byte or raw, made empty. A string of plain words (a feature,
a tool name, a path) is kept, so a cfg and a registry entry read the same;
one holding a bracket, a quote, a hash or a brace is not, so an attribute
written inside a string or a comment is never read as one."""

import re

PLAIN = re.compile(r"[\w .:/=+-]*")
RAW = re.compile(r'b?r(#*)"')
CHAR = re.compile(r"b?'(\\u\{[0-9A-Fa-f]+\}|\\.|[^\\'\n])'")


def code(text: str) -> str:
    """`text` with comments gone and strings that could read as code empty;
    newlines are kept, so a line of the result is the line of the source."""
    out, i, n = [], 0, len(text)
    while i < n:
        if text.startswith("//", i):
            end = text.find("\n", i)
            i = n if end < 0 else end
        elif text.startswith("/*", i):
            depth, j = 1, i + 2
            while j < n and depth:
                depth += 1 if text.startswith("/*", j) else -1 if text.startswith("*/", j) else 0
                j += 2 if text.startswith(("/*", "*/"), j) else 1
            out.append("\n" * text.count("\n", i, j))
            i = j
        elif (raw := RAW.match(text, i)) and (i == 0 or not re.match(r"\w", text[i - 1])):
            close = '"' + raw.group(1)
            end = text.find(close, raw.end())
            end = n if end < 0 else end + len(close)
            out.append(lit(text[raw.end():end - len(close)], text[i:end]))
            i = end
        elif (ch := CHAR.match(text, i)) and (i == 0 or not re.match(r"\w", text[i - 1])):
            out.append("' '")
            i = ch.end()
        elif text[i] == '"':
            j = i + 1
            while j < n and text[j] != '"':
                j += 2 if text[j] == "\\" else 1
            out.append(lit(text[i + 1:j], text[i:j + 1]))
            i = j + 1
        else:
            out.append(text[i])
            i += 1
    return "".join(out)


def lit(body: str, whole: str) -> str:
    """A string literal as code() keeps it: plain words as they are, any
    other text made `""` with its newlines kept."""
    if PLAIN.fullmatch(body):
        return '"' + body + '"'
    return '""' + "\n" * whole.count("\n")


def flat(text: str) -> str:
    """code() of `text` on one line, runs of space made one, no space just
    inside a parenthesis, so a pinned line reads whatever the layout."""
    return re.sub(r"\s+", " ", code(text)).replace("( ", "(").replace(" )", ")")
