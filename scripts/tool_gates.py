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
"""How check_tool_start_caps.py reads a gate and a number: the cfg that
holds code to nonos-dev-attest, the block such a cfg opens, and LocalSign
or ProcessSpawn written as a literal or a shift."""

import re

from tool_entries import BITS, split_top

# The two bits by name: the enum variants and the consts of local_build.
BIT_NAMES = re.compile(r"\b(LocalSign|ProcessSpawn|LOCAL_SIGN|PROCESS_SPAWN)\b")
NUMBER = re.compile(r"\b(0[xX][0-9A-Fa-f_]+|\d[\d_]*)(?:u64|u32|usize)?(?:\s*<<\s*(\d+))?")
GATE = 'feature = "nonos-dev-attest"'
ATTR = r"#\[(?:[^\[\]]|\[[^\[\]]*\])*\]"
# The text before a block a gate may hold: outer attributes, then nothing (a
# bare block) or an item keyword with no attribute after it.
ITEM = r"(?:pub(?:\([^)]*\))?\s+)?(?:(?:const|unsafe|async)\s+)*(?:fn|impl|mod|const|let)\b[^#]*"
HEAD = re.compile(rf"\s*((?:{ATTR}\s*)*)(?:{ITEM})?", re.S)


def number_bits(expr: str) -> int:
    """LocalSign and ProcessSpawn as `expr` writes them by number: a hex or
    decimal literal or a shift of one."""
    bits = 0
    for m in NUMBER.finditer(expr):
        lit = m.group(1).replace("_", "")
        v = int(lit[2:], 16) if lit[:2] in ("0x", "0X") else int(lit, 10)
        bits |= v << int(m.group(2)) if m.group(2) else v
    return bits & BITS


def positive_gate(cfg: str) -> bool:
    """Whether the attribute `cfg` holds its item to nonos-dev-attest: the
    feature alone, or a top-level term of all(). Any other form, any() and
    not() included, is no gate."""
    inner = " ".join(cfg.split())
    if not (inner.startswith("#[cfg(") and inner.endswith(")]")):
        return False
    inner = inner[6:-2].replace("( ", "(").replace(" )", ")")
    if inner.startswith("all(") and inner.endswith(")"):
        return GATE in split_top(inner[4:-1])
    return inner == GATE


def gated_at(text: str, pos: int) -> bool:
    """Whether a block around `pos` in `text` opens under a nonos-dev-attest
    attribute: the block itself, or the function or item it belongs to. Only
    the outer attributes of a bare block or of an item read (HEAD); an
    attribute of a sibling match arm, of a parameter or after the keyword
    holds nothing."""
    depth = 0
    for i in range(pos - 1, -1, -1):
        if text[i] == "}":
            depth += 1
        elif text[i] == "{" and depth:
            depth -= 1
        elif text[i] == "{":
            head = HEAD.fullmatch(text[max(text.rfind(c, 0, i) for c in ";{}") + 1:i])
            if head and any(positive_gate(a) for a in re.findall(ATTR, head.group(1))):
                return True
    return False
