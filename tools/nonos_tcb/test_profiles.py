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
"""The profile resolver over a planted feature table: `without` replaces a
feature that brings a dropped one in by its members, and `features_of`
keeps each feature once and refuses a feature the table lacks and a drop
that something still turns on."""

import unittest

from . import profiles

TOY = {"all": ["gui", "debug"], "gui": ["fb"], "debug": [], "fb": [],
       "tied": ["gui", "debug"], "wrap": ["tied"]}


class Profiles(unittest.TestCase):
    def test_without_replaces_by_members(self):
        self.assertEqual(profiles.without(TOY, ["debug"], ["all"]), ["gui"])
        self.assertEqual(profiles.without(TOY, ["fb"], ["all"]), ["debug"])

    def test_features_of_keeps_each_once(self):
        p = ("toy", "x.json", ["all", "gui"], ["debug"])
        self.assertEqual(profiles.features_of(TOY, p), ["gui"])

    def test_unknown_feature_is_refused(self):
        with self.assertRaises(SystemExit):
            profiles.features_of(TOY, ("toy", "x.json", ["nope"], []))

    def test_drop_is_out_of_everything_turned_on(self):
        p = ("toy", "x.json", ["wrap"], ["debug"])
        got = profiles.features_of(TOY, p)
        self.assertEqual(got, ["gui"])
        self.assertNotIn("debug", profiles.closure(TOY, got))


if __name__ == "__main__":
    unittest.main()
