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
"""The explorer without a machine: keys are parsed or refused, a screendump
becomes a PNG whose header and pixels survive the trip, and the firmware
the flake names wins over the system copy.

    python3 -m unittest benchmarks/app-start/test_explore.py"""

import os
import random
import struct
import sys
import tempfile
import unittest
import zlib

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

import explore  # noqa: E402
import steps  # noqa: E402
import screen  # noqa: E402


class Explore(unittest.TestCase):
    def test_keys_are_parsed_or_refused(self):
        self.assertEqual(steps.parse_key("300:ret"), (300.0, ["ret"]))
        self.assertEqual(steps.parse_key("12.5:ctrl+alt+t"), (12.5, ["ctrl", "alt", "t"]))
        for bad in ("ret", "10:", "10:a b", "x:ret"):
            with self.assertRaises(ValueError):
                steps.parse_key(bad)

    def test_clicks_are_parsed_or_refused(self):
        self.assertEqual(steps.parse_click("360:1097,55"), (360.0, (1097, 55)))
        for bad in ("1097,55", "10:", "10:1,", "10:-1,5", "x:1,2", "10:1.5,2"):
            with self.assertRaises(ValueError):
                steps.parse_click(bad)

    def test_the_start_is_a_pixel_of_a_colour(self):
        start = steps.parse_start("1,0=fafafb")
        self.assertEqual(start, ((1, 0), (0xFA, 0xFA, 0xFB)))
        frame = b"P6\n2 1\n255\n" + bytes([0, 0, 0, 0xFA, 0xFA, 0xFB])
        self.assertTrue(steps.matches(frame, start))
        self.assertFalse(steps.matches(frame, ((0, 0), (0xFA, 0xFA, 0xFB))))
        self.assertFalse(steps.matches(frame, ((5, 5), (0, 0, 0))))
        for bad in ("1,0", "1,0=fff", "a,0=000000", "1,0=zzzzzz"):
            with self.assertRaises(ValueError):
                steps.parse_start(bad)

    def test_a_screendump_becomes_the_same_pixels_as_png(self):
        px = bytes(range(2 * 3 * 3)) * 1
        data = screen.png(b"P6\n3 2\n255\n" + px[: 3 * 2 * 3])
        self.assertTrue(data.startswith(b"\x89PNG\r\n\x1a\n"))
        w, h = struct.unpack(">II", data[16:24])
        self.assertEqual((w, h), (3, 2))
        start = data.index(b"IDAT") + 4
        length = struct.unpack(">I", data[start - 8:start - 4])[0]
        raw = zlib.decompress(data[start:start + length])
        self.assertEqual(raw, b"\x00" + px[0:9] + b"\x00" + px[9:18])

    def test_a_cut_or_foreign_screendump_is_refused(self):
        for bad in (b"", b"P6\n3 2\n255\n" + b"\x00" * 17, b"P5\n3 2\n255\n" + b"\x00" * 18,
                    b"P6\n3 2\n65535\n" + b"\x00" * 36, b"P6\n3 x\n255\n", b"P6\n0 2\n255\n",
                    b"P6\n99999 2\n255\n" + b"\x00" * 18):
            with self.assertRaises(ValueError, msg=bad[:20]):
                screen.png(bad)

    def test_any_bytes_give_a_png_or_a_value_error(self):
        rng = random.Random(0)
        heads = [b"P6\n", b"P6\n2 2\n", b"P6\n2 2\n255\n", b""]
        for _ in range(2000):
            data = rng.choice(heads) + bytes(rng.randrange(256) for _ in range(rng.randrange(40)))
            try:
                self.assertTrue(screen.png(data).startswith(b"\x89PNG"))
            except ValueError:
                pass

    def test_no_socket_is_left_behind(self):
        # A stand-in QEMU that opens the QMP socket it is given and exits, as
        # QEMU does when it fails: the socket must not outlive the run.
        with tempfile.TemporaryDirectory() as d:
            fake = os.path.join(d, "qemu")
            with open(fake, "w") as f:
                f.write("#!" + sys.executable + "\nimport socket, sys\n"
                        "path = [a for a in sys.argv if a.startswith('unix:')][0][5:].split(',')[0]\n"
                        "socket.socket(socket.AF_UNIX).bind(path)\n")
            os.chmod(fake, 0o755)
            os.environ["OVMF"], os.environ["OVMF_VARS"] = fake, fake
            out = os.path.join(d, "out")
            try:
                explore.main(["--pins", d, "--minutes", "0.05", "--every", "0.5", "--out", out, "--qemu", fake])
            except OSError:
                pass
            finally:
                del os.environ["OVMF"], os.environ["OVMF_VARS"]
            self.assertFalse(os.path.exists(os.path.join(out, "qmp.sock")))

    def test_the_flake_firmware_wins(self):
        saved = dict(os.environ)
        try:
            os.environ["OVMF"], os.environ["OVMF_VARS"] = "/flake/code.fd", "/flake/vars.fd"
            self.assertEqual(explore.firmware(), ("/flake/code.fd", "/flake/vars.fd"))
        finally:
            os.environ.clear()
            os.environ.update(saved)


if __name__ == "__main__":
    unittest.main()
