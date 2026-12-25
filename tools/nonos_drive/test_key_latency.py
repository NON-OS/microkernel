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
# along with this program. If not, see <https:#www.gnu.org/licenses/>.

"""The plan and the arithmetic of tools/nonos-key-latency: the kept-mode
walk, a new screen told from the idle desktop's, percentiles, the report
line, and the steps of a write."""

import unittest

from nonos_drive import key_latency as k


class Walk(unittest.TestCase):
    def test_the_mode_screen_takes_the_kept_mode(self):
        walk = ["then:[SETUP] screen 5 of 14: lock:300", "key:ret", k.MODE, "key:ret", "x"]
        self.assertEqual(k.kept(walk), walk[:3] + ["key:end"] + walk[3:])

    def test_a_walk_with_no_mode_screen_is_refused(self):
        with self.assertRaises(ValueError):
            k.kept(["key:ret"])

    def test_the_shared_walk_reaches_the_mode_screen(self):
        from pathlib import Path
        from nonos_drive import burst
        root = Path(__file__).resolve().parents[2]
        walk = burst.prelude_steps((root / burst.PRELUDE).read_text())
        self.assertIn("key:end", k.kept(walk))


class Screens(unittest.TestCase):
    def test_a_blinking_cursor_is_not_a_new_screen(self):
        seen = {k.digest(b"cursor on"), k.digest(b"cursor off")}
        self.assertIsNone(k.first_new(seen, [b"cursor off", b"cursor on"]))
        self.assertEqual(k.first_new(seen, [b"cursor on", b"launcher up", b"cursor off"]), 1)


class Numbers(unittest.TestCase):
    def test_percentiles_are_nearest_rank(self):
        xs = list(range(1, 101))
        self.assertEqual((k.percentile(xs, 50), k.percentile(xs, 95)), (50, 95))
        self.assertEqual(k.percentile([7.0], 95), 7.0)
        self.assertIsNone(k.percentile([], 50))

    def test_a_phase_says_its_numbers_and_what_it_missed(self):
        s = k.summary([100.0, 120.0, 900.0], 2)
        self.assertEqual(k.said("during the write", s),
                         "during the write: 3 keys, median 120 ms, 95th 900 ms, longest 900 ms, "
                         "2 brought no new screen")
        self.assertEqual(k.said("idle", k.summary([], 5)), "idle: no key brought a new screen (5 missed)")


class Writes(unittest.TestCase):
    def test_each_write_makes_a_file_and_keeps_it(self):
        self.assertEqual(k.write_steps(3, 400000),
                         ["type:seq 1 400000 > /docs/w3", "key:ret", "wait:5",
                          "type:nox keep /docs/w3", "key:ret"])

    def test_the_lines_it_waits_on_are_the_machine_s(self):
        root = __import__("pathlib").Path(__file__).resolve().parents[2]
        kernel = (root / "src/syscall/microkernel/store_write.rs").read_text()
        full = (root / "userland/capsule_vfs/src/server/handlers/full_said.rs").read_text()
        self.assertIn('b"' + k.LANDED + r'\n"', kernel)
        self.assertIn(k.FULL, full)


if __name__ == "__main__":
    unittest.main()
