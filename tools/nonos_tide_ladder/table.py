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
"""The classes as abi/engine.toml lays them out, and the model set files
as userland/tide_engine/MODELS.md lists them."""

import os

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..")
ENGINE = os.path.join(ROOT, "abi", "engine.toml")
MODELS = os.path.join(ROOT, "userland", "tide_engine", "MODELS.md")

# The memory each class is booted with: what a machine of the class has.
MEMORY = {"4g": "4096M", "8g": "8192M", "16g": "16384M", "32g": "32768M", "64g": "65536M"}
# Boots that are not classes of the ABI: R4 (`r4`).
BOOTS = {"16g-r4": "16384M"}


def memory(name):
    """The memory a class or a named boot runs at."""
    return MEMORY.get(name) or BOOTS[name]


def sections(text):
    """Each [section] key = value pairs, comments dropped, quotes off."""
    out, current = {}, None
    for raw in text.splitlines():
        line = raw.split(" #")[0].strip()
        if line.startswith("["):
            current = out.setdefault(line.strip("[]"), {})
        elif current is not None and "=" in line and not line.startswith("#"):
            key, value = line.split("=", 1)
            current[key.strip()] = value.strip().strip('"')
    return out


def classes(text=None):
    """[(name, free_mib, agents, [(tier, role, mode)])], smallest first."""
    s = sections(text if text is not None else open(ENGINE).read())
    out = []
    for name in s["tiers_v1"]["classes"].split():
        c = s[f"tier_{name}"]
        members = [tuple(m.split(":")[:3]) for m in c["members"].split()]
        out.append((name, int(c["free_mib"]), int(c["agents"]), members))
    return out


def files(text=None):
    """{tier: [(file, bytes)]}, the parts of a split model in order."""
    out, tier = {}, None
    for line in (text if text is not None else open(MODELS).read()).splitlines():
        cells = [c.strip() for c in line.split("|")]
        if len(cells) > 4 and cells[2].endswith(".gguf"):
            tier = cells[1] or tier
            out.setdefault(tier, []).append((cells[2], int(cells[3])))
    return out
