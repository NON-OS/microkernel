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

"""A capability a capsule takes on development images first
(CAPSULE_DEV_OPTIONAL_CAPS, tools/nix/capsules-dev.json): a development seal
adds it to that capsule optional caps and ceiling, and to those of no other; a
release seal never reads it. The DrivePackages of the vfs (bit 48), for /pkg, is
the first, until the release trust set is sealed again with it."""

import json
import sys
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent.parent
sys.path.insert(0, str(ROOT / "tools"))

from nonos_seal import capsules  # noqa: E402

DRIVE_PACKAGES = 1 << 48


def sealed(development):
    old = capsules.DEVELOPMENT
    capsules.DEVELOPMENT = development
    try:
        return {e["slug"]: e for e in capsules.catalogue()}
    finally:
        capsules.DEVELOPMENT = old


class DevCaps(unittest.TestCase):
    def setUp(self):
        import os
        self.cwd = os.getcwd()
        os.chdir(ROOT)
        self.addCleanup(os.chdir, self.cwd)

    def test_a_development_seal_gives_the_vfs_drive_packages_and_a_release_does_not(self):
        rel, dev = sealed(False)["vfs"], sealed(True)["vfs"]
        for caps in ("optional_caps", "caps_ceiling"):
            self.assertEqual(int(rel[caps], 16) & DRIVE_PACKAGES, 0, f"release {caps}")
            self.assertEqual(int(dev[caps], 16), int(rel[caps], 16) | DRIVE_PACKAGES, f"development {caps}")
        self.assertEqual(dev["required_caps"], rel["required_caps"], "required caps are the release's")

    def test_no_other_capsule_changes(self):
        rel, dev = sealed(False), sealed(True)
        changed = [s for s in rel if s != "vfs" and rel[s] != dev[s]]
        self.assertEqual(changed, [])

    def test_the_vfs_row_is_the_one_naming_caps(self):
        rows = json.loads((ROOT / "tools/nix/capsules-dev.json").read_text())
        named = {r["slug"]: r["dev_optional_caps"] for r in rows if r["dev_optional_caps"]}
        self.assertEqual(named, {"vfs": hex(DRIVE_PACKAGES)})


if __name__ == "__main__":
    unittest.main()
