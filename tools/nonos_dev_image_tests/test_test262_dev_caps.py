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

"""ProcessSpawn reaches the test262 runner on a development image alone:
the release catalogue neither requires, offers nor ceilings it, the
development set adds that bit and no other, and the kernel adds it in
push, once the entry is in the list, under the gate of the entry. (In
configure_embedded it would never apply: that list holds the listed tools
alone.)"""

import json
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent.parent
PROCESS_SPAWN = 1 << 44
TOOLS = ROOT / "src/userspace/tool_capsules/dev_tools.rs"


def row(name):
    rows = json.loads((ROOT / "tools/nix" / name).read_text())
    return next(r for r in rows if r["slug"] == "test262")


class Test262DevCaps(unittest.TestCase):
    def test_the_release_row_holds_no_spawn(self):
        release = row("capsules.json")
        self.assertTrue(release["dev_only"])
        for field in ("required_caps", "optional_caps", "caps_ceiling"):
            self.assertEqual(int(release[field], 16) & PROCESS_SPAWN, 0, field)

    def test_the_development_set_adds_spawn_alone(self):
        self.assertEqual(int(row("capsules-dev.json")["dev_optional_caps"], 16), PROCESS_SPAWN)

    def test_the_kernel_grants_it_in_push_under_the_gate_of_the_entry(self):
        text = " ".join(TOOLS.read_text().split())
        push = text[text.index("pub(super) fn push"):text.index("pub(super) fn configure_embedded")]
        grant = ('#[cfg(all(feature = "nonos-dev-attest", feature = "nonos-capsule-test262"))] { '
                 'if let Some(test262) = tools.iter_mut().find(|tool| tool.name == "tool.test262") { '
                 'test262.caps |= crate::capabilities::Capability::ProcessSpawn.bit(); } }')
        self.assertIn(grant, push, "no gated ProcessSpawn grant to tool.test262 in push")
        self.assertGreater(push.index(grant), push.index("]);"), "granted before the entry is in the list")
        entry = push[push.index('"tool.test262"'):]
        self.assertNotIn("tool_start_caps", entry[:entry.index("),")], "LocalSign asked with it")

if __name__ == "__main__":
    unittest.main()
