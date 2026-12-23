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
"""The application walks one after another, against a fake guest on a
virtual clock whose screen never changes: every walk stops, each after
Escape and Alt+F4 twice cleared what was open before it, and each stop keeps its
frame and leaves the overview.

    python3 -m unittest benchmarks/app-start/test_apps.py"""

import os
import sys
import tempfile
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

import apps  # noqa: E402
from test_walk import Fake  # noqa: E402


class Apps(unittest.TestCase):
    def test_each_walk_starts_clear_and_a_stop_is_kept(self):
        g = Fake([(0, (9, 9, 9))])
        with tempfile.TemporaryDirectory() as d:
            figures, stops = apps.run_all(g, [("Console", "console", 200), ("Web", "web", 200)], d)
            self.assertEqual(sorted(os.listdir(d)), ["stopped-console-1.png", "stopped-web-1.png"])
        self.assertEqual((figures, stops), ([], ["Console stopped at step 1", "Web stopped at step 1"]))
        close = [["esc"], ["alt", "f4"], ["alt", "f4"]]
        # Before each walk Escape and two closes, then Super, then Escape twice to leave the overview.
        # The first walk is cleared twice, the Install window coming up late.
        self.assertEqual(g.sent, close * 2 + [["meta_l"], ["esc"], ["esc"]] + close + [["meta_l"], ["esc"], ["esc"]])


if __name__ == "__main__":
    unittest.main()
