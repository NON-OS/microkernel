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
"""The registry entries of the kernel tool list and the caps fields of a
Capsule.mk, read for check_tool_start_caps.py and cap_audit_local_sign.py.
A tree is a dict of repository paths to text, so a self-test plants a change
in a copy of the real files and reads it the same way."""

import json
import re
from pathlib import Path

from tool_code import code

TOOL_LISTS = "src/userspace/tool_capsules"
LOCAL_SIGN, PROCESS_SPAWN = 1 << 33, 1 << 44
BITS = LOCAL_SIGN | PROCESS_SPAWN
MK_KEYS = ("CAPSULE_REQUIRED_CAPS", "CAPSULE_OPTIONAL_CAPS", "CAPSULE_CAPS_CEILING",
           "CAPSULE_DEV_OPTIONAL_CAPS")
MK_RULES = "nonos-mk/capsule.mk"


def load(root: Path, extra=()) -> dict:
    """The files both checks read: every file of the tool tree, every Capsule.mk, the
    release and development catalogues, the mask of the install words, and `extra`."""
    paths = list((root / TOOL_LISTS).rglob("*.rs"))
    paths += list(root.glob("userland/*/Capsule.mk"))
    paths += [root / "tools/nix/capsules.json", root / "tools/nix/capsules-dev.json"]
    paths += [root / "src/security/local_build/sign_mask.rs"]
    paths += [root / e for e in extra]
    return {str(p.relative_to(root)): p.read_text() for p in sorted(paths)}


def entries(tree: dict):
    """(file, name, cfg, caps) of each tool_capsule! entry: the cfg attribute
    just before it, or "", and its caps expression, or "" for the default."""
    for path, cfg, args in entry_args(tree):
        yield path, args[0].strip('"'), cfg, " | ".join(args[6:])


def entry_args(tree: dict):
    """(file, cfg, args) of each tool_capsule! entry, its arguments split at
    the top level with white space folded."""
    for path in sorted(p for p in tree if p.startswith(TOOL_LISTS + "/")):
        text = code(tree[path])
        for m in re.finditer(r"\btool_capsule!\(", text):
            depth, i = 1, m.end()
            while i < len(text) and depth:
                depth += {"(": 1, ")": -1}.get(text[i], 0)
                i += 1
            before = text[:m.start()].rstrip()
            at = before.rfind("#[cfg(")
            yield path, before[at:] if before.endswith(")]") and at >= 0 else "", \
                split_top(text[m.end():i - 1])


def split_top(expr: str) -> list:
    parts, depth, cur = [], 0, []
    for c in expr:
        depth += {"(": 1, ")": -1}.get(c, 0)
        if c == "," and depth == 0:
            parts.append("".join(cur))
            cur = []
        else:
            cur.append(c)
    parts.append("".join(cur))
    return [" ".join(p.split()) for p in parts if p.strip()]


def mk_fields(text: str) -> dict:
    """The caps fields a Capsule.mk sets, as numbers, read line by line with
    a trailing comment dropped. Only `KEY := n`, `=`, `+=` or `?=` with one
    number is read; any other line naming a key (override, export, define,
    ::=, !=, a backslash that continues it, a value that is no number, the
    key on the right) reads as every bit, and so does an include of any file
    but the capsule rules, so a form this reader does not know fails closed."""
    out = {}
    for line in text.splitlines():
        line = line.split("#", 1)[0]
        if re.match(r"\s*(-|s)?include\b", line) and line.split() != ["include", MK_RULES]:
            out.update(dict.fromkeys(MK_KEYS, -1))
        for key in (k for k in MK_KEYS if re.search(rf"(?<!\w){k}(?!\w)", line)):
            m = re.fullmatch(rf"[ \t]*{key}[ \t]*[:+?]?=[ \t]*(\w*)[ \t]*", line)
            try:
                out[key] = out.get(key, 0) | (int(m.group(1), 0) if m.group(1) else 0)
            except (AttributeError, ValueError):
                out[key] = -1
    return out


def catalogue(tree: dict) -> list:
    return json.loads(tree["tools/nix/capsules.json"])


def dev_catalogue(tree: dict) -> list:
    return json.loads(tree["tools/nix/capsules-dev.json"])
