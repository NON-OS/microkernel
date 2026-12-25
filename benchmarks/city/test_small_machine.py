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
"""The lines of the small-machine run, held on output written here."""

import os
import sys
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

from small_machine import lines, verdict  # noqa: E402

CITY = (
    "Model city 3840x2160: median 44.04 ms, 90th 51.66 ms, heap peak 8.0 MiB, held 7.9 MiB, drawn\n"
    "Neon megacity 3840x2160: draws itself from 32 MiB\n"
    "Neon megacity 1920x1080: median 6.84 ms, 90th 7.02 ms, heap peak 45.6 MiB, held 44.8 MiB, drawn\n"
)
DESK = "chrome after a menu click at 3840x2160, scale 8 quarters: mean 6.89 ms, p99 8.02 ms\n"


class Lines(unittest.TestCase):
    def test_each_frame_line_of_the_city_is_one_line_in_its_order(self):
        self.assertEqual(lines("city", CITY), [
            "SMALL-MACHINE: city Model city 3840x2160 median_ms=44.04 p90_ms=51.66 heap_mib=8.0",
            "SMALL-MACHINE: city Neon megacity 1920x1080 median_ms=6.84 p90_ms=7.02 heap_mib=45.6",
        ])

    def test_the_desktop_line_keeps_its_mean_and_its_99th(self):
        self.assertEqual(lines("desktop", DESK), ["SMALL-MACHINE: desktop 3840x2160 mean_ms=6.89 p99_ms=8.02"])
        self.assertEqual(lines("desktop", CITY), [])


FIVE = (
    "five windows drag front 3840x2160: frame median 1.95 ms, 99th 4.17 ms, 2140631 px a frame\n"
    "five windows heap peak 136.5 MiB\n"
)
SHELL = (
    "five windows shell close and open 3840x2160: mean 1.12 ms, 99th 1.60 ms\n"
    "five windows shell heap peak 95.0 MiB\n"
)
BOOTED = (
    "five windows booted shell whole 3840x2160: mean 10.22 ms, 99th 10.71 ms\n"
    "five windows booted shell heap past its backings 3840x2160 0.0 MiB\n"
)


class Five(unittest.TestCase):
    def test_the_compositor_s_scenes_and_its_heap(self):
        self.assertEqual(lines("five", FIVE), [
            "SMALL-MACHINE: five drag front 3840x2160 median_ms=1.95 p99_ms=4.17",
            "SMALL-MACHINE: five heap_mib=136.5",
        ])

    def test_the_shell_s_repaints_and_its_heap(self):
        self.assertEqual(lines("five shell", SHELL), [
            "SMALL-MACHINE: five shell close and open 3840x2160 mean_ms=1.12 p99_ms=1.60",
            "SMALL-MACHINE: five shell heap_mib=95.0",
        ])
        self.assertEqual(lines("five", SHELL), [], "the shell's lines are not the compositor's")

    def test_the_booted_shell_s_repaints_and_its_heap_past_its_backings(self):
        self.assertEqual(lines("five booted", BOOTED), [
            "SMALL-MACHINE: five booted whole 3840x2160 mean_ms=10.22 p99_ms=10.71",
            "SMALL-MACHINE: five booted 3840x2160 heap_past_backings_mib=0.0",
        ])
        self.assertEqual(lines("five shell", BOOTED), [], "the booted lines are not the shell's")
        self.assertEqual(lines("five booted", SHELL), [], "nor the shell's the booted ones")


TEN = (
    "ten windows drag back 3840x2160: frame median 1.64 ms, 99th 4.26 ms, 2135435 px a frame\n"
    "ten windows 3840x2160: the first frame of ten new windows median 23.22 ms, worst 25.04 ms\n"
    "ten windows 3840x2160: the compositor's own heap 31.6 MiB\n"
    "ten windows heap peak 176.1 MiB\n"
)


class Ten(unittest.TestCase):
    def test_the_ten_window_scenes_and_the_compositor_s_own_heap(self):
        self.assertEqual(lines("ten", TEN), [
            "SMALL-MACHINE: ten drag back 3840x2160 median_ms=1.64 p99_ms=4.26",
            "SMALL-MACHINE: ten first frame 3840x2160 median_ms=23.22 worst_ms=25.04",
            "SMALL-MACHINE: ten 3840x2160 compositor_heap_mib=31.6",
        ])
        self.assertEqual(lines("five", TEN), [], "the ten lines are not the five's")


NOGPU = """no gpu switcher 3840x2160: frame median 1.17 ms, 99th 1.28 ms, compose 0.92 ms, copy 0.24 ms, 691200 px a frame
no gpu drag without chrome 1024x768: frame median 0.23 ms, 99th 0.30 ms, compose 0.15 ms, copy 0.08 ms, 201243 px a frame
"""


class NoGpu(unittest.TestCase):
    def test_the_desktop_with_the_chrome_and_no_graphics_card(self):
        self.assertEqual(lines("no gpu", NOGPU), [
            "SMALL-MACHINE: no gpu switcher 3840x2160 median_ms=1.17 p99_ms=1.28",
        ], "the run without the chrome is a comparison, not a line")
        self.assertEqual(lines("ten", NOGPU), [], "the no-gpu lines are not the ten's")


RESIZE = """resize no gpu 1024x768 frame: median 0.33 ms, 99th 0.52 ms
resize no gpu 3840x2160 content: median 2.37 ms, 99th 3.80 ms
"""


class SettingsResize(unittest.TestCase):
    def test_the_frame_and_the_content_of_a_resized_window(self):
        self.assertEqual(lines("settings resize", RESIZE), [
            "SMALL-MACHINE: settings resize frame 1024x768 median_ms=0.33 p99_ms=0.52",
            "SMALL-MACHINE: settings resize content 3840x2160 median_ms=2.37 p99_ms=3.80",
        ])
        self.assertEqual(lines("no gpu", RESIZE), [], "the Settings lines are not the compositor's")


class Verdict(unittest.TestCase):
    def test_a_run_to_its_end_within_the_limit_passes(self):
        self.assertEqual(verdict("city", 0, 88678, 256), "SMALL-MACHINE: city peak_rss_mib=86.6 cap_mib=256 PASS")

    def test_a_run_past_the_limit_or_cut_short_fails(self):
        self.assertTrue(verdict("city", 0, 300 * 1024, 256).endswith("FAIL"))
        self.assertTrue(verdict("city", -6, 1024, 256).endswith("FAIL"), "a run the limit ended")


if __name__ == "__main__":
    unittest.main()
