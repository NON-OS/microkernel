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
"""The installer walk, setup.json, read without a guest: every step of a
known form, every box, click and button search on the 1280 by 800 screen,
every typed text with keys and every wait with a timeout, so a broken step
fails here before it costs a boot.

    python3 -m unittest benchmarks/app-start/test_setup.py"""

import json
import os
import sys
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

import apps  # noqa: E402
import walk  # noqa: E402


class Setup(unittest.TestCase):
    def test_the_setup_walk_is_well_formed(self):
        with open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "setup.json")) as f:
            steps = json.load(f)
        on = lambda x, y: 0 <= x < 1280 and 0 <= y < 800
        for i, s in enumerate(steps):
            if "wait" in s:
                self.assertGreater(s["timeout"], 0, i)
                if s["wait"] == "pixel":
                    self.assertTrue(on(*s["at"]) and len(bytes.fromhex(s["rgb"])) == 3, i)
                else:
                    x, y, w, h = s["box"]
                    self.assertTrue(w > 0 and h > 0 and on(x, y) and on(x + w - 1, y + h - 1) and s["settle"] > 0, i)
                    if "title" in s:
                        tx, ty, tw, th = s["title"]
                        self.assertTrue(on(tx, ty) and on(tx + tw - 1, ty + th - 1), i)
            elif "press" in s:
                x, y, w, h = s["box"]
                self.assertTrue(len(bytes.fromhex(s["press"])) == 3 and on(x, y) and on(x + w - 1, y + h - 1), i)
                self.assertTrue(s["min"] > 0 and s["timeout"] > 0, i)
            elif "click" in s:
                self.assertTrue(on(*s["click"]), i)
            elif "type" in s:
                walk.keys(s["type"])
            else:
                self.assertTrue(s["key"] and all(k.replace("_", "").isalnum() for k in s["key"].split("+")), i)
        self.assertEqual(steps[0]["wait"], "pixel")
        self.assertTrue(any("label" in s for s in steps))

    def test_every_application_has_a_name_and_a_search_that_types(self):
        with open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "apps.json")) as f:
            apps = json.load(f)
        self.assertTrue(apps)
        for a in apps:
            self.assertTrue(a["name"], a)
            walk.keys(a["search"])
        self.assertEqual(len({a["name"] for a in apps}), len(apps))

    def test_an_application_is_timed_from_return_to_its_held_window(self):
        steps = apps.steps("Text Editor", "text editor")
        self.assertEqual([s.get("key") for s in steps if "key" in s], ["meta_l", "ret", "alt+f4"])
        self.assertEqual([s["label"] for s in steps if "label" in s], ["Text Editor start"])
        self.assertEqual(steps[steps.index({"key": "ret"}) + 1]["label"], "Text Editor start")
        self.assertEqual(steps[apps.OPENED]["label"], "Text Editor start")
        self.assertEqual(apps.steps("System Monitor", "system monitor", 50000)[apps.OPENED]["still"], 50000)


if __name__ == "__main__":
    unittest.main()
