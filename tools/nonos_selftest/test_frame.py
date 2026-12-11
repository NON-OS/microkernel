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

"""The dark-frame check and its QMP capture; nothing here boots. Run with
python3 -m unittest discover -s tools/nonos_selftest -p 'test_*.py'."""

import json
import os
import socket
import sys
import tempfile
import threading
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.dirname(HERE))

from nonos_selftest import frame, probe, qmp  # noqa: E402


def ppm(w, h, fill, block=None):
    """A P6 of `fill`, with `block` = (colour, rows) painted over the top."""
    px = bytearray(bytes(fill) * (w * h))
    if block:
        colour, rows = block
        px[:w * rows * 3] = bytes(colour) * (w * rows)
    return b"P6\n# test\n%d %d\n255\n" % (w, h) + bytes(px)


BLACK = ppm(320, 200, (0, 0, 0))
DESKTOP = ppm(320, 200, (20, 40, 90), block=((230, 230, 230), 40))


class Frame(unittest.TestCase):
    def test_a_black_frame_is_dark(self):
        why = frame.dark(BLACK)
        self.assertIn("320x200 frame is one colour (#000000", why)

    def test_a_frame_with_a_bar_is_not(self):
        self.assertIsNone(frame.dark(DESKTOP))

    def test_a_short_or_foreign_file_is_refused(self):
        with self.assertRaises(ValueError):
            frame.read_ppm(BLACK[:-1])
        with self.assertRaises(ValueError):
            frame.read_ppm(b"\x89PNG\r\n")
        with self.assertRaises(ValueError):
            frame.read_ppm(b"P6 2 2 65535\n" + b"\0" * 24)


class Clock:
    def __init__(self):
        self.t = 0.0

    def __call__(self):
        return self.t


def writer(data):
    def capture(sock, out):
        with open(out, "wb") as f:
            f.write(data)
    return capture


class Probe(unittest.TestCase):
    def setUp(self):
        self.dir = tempfile.mkdtemp()
        self.out = os.path.join(self.dir, "capsule.ppm")
        self.clock = Clock()

    def make(self, capture):
        return probe.Probe("sock", self.out, self.clock, capture)

    def test_a_dark_desktop_fails_once_it_should_have_drawn(self):
        p = self.make(writer(BLACK))
        self.assertIsNone(p("[BENCH] 900 display_flush_first\n"))
        self.clock.t = probe.SETTLE - 1
        self.assertIsNone(p("x"))
        self.clock.t = probe.SETTLE
        why = p("x")
        self.assertIn("one colour", why)
        self.assertIn(self.out, why)
        self.assertIsNone(p("x"), "judged once")

    def test_a_drawn_desktop_passes(self):
        p = self.make(writer(DESKTOP))
        p("[BENCH] 900 virtio_gpu_flush_first\n")
        self.clock.t = probe.SETTLE
        self.assertIsNone(p("x"))

    def test_no_flush_means_no_capture(self):
        p = self.make(lambda s, o: self.fail("captured"))
        self.clock.t = 1000
        self.assertIsNone(p("[BOOT] nothing on screen yet\n"))

    def test_a_lane_without_qmp_is_not_failed(self):
        def refuse(s, o):
            raise FileNotFoundError(s)
        p = self.make(refuse)
        p("display_flush_first")
        self.clock.t = probe.SETTLE
        self.assertIsNone(p("x"))
        self.assertIn("no capture", p.note)


class Qmp(unittest.TestCase):
    def test_screendump_speaks_qmp(self):
        d = tempfile.mkdtemp()
        path, asked = os.path.join(d, "q.sock"), []
        srv = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
        srv.bind(path)
        srv.listen(1)

        def serve():
            conn, _ = srv.accept()
            with conn, conn.makefile("rw") as f:
                f.write(json.dumps({"QMP": {"version": {}}}) + "\n")
                f.flush()
                for _ in range(2):
                    asked.append(json.loads(f.readline()))
                    f.write(json.dumps({"event": "X"}) + "\n" + json.dumps({"return": {}}) + "\n")
                    f.flush()
        t = threading.Thread(target=serve)
        t.start()
        qmp.screendump(path, "/o/f.ppm")
        t.join(5)
        srv.close()
        self.assertEqual(asked[0], {"execute": "qmp_capabilities"})
        self.assertEqual(asked[1]["arguments"], {"filename": "/o/f.ppm"})

    def test_no_qemu_is_an_os_error(self):
        with self.assertRaises(OSError):
            qmp.screendump(os.path.join(tempfile.mkdtemp(), "none.sock"), "/o/f.ppm")


if __name__ == "__main__":
    unittest.main()
