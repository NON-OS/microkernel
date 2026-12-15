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

"""A drive is filmed at the size the guest is drawn at: Xvfb, ffmpeg and the
caption all take the record size (screen.py), which comes from --record-size,
else the guest --size among the nonos-qemu arguments, else 1920x1080. A size
that is not two even numbers from 640x480 to 7680x4320 is refused."""

import sys
import tempfile
import unittest
from pathlib import Path
from unittest import mock

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))

from nonos_drive import args, record, screen  # noqa: E402

AT_1080 = ("fontsize=40:fontcolor=white:box=1:boxcolor=black@0.62:boxborderw=22:"
           "x=(w-text_w)/2:y=h-153-text_h/2")


def parsed(*argv):
    with mock.patch.object(sys, "argv", ["nonos-drive", "--image", "i", "--out", "o", *argv]):
        return args.parse("doc")[0]


class Screen(unittest.TestCase):
    def test_a_size_is_read_and_a_bad_one_refused(self):
        self.assertEqual(screen.parse("3840x2160"), (3840, 2160))
        self.assertEqual(screen.parse("640x480"), (640, 480))
        self.assertEqual(screen.parse("7680x4320"), (7680, 4320))
        for bad in ("3840x2161", "3841x2160", "638x480", "640x478", "7682x4320",
                    "7680x4322", "3840X2160", " 3840x2160", "3840x2160\n", "0x0",
                    "03840x2160", "3840*2160", "x", ""):
            with self.subTest(bad=bad), self.assertRaises(ValueError):
                screen.parse(bad)

    def test_the_caption_is_as_before_at_1080_and_scales_with_the_height(self):
        self.assertEqual(screen.style("1920x1080"), AT_1080)
        self.assertEqual(screen.style("3840x2160"),
                         "fontsize=80:fontcolor=white:box=1:boxcolor=black@0.62:boxborderw=44:"
                         "x=(w-text_w)/2:y=h-306-text_h/2")

    def test_xvfb_and_ffmpeg_take_the_size(self):
        self.assertIn("3840x2160x24", record.xvfb_cmd(99, "3840x2160"))
        argv = record.ffmpeg_cmd(99, Path("/f.ttf"), Path("/c.txt"), Path("/o/t.mp4"), "3840x2160")
        self.assertEqual(argv[argv.index("-video_size") + 1], "3840x2160")
        self.assertIn("fontsize=80:", argv[argv.index("-vf") + 1])
        self.assertIn("1920x1080x24", record.xvfb_cmd(99))

    def test_the_record_size_follows_the_guest(self):
        self.assertEqual(parsed().record_size, "1920x1080")
        self.assertEqual(parsed("--qemu-arg=--size=3840x2160").record_size, "3840x2160")
        self.assertEqual(parsed("--qemu-arg=--size", "--qemu-arg=2560x1440").record_size,
                         "2560x1440")
        self.assertEqual(parsed("--qemu-arg=--size=1280x720", "--qemu-arg=--size=3840x2160")
                         .record_size, "3840x2160")
        self.assertEqual(parsed("--qemu-arg=--size=3840x2160", "--record-size", "1920x1080")
                         .record_size, "1920x1080")

    def test_a_bad_record_size_stops_the_command_line(self):
        for argv in (("--record-size", "3840x2161"), ("--qemu-arg=--size=big",)):
            with self.subTest(argv=argv), mock.patch("sys.stderr"), \
                    self.assertRaises(SystemExit):
                parsed(*argv)

    def test_start_films_and_fills_at_the_size(self):
        with mock.patch.object(record, "xvfb", return_value=(99, mock.Mock())) as x, \
                mock.patch.object(record.fill, "Filler") as filler, \
                mock.patch.object(record, "ffmpeg", return_value=mock.Mock()) as f, \
                mock.patch.object(Path, "is_file", return_value=True), \
                tempfile.TemporaryDirectory() as d:
            record.start("/r", Path(d) / "t.mp4", d, "3840x2160")
        self.assertEqual(x.call_args.kwargs["size"], "3840x2160")
        filler.assert_called_once_with(99, 3840, 2160)
        self.assertEqual(f.call_args.kwargs["size"], "3840x2160")


if __name__ == "__main__":
    unittest.main()
