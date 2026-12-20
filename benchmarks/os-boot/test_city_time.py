#!/usr/bin/env python3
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

"""Holds the boot-to-City clock of city_time.py on made-up frames."""

import os
import sys
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import city_time  # noqa: E402


def ppm(w, h, pixel):
    body = bytes(b for i in range(w * h) for b in pixel(i))
    return b"P6\n%d %d\n255\n" % (w, h) + body


DARK = ppm(64, 64, lambda i: (0, 0, 0))
CITY = ppm(64, 64, lambda i: ((i * 7) % 256, (i * 13) % 256, (i * 29) % 256))
MOVED = ppm(64, 64, lambda i: ((i * 11) % 256, (i * 3) % 256, (i * 5) % 256))


class Clock(unittest.TestCase):
    def test_lit_then_still(self):
        w = city_time.Watch(100.0)
        self.assertFalse(w.capture(CITY, 101.0), "no frame counts before the flush")
        w.serial("[BENCH] 900 display_flush_first", 105.0)
        self.assertFalse(w.capture(DARK, 106.0))
        self.assertFalse(w.capture(CITY, 107.0))
        self.assertFalse(w.capture(MOVED, 108.0))
        self.assertTrue(w.capture(MOVED, 109.0))
        self.assertEqual(w.result(), {"first_flush_s": 5.0, "city_lit_s": 7.0, "city_still_s": 9.0})

    def test_dark_between_breaks_stillness(self):
        w = city_time.Watch(0.0)
        w.serial("virtio_gpu_flush_first", 1.0)
        self.assertFalse(w.capture(CITY, 2.0))
        self.assertFalse(w.capture(DARK, 3.0))
        self.assertFalse(w.capture(CITY, 4.0))
        self.assertTrue(w.capture(CITY, 5.0))
        self.assertEqual(w.result()["city_still_s"], 5.0)

    def test_never_flushed_is_not_reached(self):
        w = city_time.Watch(0.0)
        w.serial("[INIT] Capsules spawned", 1.0)
        w.capture(CITY, 2.0)
        w.capture(CITY, 3.0)
        self.assertIsNone(w.result()["city_still_s"])

    def test_own_mark_for_another_kernel(self):
        w = city_time.Watch(0.0, city_time.re.compile(r"city-session-up"))
        w.serial("display_flush_first", 1.0)
        self.assertFalse(w.capture(CITY, 2.0))
        w.serial("city-session-up", 3.0)
        w.capture(CITY, 4.0)
        self.assertTrue(w.capture(CITY, 5.0))
        self.assertEqual(w.result()["first_flush_s"], 3.0)

    def test_whole_run_reaches_on_a_fake_boot(self):
        cmd = [sys.executable, "-c", "import time; time.sleep(30)"]
        out = city_time.run(cmd, "/nonexistent/serial.log", "/nonexistent/qmp.sock",
                            os.devnull, 0.05, 0.3)
        self.assertEqual(out["verdict"], "not reached")
        self.assertIsNone(out["first_flush_s"])


if __name__ == "__main__":
    unittest.main()
