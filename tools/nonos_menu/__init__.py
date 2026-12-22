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

"""make menu: the component choice of tools/nonos-config on one full screen.

The catalogue is what `tools/nonos-config --list` prints, the starting
point is the .nonos-config already written (or the full set), and the menu
saves by running tools/nonos-config with flags, so that tool stays the one
writer of .nonos-config. The anti-rollback index is shown and kept; the menu
never changes it. Without a terminal the numbered prompts of
tools/nonos-config run instead."""

import os
import re
import subprocess

CONFIG = ".nonos-config"
TOOL = "tools/nonos-config"
AREAS = ("System capsules", "Drivers", "Network stack", "Applications")
VAR = re.compile(r"^(NONOS_[A-Z_]+)\s*:?=\s*(.*)$")


class Choice:
    """What the menu edits: the catalogue by area, the slugs on, the two
    attestation switches, and the rollback index it carries unchanged."""

    def __init__(self, areas, mandatory, on, attest=1, kernel_attest=1, rollback="1"):
        self.areas = areas
        self.mandatory = set(mandatory)
        self.on = set(on) | self.mandatory
        self.attest = attest
        self.kernel_attest = kernel_attest
        self.rollback = rollback

    def toggle(self, slug):
        """Turn a slug off or on; a mandatory one stays on. Returns whether it changed."""
        if slug in self.mandatory:
            return False
        self.on ^= {slug}
        return True

    def args(self):
        """The flags of tools/nonos-config that write exactly this choice."""
        known = {s for slugs in self.areas.values() for s, _ in slugs}
        return ["--components", ",".join(sorted(self.on & known)),
                "--attest", str(self.attest), "--kernel-attest", str(self.kernel_attest),
                "--rollback", str(self.rollback)]


def parse_list(text):
    """{area: [(slug, feature)]} from the output of --list."""
    areas, area = {}, None
    for line in text.splitlines():
        if line.endswith(":") and not line.startswith(" "):
            area = line[:-1]
            areas[area] = []
        elif line.startswith("  ") and area:
            parts = line.split()
            if len(parts) >= 2:
                areas[area].append((parts[0], parts[1]))
    return areas


def parse_config(text):
    """The NONOS_* values of a .nonos-config."""
    out = {}
    for line in text.splitlines():
        m = VAR.match(line.strip())
        if m:
            out[m.group(1)] = m.group(2).strip()
    return out


def mandatory(tool_text):
    """MANDATORY_SLUGS as tools/nonos-config sets it."""
    m = re.search(r'^MANDATORY_SLUGS="([^"]*)"', tool_text, re.M)
    return m.group(1).split() if m else []


def slugs_of(features, areas):
    """The slugs whose features a --print-features string names."""
    wanted = set(f for f in re.split(r"[,\s]+", features) if f)
    return {s for slugs in areas.values() for s, f in slugs if f in wanted}


def run_tool(root, *args):
    root = os.path.abspath(root)
    return subprocess.run([os.path.join(root, TOOL), *args], cwd=root, capture_output=True,
                          text=True, check=True).stdout


def load(root):
    """The choice as the tree and its .nonos-config stand."""
    areas = parse_list(run_tool(root, "--list"))
    with open(os.path.join(root, TOOL), encoding="utf-8") as f:
        must = mandatory(f.read())
    path = os.path.join(root, CONFIG)
    if os.path.exists(path):
        with open(path, encoding="utf-8") as f:
            cfg = parse_config(f.read())
        return Choice(areas, must, cfg.get("NONOS_CUSTOM_SLUGS", "").split(),
                      int(cfg.get("NONOS_ATTEST", "1") or 1), int(cfg.get("NONOS_STARK_KERNEL_ATTEST", "1") or 1),
                      cfg.get("NONOS_ROLLBACK_INDEX", "1") or "1")
    return Choice(areas, must, slugs_of(run_tool(root, "--seed", "full", "--print-features"), areas))


def seed(choice, root, name):
    """Start the choice again from a seed of tools/nonos-config."""
    choice.on = slugs_of(run_tool(root, "--seed", name, "--print-features"), choice.areas) | choice.mandatory


def save(choice, root):
    return run_tool(root, *choice.args())
