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
"""The showcase screens, frame times and index, read without QEMU."""

import json
import os
import re
import tempfile
import unittest

from nonos_city_gate.showcase import SCREENS, shoot
from nonos_city_gate.showcase_lines import frame_time, index, shell_readings, spread, write_index

HERE = os.path.dirname(os.path.abspath(__file__))
SHELL_FT = os.path.join(HERE, "../../userland/capsule_desktop_shell/src/frametime.rs")
APPS = os.path.join(HERE, "../../userland/capsule_desktop_shell/src/state/apps/table.rs")

CITY_A = "[CITY-FT] 16 agents, recorded log: frames=60 total_ms=600 paint_fps=100 at 1918x976\n"
CITY_B = CITY_A + "[CITY-FT] 16 agents, recorded log: frames=120 total_ms=1500 paint_fps=66 at 1918x976\n"
SHELL_A = "[SHELL-FT] frames=    60 avg_ms=     4 total=   240\n"
SHELL_B = SHELL_A + "[SHELL-FT] frames=   120 avg_ms=     5 total=   600\n"


class Showcase(unittest.TestCase):
    def test_every_opened_name_is_one_the_shell_launches(self):
        with open(APPS) as f:
            labels = {l.lower() for l in re.findall(r'tile\(LauncherIcon::\w+, b"([^"]+)"', f.read())}
        opened = [s[1] for _, steps in SCREENS for s in steps if s[0] == "open"]
        self.assertTrue(opened)
        for name in opened:
            self.assertIn(name, labels)

    def test_the_city_opens_first_from_the_desktop_as_the_gate_opens_it(self):
        names = [n for n, _ in SCREENS]
        self.assertEqual(names[:2], ["desktop", "city"])
        self.assertEqual(dict(SCREENS)["city"], [("open", "city"), ("city",)])

    def test_the_city_panels_come_after_the_city(self):
        names = [n for n, _ in SCREENS]
        self.assertLess(names.index("city"), names.index("agora"))
        self.assertLess(names.index("agora"), names.index("receipt"))

    def test_the_shell_line_is_read_as_the_shell_writes_it(self):
        with open(SHELL_FT) as f:
            self.assertIn('*b"[SHELL-FT] frames=      avg_ms=      total=      \\n"', f.read())
        self.assertEqual(shell_readings(SHELL_B), [(60, 240), (120, 600)])

    def test_frame_time_is_the_mean_of_what_advanced_the_city_first(self):
        self.assertEqual(frame_time(CITY_A, CITY_B), ("city", 15.0))
        self.assertEqual(frame_time(SHELL_A, SHELL_B), ("shell", 6.0))
        self.assertEqual(frame_time(CITY_A + SHELL_A, CITY_A + SHELL_B), ("shell", 6.0))
        self.assertEqual(frame_time("", ""), (None, None))
        self.assertEqual(frame_time(SHELL_A, SHELL_A), (None, None))

    def test_an_app_over_the_city_is_not_timed_by_the_city(self):
        self.assertEqual(frame_time(CITY_A + SHELL_A, CITY_B + SHELL_B, False), ("shell", 6.0))
        self.assertEqual(frame_time(CITY_A, CITY_B, False), (None, None))
        line = "[CITY-FRAMES] last 60 paints: p50_ms=18 p99_ms=31 max_ms=40 at 3840x2160\n"
        self.assertEqual(spread("", line, False), (None, None))

    def test_the_spread_is_the_newest_frames_line_said_while_the_screen_was_up(self):
        line = "[CITY-FRAMES] last 60 paints: p50_ms={} p99_ms={} max_ms={} at 3840x2160\n"
        before = line.format(40, 90, 120)
        after = before + line.format(18, 31, 40) + line.format(17, 29, 33)
        self.assertEqual(spread(before, after), (17, 29))
        self.assertEqual(spread(before, before), (None, None), "nothing said while it was up")
        with open(os.path.join(HERE, "../../userland/capsule_city/src/city/frametime.rs")) as f:
            self.assertIn('"[CITY-FRAMES] last {WINDOW} paints: p50_ms={p50} p99_ms={p99} max_ms={max} at {w}x{h}', f.read())

    def test_the_index_names_the_build_and_judges_each_shot(self):
        shot = {"size": "1920x1080", "screen": "city", "file": "city-1920x1080.png",
                "source": "city", "ms": 15.0, "verdict": "shows a picture"}
        bad = dict(shot, screen="files", ms=None, source=None, verdict="FAILED: one colour")
        text = index([("commit", "abc"), ("image sha256", "123")], [shot, bad])
        self.assertIn("- commit: `abc`", text)
        self.assertIn("| 1920x1080 | city | [city-1920x1080.png](city-1920x1080.png) | city | 15.0 |  |  | yes | shows a picture |", text)
        self.assertIn("| files | ", text)
        self.assertIn("| no line |  |  |  |  | FAILED: one colour |", text)
        with tempfile.TemporaryDirectory() as d:
            with open(os.path.join(d, "showcase-1920x1080.json"), "w") as f:
                json.dump({"shots": [shot, bad]}, f)
            self.assertEqual(write_index(d, [("commit", "abc")]), 1)
            self.assertTrue(os.path.exists(os.path.join(d, "index.md")))


    def test_with_no_city_or_shell_line_the_compositor_trace_times_the_screen(self):
        with open(os.path.join(HERE, "../../userland/compositor/src/frame_pacer/trace/line.rs")) as f:
            self.assertIn('"frame,ready_ns,wake_ns,damage_ns,composite_ns,flip_ns,total_ns,rects,pixels"', f.read())
        row = "[FTRACE] {},,,100,200,300,{},4,5000\n"
        before = "[FTRACE] # clock=tsc ticks_per_ms=1000\n" + row.format(1, 9_000_000)
        after = before + "".join(row.format(2 + i, t) for i, t in enumerate([4_000_000, 6_000_000, 20_000_000]))
        self.assertEqual(frame_time(before, after), ("compositor", 10.0))
        self.assertEqual(spread(before, after), (6.0, 20.0))
        self.assertEqual(frame_time(CITY_A, CITY_B + row.format(9, 1_000_000)), ("city", 15.0))

    def test_a_screen_never_reached_is_a_failed_shot_and_the_next_is_still_shot(self):
        class Desk:
            def __init__(self):
                self.serial, self.qmp, self.log = self, self, ""

            def text(self):
                return self.log

            def wait(self, ready, every, tries, what):
                raise RuntimeError(f"{what}: not reached")

        args = type("A", (), {"size": "1920x1080"})()
        shot = shoot(Desk(), args, "/nonexistent", "city", [("city",)])
        self.assertTrue(shot["verdict"].startswith("FAILED: step city: the City's first [CITY-FT] line"))

    def test_an_index_with_nothing_judged_is_refused(self):
        with tempfile.TemporaryDirectory() as d:
            with self.assertRaises(RuntimeError):
                write_index(d, [("commit", "abc")])


if __name__ == "__main__":
    unittest.main()
