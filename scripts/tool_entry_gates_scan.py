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
"""Read the four places a tool of a registry entry is named: the entry
(src/userspace/tool_capsules), its Capsule.mk, its row of baked_apps.rs and
the development-only features of tools/nix/config.nix."""

import re
from pathlib import Path

from tool_entries import MK_RULES, TOOL_LISTS, entry_args

BAKED = re.compile(r'(?:#\[cfg\((?P<cfg>[^\]]*)\)\]\s*)?\("(?P<name>tool\.[^"]+)", "[^"]+"\)')
BAKED_APPS = "src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/baked_apps.rs"
DEV_SET = re.compile(r"[ \t]*CAPSULE_DEV_ONLY[ \t]*(?:::|[:+?])?=(.*)")


def dev_cfg(feature: str) -> str:
    return f'all(feature = "nonos-dev-attest", feature = "{feature}")'


def entries(root: Path) -> list[dict]:
    tree = {str(p.relative_to(root)): p.read_text() for p in (root / TOOL_LISTS).rglob("*.rs")}
    return [{"file": path, "cfg": cfg, "name": a[0].strip('"'), "port": a[1],
             "reply": a[2].strip('"'), "rport": a[3], "bin": a[5].strip('"')}
            for path, cfg, a in entry_args(tree) if len(a) >= 6 and not a[0].startswith("$")]


def capsules(root: Path) -> dict[str, list[dict]]:
    by_name: dict[str, list[dict]] = {}
    for mk in sorted(root.glob("userland/*/Capsule.mk")):
        text = re.sub(r"\\\n", " ", mk.read_text())
        var = lambda k: (re.search(rf"^{k}\s*:=\s*(\S+)", text, re.M) or [None, ""])[1]
        service = re.fullmatch(r"service:(\d+):(\S+)", var("CAPSULE_SERVICE_ENDPOINT"))
        reply = re.fullmatch(r"reply:(\d+):(\S+)", var("CAPSULE_REPLY_ENDPOINT"))
        if not service:
            continue
        by_name.setdefault(service[2], []).append({
            "dir": mk.parent.name, "port": service[1], "reply": reply[2] if reply else "",
            "rport": reply[1] if reply else "", "bin": var("CAPSULE_BIN_NAME"),
            "dev_only": dev_only(text), "feature": var("CAPSULE_FEATURE")})
    return by_name


def dev_only(text: str) -> bool:
    """Whether make reads a Capsule.mk as development-only: nonos-mk/capsule.mk
    asks only that the stripped CAPSULE_DEV_ONLY is not empty, so a value that
    is not blank, set by `:=`, `::=`, `=`, `+=` or `?=`, counts. Any other line
    naming the key (export, override, define, !=, the key on the right) and an
    include of any file but the capsule rules read as development-only, so a
    form this reader does not know holds the capsule to every gate."""
    dev = False
    for line in text.splitlines():
        line = line.split("#", 1)[0]
        if re.match(r"\s*(-|s)?include\b", line) and line.split() != ["include", MK_RULES]:
            return True
        if re.search(r"(?<!\w)CAPSULE_DEV_ONLY(?!\w)", line):
            m = DEV_SET.fullmatch(line)
            dev = dev or not m or bool(m[1].strip())
    return dev


def baked(root: Path) -> dict[str, str | None]:
    return {m["name"]: m["cfg"] for m in BAKED.finditer((root / BAKED_APPS).read_text())}


def dev_features(root: Path) -> set[str]:
    # An assertion, up to the semicolon that ends it, that holds a feature to
    # loader dev-qemu and says it is "for development images only".
    text = (root / "tools/nix/config.nix").read_text()
    held = set()
    for block in re.findall(r"\bassert (.*?);\s*$", text, re.S | re.M):
        if 'loader == "dev-qemu"' in block and "development images only" in block:
            held |= set(re.findall(r'"(nonos-capsule-[\w-]+)"', block))
    return held
