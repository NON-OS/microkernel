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

TOOL_LISTS = "src/userspace/tool_capsules"
LOCAL_SIGN, PROCESS_SPAWN = 1 << 33, 1 << 44
BITS = LOCAL_SIGN | PROCESS_SPAWN
MK_KEYS = ("CAPSULE_REQUIRED_CAPS", "CAPSULE_OPTIONAL_CAPS", "CAPSULE_CAPS_CEILING",
           "CAPSULE_DEV_OPTIONAL_CAPS")


def load(root: Path, extra=()) -> dict:
    """The files both checks read: every tool list, every Capsule.mk, the
    release and development catalogues, and `extra`."""
    paths = [p for p in (root / TOOL_LISTS).glob("*.rs")]
    paths += list(root.glob("userland/*/Capsule.mk"))
    paths += [root / "tools/nix/capsules.json", root / "tools/nix/capsules-dev.json"]
    paths += [root / e for e in extra]
    return {str(p.relative_to(root)): p.read_text() for p in sorted(paths)}


def code(text: str) -> str:
    """`text` with every line comment gone."""
    return "\n".join(re.sub(r"(^|\s)//.*$", "", l) for l in text.splitlines())


def entries(tree: dict):
    """(file, name, cfg, caps) of each tool_capsule! entry: the cfg attribute
    just before it, or "", and its caps expression, or "" for the default."""
    for path in sorted(p for p in tree if p.startswith(TOOL_LISTS + "/")):
        text = code(tree[path])
        for m in re.finditer(r"\btool_capsule!\(", text):
            depth, i = 1, m.end()
            while i < len(text) and depth:
                depth += {"(": 1, ")": -1}.get(text[i], 0)
                i += 1
            args = split_top(text[m.end():i - 1])
            before = text[:m.start()].rstrip()
            at = before.rfind("#[cfg(")
            cfg = before[at:] if before.endswith(")]") and at >= 0 else ""
            yield path, args[0].strip('"'), cfg, " | ".join(args[6:])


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
    """The caps fields a Capsule.mk sets, as numbers, each line of a key
    joined and a trailing comment dropped, as make reads it. A value that is
    not one number reads as every bit, so it fails closed."""
    out = {}
    for key in MK_KEYS:
        for m in re.finditer(rf"^[ \t]*{key}[ \t]*[:+?]?=([^\n]*)$", text, re.M):
            raw = m.group(1).split("#", 1)[0].strip()
            try:
                out[key] = out.get(key, 0) | (int(raw, 0) if raw else 0)
            except ValueError:
                out[key] = -1
    return out


def catalogue(tree: dict) -> list:
    return json.loads(tree["tools/nix/capsules.json"])


def dev_catalogue(tree: dict) -> list:
    return json.loads(tree["tools/nix/capsules-dev.json"])
