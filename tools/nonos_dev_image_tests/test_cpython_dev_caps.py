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

"""ProcessSpawn reaches cpython on a development image alone: its release
row neither requires, offers nor ceilings it, the development set adds that
bit and no other, the release tool list keeps 0x15D, and the kernel adds
the bit in configure_embedded, which holds the listed tools, under
nonos-dev-attest."""

import json
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent.parent
PROCESS_SPAWN = 1 << 44
TOOLS = ROOT / "src/userspace/tool_capsules"


def row(name):
    rows = json.loads((ROOT / "tools/nix" / name).read_text())
    return next(r for r in rows if r["slug"] == "cpython")


def flat(path):
    return " ".join((TOOLS / path).read_text().split())


class CpythonDevCaps(unittest.TestCase):
    def test_the_release_row_holds_no_spawn(self):
        release = row("capsules.json")
        for field in ("required_caps", "optional_caps", "caps_ceiling"):
            self.assertEqual(int(release[field], 16) & PROCESS_SPAWN, 0, field)

    def test_the_development_set_adds_spawn_alone(self):
        self.assertEqual(int(row("capsules-dev.json")["dev_optional_caps"], 16), PROCESS_SPAWN)

    def test_the_listed_entry_keeps_the_release_caps(self):
        apps = flat("apps.rs")
        entry = apps[apps.index('"tool.cpython"'):]
        self.assertEqual(entry[:entry.index(")")].split(", ")[-1].strip(), "0x15D")

    def test_the_kernel_grants_it_under_the_development_gate(self):
        text = flat("dev_tools.rs")
        body = text[text.index("pub(super) fn configure_embedded"):]
        gated = body[body.index('#[cfg(feature = "nonos-dev-attest")] {'):body.index('#[cfg(not(feature = "nonos-dev-attest"))]')]
        grant = ('if let Some(cpython) = tools.iter_mut().find(|tool| tool.name == "tool.cpython") { '
                 'cpython.caps |= crate::capabilities::Capability::ProcessSpawn.bit(); }')
        self.assertIn(grant, gated)
        self.assertLess(gated.index(grant), gated.index(" tools }"), "granted after the list is returned")

    def test_the_listed_tools_pass_through_configure_embedded(self):
        self.assertIn("super::dev_tools::configure_embedded(super::apps::listed_tools())", flat("registry.rs"))


if __name__ == "__main__":
    unittest.main()
