# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""The tables of abi/syscalls.toml and abi/caps.toml, read with no TOML
library: tomllib came with Python 3.11, and the python3 macOS ships is 3.9.
It reads what the two files hold, [table] and [table.sub] headers, and keys
with a whole number, a string, true or false, a list or an inline table, and
refuses anything else by its line, so it never skips what it cannot read."""

import re

HEAD = re.compile(r"\[([\w-]+(?:\.[\w-]+)*)\]\s*(?:#.*)?$")
KEY = re.compile(r"([\w-]+)\s*=\s*")
GAP = re.compile(r"(?:\s|#[^\n]*)*")
WORDS = (
    (re.compile(r"[+-]?(?:0x[0-9A-Fa-f_]+|0b[01_]+|0o[0-7_]+|[0-9][0-9_]*)(?![\w.])"), lambda t: int(t.replace("_", ""), 0)),
    (re.compile(r'"[^"\\\n]*"'), lambda t: t[1:-1]),
    (re.compile(r"(?:true|false)\b"), lambda t: t == "true"),
)


class AbiTomlError(ValueError):
    pass


def gap(text, at):
    return GAP.match(text, at).end()


def value(text, at):
    """(the value at `at`, where it ends); a list or an inline table may span lines."""
    for word, read in WORDS:
        m = word.match(text, at)
        if m:
            return read(m.group()), m.end()
    if text[at:at + 1] not in ("[", "{"):
        raise AbiTomlError(at)
    listed = text[at] == "["
    out, end = ([], "]") if listed else ({}, "}")
    at = gap(text, at + 1)
    while text[at:at + 1] != end:
        if listed:
            item, at = value(text, at)
            out.append(item)
        else:
            m = KEY.match(text, at)
            if not m or m.group(1) in out:
                raise AbiTomlError(at)
            out[m.group(1)], at = value(text, m.end())
        at = gap(text, at)
        if text[at:at + 1] == ",":
            at = gap(text, at + 1)
        elif text[at:at + 1] != end:
            raise AbiTomlError(at)
    return out, at + 1


def loads(text, name="abi"):
    """{table: {key: value}} of the text of one of the two files."""
    out = table = {}
    at = gap(text, 0)
    try:
        while at < len(text):
            m = HEAD.match(text[at:].partition("\n")[0])
            if m:
                table = out
                for part in m.group(1).split("."):
                    table = table.setdefault(part, {})
                at = gap(text, at + m.end())
                continue
            m = KEY.match(text, at)
            if not m or m.group(1) in table:
                raise AbiTomlError(at)
            table[m.group(1)], at = value(text, m.end())
            tail = text[at:].partition("\n")[0].strip()
            if tail and not tail.startswith("#"):
                raise AbiTomlError(at)
            at = gap(text, at)
    except AbiTomlError as e:
        # A value cut off by the end of the file is named by the last line.
        lines = text[:e.args[0]].rstrip().count("\n") if e.args[0] >= len(text) else text.count("\n", 0, e.args[0])
        raise AbiTomlError(f"{name}:{lines + 1}: cannot read {text.splitlines()[lines].strip()}") from None
    return out


def read(root, name):
    """The tables of abi/NAME under `root`."""
    with open(f"{root}/abi/{name}", encoding="utf-8") as f:
        return loads(f.read(), f"abi/{name}")
