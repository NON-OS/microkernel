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
"""The latency gate reads the compositor input lines and their spread."""

import os
import unittest

from .input_lines import LINE, spread

HERE = os.path.dirname(os.path.abspath(__file__))
TRACE_LINE = os.path.join(HERE, "../../userland/compositor/src/frame_pacer/trace/line.rs")


class Latency(unittest.TestCase):
    def test_the_line_read_is_the_one_the_compositor_prints(self):
        with open(TRACE_LINE) as f:
            self.assertIn('"{TAG} # input frame={frame} posted_to_flip_ms={ms}"', f.read())
        self.assertTrue(LINE.search("[FTRACE] # input frame=3 posted_to_flip_ms=11"))

    def test_the_spread_of_the_frames_read(self):
        log = "".join(f"[FTRACE] # input frame={i} posted_to_flip_ms={ms}\n" for i, ms in enumerate(range(1, 101)))
        log += "[FTRACE] 4,,,1,2,3,4,1,1\n[CITY-FT] other\n"
        self.assertEqual(spread(log), {"frames": 100, "p50_ms": 51, "p99_ms": 100, "max_ms": 100})
        self.assertIsNone(spread("[FTRACE] # direct frame=1 handle=0x1\n"))


    def test_the_counter_span_is_read_beside_the_milliseconds(self):
        with open(TRACE_LINE) as f:
            text = f.read()
        self.assertIn('("router_to_flip_ns", ns), ("kernel_to_flip_ns", kernel), ("router_wait_ns", wait)', text)
        self.assertIn('out += &format!(" {name}={v}");', text)
        line = "[FTRACE] # input frame={} posted_to_flip_ms={} router_to_flip_ns={}\n"
        log = "".join(line.format(i, ns // 1_000_000 + 1, ns) for i, ns in enumerate(range(100_000, 10_100_000, 100_000)))
        log += "[FTRACE] # input frame=200 posted_to_flip_ms=9\n"
        got = spread(log)
        self.assertEqual((got["frames"], got["ns_frames"]), (101, 100))
        self.assertEqual((got["p50_ns"], got["p99_ns"], got["max_ns"]), (5_100_000, 10_000_000, 10_000_000))

    def test_the_kernel_post_and_the_router_wait_are_read_where_given(self):
        line = "[FTRACE] # input frame={} posted_to_flip_ms=9 router_to_flip_ns={} kernel_to_flip_ns={} router_wait_ns={}\n"
        log = "".join(line.format(i, 8_000_000, 8_000_000 + w, w) for i, w in enumerate(range(1000, 101_000, 1000)))
        log += "[FTRACE] # input frame=500 posted_to_flip_ms=9 router_to_flip_ns=8000000\n"
        got = spread(log)
        self.assertEqual((got["frames"], got["ns_frames"], got["kernel_frames"], got["wait_frames"]), (101, 101, 100, 100))
        self.assertEqual((got["wait_p50_ns"], got["wait_p99_ns"], got["wait_max_ns"]), (51_000, 100_000, 100_000))
        self.assertEqual(got["kernel_p50_ns"], 8_051_000)
        self.assertNotIn("kernel_frames", spread("[FTRACE] # input frame=1 posted_to_flip_ms=3\n"))


if __name__ == "__main__":
    unittest.main()
