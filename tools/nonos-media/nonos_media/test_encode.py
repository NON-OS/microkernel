# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later

"""The encode presets: a web encode is the raster it names at about the
bitrate it names, says nothing but its title and licence (no encoder name,
no x264 options in the stream), and comes out the same bytes twice; the
capture encode is lossless; a poster holds only the chunks that draw it."""

import json
import subprocess
import tempfile
import unittest
from pathlib import Path

from . import capture, clean, encode, fixture, meta, presets


def probe(path):
    out = subprocess.run(["ffprobe", "-v", "error", "-show_entries",
                          "stream=codec_name,width,height,pix_fmt,color_space,bit_rate", "-of", "json",
                          str(path)], capture_output=True, text=True, check=True).stdout
    return json.loads(out)["streams"]


class EncodeTest(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.tmp = tempfile.TemporaryDirectory()
        cls.dir = Path(cls.tmp.name)
        fixture.take(cls.dir / "t", size=(1280, 720), seconds=2)
        cls.src = cls.dir / "t/master.mkv"

    @classmethod
    def tearDownClass(cls):
        cls.tmp.cleanup()

    def test_h264_is_its_raster_clean_and_repeatable(self):
        a, b = self.dir / "a.mp4", self.dir / "b.mp4"
        for out in (a, b):
            encode.web(self.src, out, "h264", "1280x720", "NØNOS", "CC-BY-4.0", audio=False)
        self.assertEqual(capture.sha256(a), capture.sha256(b))
        v = probe(a)[0]
        self.assertEqual((v["codec_name"], v["width"], v["height"], v["pix_fmt"]), ("h264", 1280, 720, "yuv420p"))
        self.assertEqual(v["color_space"], "bt709")
        self.assertEqual(meta.check(a), [])
        self.assertNotIn(b"x264 - core", a.read_bytes())
        self.assertNotIn(b"Lavc", a.read_bytes())

    def test_the_bitrate_is_near_the_one_named(self):
        out = self.dir / "rate.mp4"
        encode.web(self.src, out, "h264", "1280x720", "NØNOS", "CC-BY-4.0", audio=False)
        got = out.stat().st_size * 8 / 2 / 1000
        self.assertLess(abs(got - presets.rate("1280x720", "h264")) / presets.rate("1280x720", "h264"), 0.25, got)

    def test_capture_is_lossless(self):
        grab = self.dir / "grab.mkv"
        subprocess.run(["ffmpeg", "-v", "error", "-y", "-i", str(self.src), *presets.capture(), str(grab)], check=True)
        self.assertEqual(capture.framemd5(grab), capture.framemd5(self.src))

    def test_a_poster_has_only_its_pixels(self):
        out = self.dir / "poster.png"
        encode.poster(self.src, out, 30)
        self.assertEqual(meta.check(out), [])

    def test_text_has_no_container_to_probe(self):
        note = self.dir / "manifest.json"
        note.write_text("{}")
        self.assertEqual(meta.check(note), [])

    def test_the_check_names_what_is_left(self):
        bad = self.dir / "bad.mp4"
        subprocess.run(["ffmpeg", "-v", "error", "-y", "-i", str(self.src), "-t", "0.2", "-c:v", "libx264",
                        "-metadata", "comment=made on host-a", str(bad)], check=True)
        left = meta.check(bad)
        self.assertTrue(any("comment" in x for x in left), left)
        self.assertTrue(any("encoder" in x for x in left), left)
        clean.clean(bad)
        self.assertTrue(any("Lavf" in x for x in meta.check(bad)), "a versioned muxer name is still named")

    def test_a_matroska_master_loses_its_encoder_tag(self):
        m = self.dir / "m.mkv"
        subprocess.run(["ffmpeg", "-v", "error", "-y", "-i", str(self.src), "-t", "0.2", *presets.master(),
                        *presets.STRIP, str(m)], check=True)
        self.assertIn("matroska ENCODER tag", clean.clean(m))
        self.assertEqual(meta.check(m), [])
        self.assertEqual(len(capture.framemd5(m)), 12)


if __name__ == "__main__":
    unittest.main()
