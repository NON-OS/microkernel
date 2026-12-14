# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""Rust source with comments and literals blanked (mod_tree.py).

mask keeps every offset and newline, so a match in the masked text is a match
in the source. It nests block comments, as rustc does, and reads raw and byte
C strings and char literals apart from lifetimes. A literal or comment left
open raises Unread, and the reader fails closed."""

import re

CHAR = re.compile(r"'(?:\\(?:u\{[0-9a-fA-F_]*\}|x[0-9a-fA-F]{2}|.)|[^\\'\n])'")
RAW = re.compile(r'[bc]?r(#*)"')
OPEN = {"{": "}", "(": ")", "[": "]"}



class Unread(ValueError):
    """A comment or literal is left open."""


def _end(text, i):
    """Where the comment or literal at I ends, or None when none starts there."""
    two = text[i:i + 2]
    if two == "//":
        j = text.find("\n", i)
        return len(text) if j < 0 else j
    if two == "/*":
        depth, j = 0, i
        while j < len(text):
            if text.startswith("/*", j):
                depth, j = depth + 1, j + 2
            elif text.startswith("*/", j):
                depth, j = depth - 1, j + 2
                if depth == 0:
                    return j
            else:
                j += 1
        raise Unread("block comment")
    if i and (text[i - 1].isalnum() or text[i - 1] == "_"):
        return None
    raw = RAW.match(text, i)
    if raw:
        j = text.find('"' + raw.group(1), raw.end())
        if j < 0:
            raise Unread("raw string")
        return j + 1 + len(raw.group(1))
    if text[i] == '"' or two in ('b"', 'c"'):
        j = i + (1 if text[i] == '"' else 2)
        while j < len(text) and text[j] != '"':
            j += 2 if text[j] == "\\" else 1
        if j >= len(text):
            raise Unread("string")
        return j + 1
    c = CHAR.match(text, i + (1 if two == "b'" else 0))
    return c.end() if c else None


def mask(text):
    """TEXT with every comment and literal blanked, every offset kept."""
    out, i = list(text), 0
    while i < len(text):
        j = _end(text, i) if text[i] in "/\"'rbc" else None
        if j is None:
            i += 1
            continue
        out[i:j] = [c if c == "\n" else " " for c in text[i:j]]
        i = j
    return "".join(out)


def masked(text):
    """mask(TEXT), or None when a comment or literal is left open."""
    try:
        return mask(text)
    except Unread:
        return None


def close_of(m, at):
    """The offset of the bracket that closes the one at AT, or None."""
    shut, depth = OPEN[m[at]], 0
    for i in range(at, len(m)):
        depth += (m[i] == m[at]) - (m[i] == shut)
        if depth == 0:
            return i
    return None
