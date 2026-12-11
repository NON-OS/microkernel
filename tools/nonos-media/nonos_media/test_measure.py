# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later

"""The speed clock: a screen that moves for a second and then holds still
settles on frame 60, the settle point is kept beside the take, the clock
text counts from the start frame and holds at the timing, and a cut with a
clock builds to the same bytes twice."""

import tempfile
import unittest
from pathlib import Path

from . import edl, fixture, measure
from .capture import sha256

EDL = """
[film]
id = "speed"
title = "NØNOS speed"
licence = "CC-BY-4.0"
raster = "640x360"
fps = 60
grade = "neutral"

[masters]
t = {{ take = "t", sha256 = "{t}" }}

[[shot]]
master = "t"
in = 0
out = "timer+30"
timer = {{ label = "Terminal", start = "@key:ctrl+alt+t", stop = "settle" }}
"""


class MeasureTest(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.tmp = tempfile.TemporaryDirectory()
        cls.dir = Path(cls.tmp.name)
        cls.sha = fixture.settling_take(cls.dir / "t")

    @classmethod
    def tearDownClass(cls):
        cls.tmp.cleanup()

    def test_the_screen_settles_where_it_stops_moving(self):
        self.assertEqual(measure.settle(self.dir / "t/master.mkv", 0), 60)
        self.assertEqual(measure.settle(self.dir / "t/master.mkv", 20), 60)

    def test_the_first_frame_of_what_opened(self):
        # The pattern gives way to the still picture on frame 60.
        self.assertEqual(measure.first_frame(self.dir / "t/master.mkv", 30), 60)

    def test_a_settle_point_is_kept(self):
        self.assertEqual(measure.timing(self.dir / "t", 0, "settle"), (0, 60))
        self.assertIn('"settle:0": 60', (self.dir / "t/timings.json").read_text())
        self.assertEqual(measure.timing(self.dir / "t", 5, 30), (5, 30))

    def test_the_clock_counts_from_its_start_and_holds(self):
        text = measure.stopwatch("Terminal", 100, 110, 170)
        self.assertTrue(text.startswith("TERMINAL   "))
        self.assertIn("clip(n*1+100-110,0,60)", text)
        self.assertEqual(measure.seconds(110, 170), 1.0)

    def test_a_time_lapse_keeps_the_true_clock(self):
        text = measure.stopwatch("Attack", 0, 0, 600, speed=8)
        self.assertIn("clip(n*8+0-0,0,600)", text)
        self.assertTrue(text.endswith(" \u00d78"), text)
        f = self.dir / "lapse.toml"
        f.write_text(EDL.format(t=self.sha).replace('out = "timer+30"', 'out = 200\nspeed = 4'), encoding="utf-8")
        r = edl.build(f, self.dir / "lapse.mkv")
        self.assertEqual(r["frames"], 50)
        f.write_text(f.read_text().replace("timer = ", "#timer = "), encoding="utf-8")
        with self.assertRaisesRegex(edl.EdlError, "true time"):
            edl.build(f, self.dir / "lapse-noclock.mkv")

    def test_a_cut_with_a_clock_rebuilds_byte_for_byte(self):
        f = self.dir / "speed.toml"
        f.write_text(EDL.format(t=self.sha), encoding="utf-8")
        one = edl.build(f, self.dir / "one.mkv")
        edl.build(f, self.dir / "two.mkv")
        self.assertEqual(sha256(self.dir / "one.mkv"), sha256(self.dir / "two.mkv"))
        self.assertEqual(one["pieces"][0].timer[1:3], (0, 60))
        self.assertEqual(one["frames"], 90)


if __name__ == "__main__":
    unittest.main()
