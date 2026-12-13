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
"""No line handed to a Terminal names a tool of a tool tree (ADR 0006, plan
condition 5): the tool tiles (TOOL_APPS, and RUNS_BARE, the ones run bare),
the package run (linux_command), the store start (store_start.rs) and
userland/apps.list, which the tiles are generated from. A tool tree is read
from TOOL_TREES; a name is its service, bare or with `tool.`, or a word the
Terminal types for it. Each route is pinned to its one writer, so a new tile,
a wider `run:` form or a new writer of a handed line is seen here first.
"""

import re
from pathlib import Path

TREES = "src/security/local_build/tool_trees.rs"
TYPED = "userland/capsule_terminal/src/command/builtin/tool.rs"
TERM = "userland/capsule_terminal/src"
SHELL = "userland/capsule_desktop_shell/src"
TILES = f"{SHELL}/state/tool_apps.rs"
COMMAND = f"{SHELL}/state/open_arg/command.rs"
LINUX = f"{SHELL}/state/open_arg/linux.rs"
STORE = f"{TERM}/term/terminal/store_start.rs"
LINUX_LINE = "line.push_str(RUN);\n    line.push_str(\"linux \");\n    line.push_str(name);"
STORE_LINE = 'format!("cd {home} && nonos dev run {name}")'
# Each writer of a handed line, and the one file that holds it.
WRITERS = {"place_handed(": {"term/terminal/take_handed.rs", "term/terminal/store_start.rs"},
           "hand_command(": {"server/handlers/hand_over.rs", "server/handlers/launchpad_launch.rs",
                             "server/handlers/launch_by_name/targets.rs",
                             "server/handlers/run_linux.rs"},
           "push_str(RUN)": {"state/open_arg/command.rs", "state/open_arg/linux.rs"},
           "push_str(TYPE)": {"state/open_arg/command.rs"}}


def names(root: Path) -> set:
    """Every name of a tool of a tool tree; empty when an entry of
    TOOL_TREES names its service in another form, so no tree is missed."""
    text = (root / TREES).read_text()
    services = re.findall(r'service: "tool\.([^"]+)"', text)
    if len(services) != text.count("    ToolTree {"):
        return set()
    typed = re.findall(r'\(b"([^"]+)", b"([^"]+)"\)', (root / TYPED).read_text())
    words = {t for t, s in typed if s in services}
    return set(services) | {f"tool.{s}" for s in services} | words


def writers(root: Path) -> list:
    out = []
    for what, files in WRITERS.items():
        base = root / (TERM if what == "place_handed(" else SHELL)
        found = {str(p.relative_to(base)) for p in base.rglob("*.rs") if what in p.read_text()}
        out += [f"{f} writes a handed line ({what})" for f in sorted(found - files)]
    return out


def handed(root: Path) -> list:
    tool = names(root)
    if not tool:
        return [f"no tool tree read from {TREES}"]
    out = writers(root)
    tiles = re.findall(r'ToolApp \{ label: b"([^"]*)", service: b"([^"]*)" \}', (root / TILES).read_text())
    if not tiles:
        out.append(f"no tile read from {TILES}")
    for label, service in tiles:
        if {label, service, service.removeprefix("tool.")} & tool:
            out.append(f"TOOL_APPS: the tile {label} hands the Terminal a tool of a tool tree")
    bare = re.search(r"const RUNS_BARE: \[&\[u8\]; \d+\] = \[([^\]]*)\];", (root / COMMAND).read_text())
    if bare is None:
        out.append(f"no RUNS_BARE read from {COMMAND}")
    else:
        out += [f"RUNS_BARE runs {n} bare" for n in re.findall(r'b"([^"]*)"', bare.group(1)) if n in tool]
    if LINUX_LINE not in (root / LINUX).read_text() or "linux" in tool:
        out.append("linux_command hands a line other than run:linux <package>")
    store = (root / STORE).read_text()
    if store.count("format!(") != 1 or STORE_LINE not in store:
        out.append("store_start hands a line other than cd <home> && nonos dev run <app>")
    else:
        words = [part.split()[0] for part in STORE_LINE.split('"')[1].split("&&")]
        out += [f"store_start runs {w}" for w in words if w in tool]
    for line in (root / "userland/apps.list").read_text().splitlines():
        fields = line.split()
        if fields and not fields[0].startswith("#") and set(fields[:2]) & tool:
            out.append(f"apps.list names {fields[0]}, a tool of a tool tree")
    return out
