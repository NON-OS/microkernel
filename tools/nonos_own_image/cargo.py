# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""The [features] table of a Cargo.toml, read with no TOML library: tomllib
came with Python 3.11, and the python3 macOS ships is 3.9. It reads what a
features table holds, NAME = ["a", "b"] over one line or many with comments,
and refuses anything else by its line, so it never skips what it cannot read."""

import re

NAME = re.compile(r'\s*(?:([A-Za-z0-9_-]+)|"([^"\\]+)")\s*=\s*\[')
ITEM = re.compile(r'\s*(?:"([^"\\]*)"|\'([^\']*)\')\s*(,|(?=\])|$)')


class CargoError(ValueError):
    pass


def bare(line):
    """The line without its comment; a # inside a string stays."""
    quote = None
    for i, ch in enumerate(line):
        if quote:
            quote = None if ch == quote else quote
        elif ch in "\"'":
            quote = ch
        elif ch == "#":
            return line[:i].rstrip()
    return line.rstrip()


def features(text):
    """{feature: [what it turns on]} of the text of a Cargo.toml."""
    table, inside, name = {}, False, None
    for n, line in enumerate(text.splitlines(), 1):
        rest = bare(line)
        if name is None:
            if re.match(r"\s*\[", rest):
                inside = rest.strip() == "[features]"
                continue
            if not inside or not rest.strip():
                continue
            m = NAME.match(rest)
            if not m:
                raise CargoError(f"Cargo.toml:{n}: not a feature: {rest.strip()}")
            name = m.group(1) or m.group(2)
            if name in table:
                raise CargoError(f"Cargo.toml:{n}: {name} is there twice")
            table[name], rest = [], rest[m.end():]
        while rest.strip():
            if rest.strip() == "]":
                name, rest = None, ""
                break
            m = ITEM.match(rest)
            if not m:
                raise CargoError(f"Cargo.toml:{n}: cannot read {rest.strip()}")
            table[name].append(m.group(1) if m.group(1) is not None else m.group(2))
            rest = rest[m.end():]
    if name is not None:
        raise CargoError(f"Cargo.toml: {name} never closes")
    return table
