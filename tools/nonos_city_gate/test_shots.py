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
"""The shots' names, and the looks the capsule steps through."""

import os
import re
import unittest

from .shots import LOOKS, names

SOURCE = os.path.join(os.path.dirname(__file__), "../../userland/capsule_city/src/city/looks.rs")


class Shots(unittest.TestCase):
    def test_one_shot_per_look_beside_out(self):
        got = names("/g/gate/shots.json", "1920x1080")
        self.assertEqual(got, [f"/g/gate/shots-{l}-1920x1080.png" for l in LOOKS])

    def test_the_capsule_steps_through_the_same_looks_in_order(self):
        with open(SOURCE) as f:
            src = f.read()
        order = re.findall(r"Look::(\w+) => Look::(\w+)", src)
        self.assertEqual([a.lower() for a, _ in order], list(LOOKS))
        self.assertEqual(order[-1][1].lower(), LOOKS[0], "the last steps back to the first")


if __name__ == "__main__":
    unittest.main()
