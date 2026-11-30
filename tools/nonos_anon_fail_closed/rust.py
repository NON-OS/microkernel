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

"""Rust source cut to what the rules read: comments gone, string literals
emptied or kept, and the bodies of functions and the arms of matches found by
their braces. Every cut keeps the text's length and line breaks, so an offset
in the cut text is the same place in the file."""

import re


def _blank(text):
    return "".join("\n" if c == "\n" else " " for c in text)


def cut(text, keep_strings=False):
    """Comments blanked; string and char literals blanked between their quotes
    unless `keep_strings`. Nested block comments, raw strings (r#"..."#, br"..")
    and escapes are read as rustc reads them; a ' that does not close within a
    char is a lifetime and stays."""
    out, i, n = [], 0, len(text)
    while i < n:
        c = text[i]
        if text.startswith("//", i):
            j = text.find("\n", i)
            j = n if j < 0 else j
            out.append(_blank(text[i:j]))
            i = j
            continue
        if text.startswith("/*", i):
            depth, j = 1, i + 2
            while j < n and depth:
                if text.startswith("/*", j):
                    depth, j = depth + 1, j + 2
                elif text.startswith("*/", j):
                    depth, j = depth - 1, j + 2
                else:
                    j += 1
            out.append(_blank(text[i:j]))
            i = j
            continue
        raw = re.match(r'b?r(#*)"', text[i:i + 260])
        if raw and (i == 0 or not (text[i - 1].isalnum() or text[i - 1] == "_")):
            close = '"' + raw.group(1)
            start = i + raw.end()
            j = text.find(close, start)
            j = n if j < 0 else j
            out.append(text[i:start])
            out.append(text[start:j] if keep_strings else _blank(text[start:j]))
            out.append(text[j:j + len(close)])
            i = j + len(close)
            continue
        if c == '"':
            j = i + 1
            while j < n and text[j] != '"':
                j += 2 if text[j] == "\\" else 1
            out.append('"')
            out.append(text[i + 1:j] if keep_strings else _blank(text[i + 1:j]))
            out.append('"')
            i = j + 1
            continue
        if c == "'":
            m = re.match(r"'(\\(x[0-9a-fA-F]{2}|u\{[0-9a-fA-F]{1,6}\}|.)|[^\\'\n])'", text[i:i + 12])
            if m:
                body = m.group(0)[1:-1]
                out.append("'" + (body if keep_strings else _blank(body)) + "'")
                i += m.end()
                continue
        out.append(c)
        i += 1
    return "".join(out)


def _close(code, at):
    """The offset just past the brace that closes the one at `at`."""
    depth = 0
    for j in range(at, len(code)):
        if code[j] == "{":
            depth += 1
        elif code[j] == "}":
            depth -= 1
            if depth == 0:
                return j + 1
    return len(code)


FN = re.compile(r"\bfn\s+([A-Za-z_][A-Za-z0-9_]*)")


def functions(code):
    """(name, start, end) of each function with a body, its signature included.
    A function inside another is its own entry and is in its parent's text."""
    out = []
    for m in FN.finditer(code):
        j = m.end()
        depth = 0
        while j < len(code):
            c = code[j]
            if c in "(<[":
                depth += 1
            elif c in ")>]":
                depth -= 1
            elif c == ";" and depth <= 0:
                j = -1
                break
            elif c == "{" and depth <= 0:
                break
            j += 1
        if j < 0 or j >= len(code):
            continue
        out.append((m.group(1), m.start(), _close(code, j)))
    return out


MATCH = re.compile(r"\bmatch\b")


def arms(code):
    """(pattern, expression, offset) of each arm of each match. The scrutinee
    runs to the first brace at its own depth; an arm's pattern runs to its =>
    and its expression to the comma or closing brace at the arm's depth, a
    block expression taken whole."""
    out = []
    for m in MATCH.finditer(code):
        j, depth = m.end(), 0
        while j < len(code):
            c = code[j]
            if c in "([":
                depth += 1
            elif c in ")]":
                depth -= 1
            elif c == "{" and depth == 0:
                break
            j += 1
        if j >= len(code):
            continue
        end = _close(code, j) - 1
        out.extend(_split_arms(code, j + 1, end))
    return out


def _split_arms(code, start, end):
    out, i = [], start
    while i < end:
        while i < end and code[i] in " \t\r\n,":
            i += 1
        if i >= end:
            break
        p0, depth = i, 0
        while i < end and not (depth == 0 and code.startswith("=>", i)):
            if code[i] in "([{":
                depth += 1
            elif code[i] in ")]}":
                depth -= 1
            i += 1
        if i >= end:
            break
        pattern = code[p0:i]
        i += 2
        while i < end and code[i] in " \t\r\n":
            i += 1
        e0, depth = i, 0
        while i < end:
            c = code[i]
            if c in "([{":
                depth += 1
            elif c in ")]}":
                depth -= 1
                if depth == 0 and c == "}" and code[e0] == "{":
                    i += 1
                    break
            elif c == "," and depth == 0:
                break
            i += 1
        out.append((pattern, code[e0:i], p0))
    return out


def line_of(text, offset):
    return text.count("\n", 0, offset) + 1
