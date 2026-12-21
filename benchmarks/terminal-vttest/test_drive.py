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
"""The rules of the vttest walk, without vttest: what counts as a pause,
which menu is the main one, how many items a menu holds, and how a test
that stops on a screen the walk cannot answer is reported.

    python3 -m unittest benchmarks/terminal-vttest/test_drive.py"""

import os
import sys
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

import drive  # noqa: E402


class FakeTerm:
    """settle() stand-in: hands out screens in order, records what is sent."""

    def __init__(self, screens):
        self.screens, self.sent = list(screens), []

    def settle(self, *_):
        return self.screens.pop(0) if self.screens else ""


class Drive(unittest.TestCase):
    def setUp(self):
        self.saved = drive.settle, drive.os.write

    def tearDown(self):
        drive.settle, drive.os.write = self.saved

    def test_a_pause_is_seen_mid_screen_or_on_the_last_line(self):
        self.assertTrue(drive.paused("****\n* Push <RETURN> *\n****"))
        self.assertTrue(drive.paused("keys\n\nPress each key. Finish with RETURN:\n\n"))
        self.assertFalse(drive.paused("RETURN is a key\nEnter choice number (0 - 4):"))

    def test_menu_items_are_read_from_the_prompt(self):
        self.assertEqual(drive.ITEMS.search("   Enter choice number (0 - 12): ")[1], "12")

    def test_pauses_stop_at_a_menu_and_save_each_screen(self):
        fake, saved = FakeTerm(["a Push <RETURN>", "Enter choice number (0 - 3):"]), []
        drive.settle = fake.settle
        drive.os.write = lambda fd, b: fake.sent.append(b)
        n, screen = drive.pauses(0, None, "first Push <RETURN>", lambda t, i, s: saved.append(i), 3, 0, 5, 10)
        self.assertEqual((n, saved, fake.sent), (2, [1, 2], [b"\r", b"\r"]))
        self.assertIn("Enter choice number", screen)

    def test_a_known_bug_item_is_left_with_zero(self):
        fake = FakeTerm(["Enter choice number (0 - 9):"])
        drive.settle = fake.settle
        drive.os.write = lambda fd, b: fake.sent.append(b)
        drive.pauses(0, None, "Enter 0 to exit, 1 to try again.", lambda *a: None, 9, 0, 5, 10)
        self.assertEqual(fake.sent, [b"0\r"])

    def test_an_unanswerable_screen_is_saved_and_stops_the_test(self):
        saved = []
        n, screen = drive.pauses(0, None, "Type your name:", lambda t, i, s: saved.append(i), 5, 2, 5, 10)
        self.assertEqual((n, screen, saved), (2, None, ["stop"]))


if __name__ == "__main__":
    unittest.main()
