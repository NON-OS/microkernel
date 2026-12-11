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
"""LocalSign and ProcessSpawn reach the Terminal on a development image
alone: the terminal of the release catalogue neither requires, may ask for nor
is ceilinged at either bit, the optional caps of the development set are exactly
those two, and the kernel asks for them only under nonos-dev-attest. A
release terminal mints no tag and starts no local program; a signer
capsule is the release shape, not this."""

import json
import re
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent.parent
LOCAL_SIGN, PROCESS_SPAWN = 1 << 33, 1 << 44


def terminal(path):
    rows = json.loads((ROOT / path).read_text())
    return next(r for r in rows if r["slug"] == "terminal")


class TerminalDevCaps(unittest.TestCase):
    def test_a_release_terminal_holds_neither(self):
        t = terminal("tools/nix/capsules.json")
        for field in ("required_caps", "optional_caps", "caps_ceiling"):
            self.assertEqual(int(t[field], 16) & (LOCAL_SIGN | PROCESS_SPAWN), 0, field)

    def test_the_development_set_adds_exactly_those_two(self):
        self.assertEqual(int(terminal("tools/nix/capsules-dev.json")["dev_optional_caps"], 16),
                         LOCAL_SIGN | PROCESS_SPAWN)

    def test_the_kernel_asks_for_them_only_on_a_development_kernel(self):
        text = (ROOT / "src/userspace/capsule_terminal/spawn.rs").read_text()
        body = re.search(r"const fn dev_build_caps\(\) -> u64 \{(.*?)\n\}", text, re.S).group(1)
        self.assertRegex(body, r'if cfg!\(feature = "nonos-dev-attest"\) \{\s*Capability::LocalSign\.bit\(\) '
                               r'\| Capability::ProcessSpawn\.bit\(\)\s*\} else \{\s*0\s*\}')
        bits = re.search(r"fn terminal_caps\(\) -> u64 \{(.*?)\n\}", text, re.S).group(1)
        self.assertNotIn("LocalSign", bits)
        self.assertNotIn("ProcessSpawn", bits)
        self.assertIn("dev_build_caps()", bits)


if __name__ == "__main__":
    unittest.main()
