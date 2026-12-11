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
import tempfile
import unittest

from nonos_selftest.test_png import encode

from .shots import LOOKS, judge, names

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


def shot(w, h, rows):
    """A PNG, as QEMU writes the shots, whose top `rows` rows are white over black."""
    rgb = bytes((255, 255, 255)) * (w * rows) + bytes(3) * (w * (h - rows))
    return encode(w, h, rgb)


class Judge(unittest.TestCase):
    def setUp(self):
        self.png = os.path.join(tempfile.mkdtemp(), "shots-model-1920x1080.png")

    def write(self, data):
        with open(self.png, "wb") as f:
            f.write(data)

    def test_a_black_city_fails_the_gate(self):
        self.write(shot(64, 36, 0))
        with self.assertRaises(RuntimeError) as e:
            judge(self.png)
        self.assertIn("one colour", str(e.exception))
        self.assertIn(self.png, str(e.exception))

    def test_a_drawn_city_passes(self):
        self.write(shot(64, 36, 12))
        judge(self.png)

    def test_an_unreadable_shot_fails_the_gate(self):
        self.write(b"\x89PNG\r\n\x1a\n")
        with self.assertRaises(ValueError):
            judge(self.png)

if __name__ == "__main__":
    unittest.main()
