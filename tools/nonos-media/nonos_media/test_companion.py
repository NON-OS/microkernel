# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later

"""The companion screen: a QR code read from a guest picture, an address
refused unless it is a clean web address, one bit of a proof flipped, and
a cut that puts the guest and the companion side by side, lined up by the
offset between their grabs, built to the same bytes twice."""

import json
import shutil
import subprocess
import tempfile
import unittest
from pathlib import Path

import numpy as np

from . import companion, edl, fixture
from .capture import sha256

EDL = """
[film]
id = "proven"
title = "NØNOS proven"
licence = "CC-BY-4.0"
raster = "1280x720"
fps = 60
grade = "neutral"

[masters]
t = {{ take = "t", sha256 = "{t}" }}

[[shot]]
master = "t"
in = 60
out = 120
beside = {{ label = "verifier, any browser" }}
"""


def frame(path, n, size=(1280, 720)):
    out = subprocess.run(["ffmpeg", "-v", "error", "-i", str(path), "-vf", f"select=eq(n\\,{n})", "-frames:v", "1",
                          "-f", "rawvideo", "-pix_fmt", "rgb24", "-"], capture_output=True, check=True).stdout
    return np.frombuffer(out, np.uint8).reshape(size[1], size[0], 3)


@unittest.skipUnless(shutil.which("zbarimg") and shutil.which("qrencode"), "zbar-tools and qrencode needed")
class QrTest(unittest.TestCase):
    def test_a_code_on_screen_is_read(self):
        with tempfile.TemporaryDirectory() as d:
            png = Path(d) / "qr.png"
            subprocess.run(["qrencode", "-s", "8", "-o", str(png), "https://verify.nonos.software/p/9d6e3428"],
                           check=True)
            self.assertEqual(companion.decode(png), "https://verify.nonos.software/p/9d6e3428")


class CompanionTest(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.tmp = tempfile.TemporaryDirectory()
        cls.dir = Path(cls.tmp.name)
        t = cls.dir / "t"
        cls.sha = fixture.take(t, size=(640, 360), seconds=4, steps=("boot", "end"))
        # The companion: a flat cyan screen whose grab began 30 frames late.
        subprocess.run(["ffmpeg", "-v", "error", "-y", "-f", "lavfi", "-i", "color=c=0x66FFFF:s=640x360:r=60:d=4",
                        "-c:v", "ffv1", "-pix_fmt", "bgr0", str(t / "companion.mkv")], check=True)
        (t / "take.json").write_text(json.dumps({"companion_sha256": sha256(t / "companion.mkv"),
                                                 "companion_offset": 30}))

    @classmethod
    def tearDownClass(cls):
        cls.tmp.cleanup()

    def test_only_clean_web_addresses_open(self):
        self.assertEqual(companion.checked_url("https://verify.nonos.software/p/1"), "https://verify.nonos.software/p/1")
        for bad in ("file:///etc/passwd", "javascript:alert(1)", "http://192.168.1.4/p"):
            with self.assertRaises(ValueError, msg=bad):
                companion.checked_url(bad)

    def test_a_flip_changes_one_bit(self):
        p = self.dir / "proof.bin"
        p.write_bytes(bytes([0x10, 0x20, 0x30]))
        self.assertEqual(companion.flip(p, 1), (0x20, 0x21))
        self.assertEqual(p.read_bytes(), bytes([0x10, 0x21, 0x30]))

    def test_the_two_screens_stand_side_by_side(self):
        f = self.dir / "proven.toml"
        f.write_text(EDL.format(t=self.sha), encoding="utf-8")
        one = edl.build(f, self.dir / "one.mkv")
        edl.build(f, self.dir / "two.mkv")
        self.assertEqual(sha256(self.dir / "one.mkv"), sha256(self.dir / "two.mkv"))
        self.assertEqual(one["frames"], 60)
        self.assertEqual(one["pieces"][0].beside[1], 30)
        img = frame(self.dir / "one.mkv", 10)
        right = img[360, 960]
        self.assertLess(abs(int(right[0]) - 0x66), 12)
        self.assertGreater(right[1], 240)
        self.assertEqual(int(img[20, 640].max()), 0)

    def test_a_shot_before_the_companion_began_is_refused(self):
        f = self.dir / "early.toml"
        f.write_text(EDL.format(t=self.sha).replace("in = 60", "in = 10"), encoding="utf-8")
        with self.assertRaises(edl.EdlError):
            edl.build(f, self.dir / "early.mkv")


if __name__ == "__main__":
    unittest.main()
