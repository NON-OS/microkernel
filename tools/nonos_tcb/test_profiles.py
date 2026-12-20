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
"""The profiles against the tree: `without` replaces a feature that brings a
dropped one in by its members, every resolved profile keeps every dropped
feature out of what it turns on, and the standard profile still reads as
`tools/nix/config.nix` and `nonos.toml` state it."""

import unittest
from pathlib import Path

from . import profiles

ROOT = Path(__file__).resolve().parents[2]
TOY = {"all": ["gui", "debug"], "gui": ["fb"], "debug": [], "fb": []}


class Profiles(unittest.TestCase):
    def test_without_replaces_by_members(self):
        self.assertEqual(profiles.without(TOY, ["debug"], ["all"]), ["gui"])
        self.assertEqual(profiles.without(TOY, ["fb"], ["all"]), ["debug"])

    def test_no_profile_turns_a_dropped_feature_on(self):
        features = profiles.table(ROOT)
        for p in profiles.PROFILES:
            _, _, fs = profiles.resolve(ROOT, p)
            on = profiles.closure(features, fs.split(","))
            self.assertFalse(set(p[3]) & set(on), p[0])
            self.assertTrue(set(fs.split(",")) <= set(features), p[0])

    def test_standard_matches_its_sources(self):
        nix = (ROOT / "tools/nix/config.nix").read_text()
        self.assertIn('kernel = [ "microkernel-full-gui" "nonos-server" ];', nix)
        self.assertIn('drop = debugFeatures ++ sharedGroupFeatures;', nix)
        self.assertIn('debugFeatures = [ "capsule-serial-debug" ];', nix)
        self.assertIn('sharedGroupFeatures = [ "nonos-shared-group-posture" ];', nix)
        self.assertIn('lib.optional (loader != "dev-qemu") "nonos-release"', nix)
        self.assertIn('profile = "standard"', (ROOT / "nonos.toml").read_text())


if __name__ == "__main__":
    unittest.main()
