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
"""The relay relays both Debian archives a development image dials it for:
the mirror nonos.toml names (linux_debian) and the dated archive the flake
compiles in (capsules.nix NONOS_DEB_KEPT), which the pinned .debs of a
listing come from. Run: python3 -m unittest discover -s tools/nonos_mirror_relay -t tools"""

import ast
import re
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]


def relayed() -> set:
    tree = ast.parse((ROOT / "tools/nonos-mirror-relay").read_text())
    (node,) = [n for n in tree.body if isinstance(n, ast.Assign) and getattr(n.targets[0], "id", "") == "HOSTS"]
    return ast.literal_eval(node.value)


class Hosts(unittest.TestCase):
    def test_both_debian_archives_are_relayed(self):
        toml = re.search(r'^linux_debian = "([^"]*)"', (ROOT / "nonos.toml").read_text(), re.M).group(1)
        kept = re.search(r"export NONOS_DEB_KEPT=(\S+)", (ROOT / "tools/nix/capsules.nix").read_text()).group(1)
        names = {at.rsplit(":", 1)[0] for at in (toml, kept)}
        self.assertEqual(names, {"kali.download", "old.kali.org"})
        self.assertLessEqual(names, relayed())


if __name__ == "__main__":
    unittest.main()
