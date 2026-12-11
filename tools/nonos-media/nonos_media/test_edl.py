# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later

"""An edit rebuilds byte for byte: the same EDL over the same masters gives
the same file twice, as long as the cut says, with nothing in its
container but its title and licence. A master that is not the one named
is refused, and a step mark resolves to the frame its step began on."""

import json
import subprocess
import tempfile
import unittest
from pathlib import Path

from . import edl, fixture, meta
from .capture import sha256

EDL = """
[film]
id = "test"
title = "NØNOS test"
licence = "CC-BY-4.0"
raster = "640x360"
fps = 60
grade = "film"

[masters]
a = {{ take = "a", sha256 = "{a}" }}
b = {{ take = "b", sha256 = "{b}" }}

[[shot]]
card = {{ kind = "card", label = "Chapter 01", headline = "Proof", line = "booted" }}
frames = 70
fade = 10

[[shot]]
master = "a"
in = "@shot:desktop-30"
out = "@shot:desktop+30"

[[shot]]
master = "b"
in = 0
out = 45
crop = [80, 0, 480, 360]

[[audio]]
file = "tone.wav"
sha256 = "{t}"
gain_db = -6
"""


def frames(path):
    out = subprocess.run(["ffprobe", "-v", "error", "-count_frames", "-select_streams", "v:0",
                          "-show_entries", "stream=nb_read_frames", "-of", "json", str(path)],
                         capture_output=True, text=True, check=True).stdout
    return int(json.loads(out)["streams"][0]["nb_read_frames"])


def raw(path, n, size=(640, 360)):
    """Frame n of a file as a float array."""
    import numpy as np
    out = subprocess.run(["ffmpeg", "-v", "error", "-i", str(path), "-vf", f"select=eq(n\\,{n})", "-frames:v", "1",
                          "-f", "rawvideo", "-pix_fmt", "rgb24", "-"], capture_output=True, check=True).stdout
    return np.frombuffer(out, np.uint8).astype(float).reshape(size[1], size[0], 3)


class EdlTest(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.tmp = tempfile.TemporaryDirectory()
        d = Path(cls.tmp.name)
        a = fixture.take(d / "a")
        b = fixture.take(d / "b", pattern="smptehdbars")
        t = fixture.tone(d / "tone.wav")
        cls.edl = d / "test.toml"
        cls.edl.write_text(EDL.format(a=a, b=b, t=t), encoding="utf-8")
        cls.dir = d

    @classmethod
    def tearDownClass(cls):
        cls.tmp.cleanup()

    def test_the_cut_rebuilds_byte_for_byte(self):
        one = edl.build(self.edl, self.dir / "one.mkv")
        two = edl.build(self.edl, self.dir / "two.mkv")
        self.assertEqual(sha256(self.dir / "one.mkv"), sha256(self.dir / "two.mkv"))
        self.assertEqual(one["frames"], two["frames"])

    def test_the_cut_is_as_long_as_its_timeline_says(self):
        r = edl.build(self.edl, self.dir / "len.mkv")
        self.assertEqual(r["frames"], 70 - 10 + 60 + 45)
        self.assertEqual(frames(self.dir / "len.mkv"), r["frames"])
        self.assertEqual(r["timeline"], [(0, 70), (60, 60), (120, 45)])

    def test_the_cut_says_only_its_title_and_licence(self):
        edl.build(self.edl, self.dir / "meta.mkv")
        self.assertEqual(meta.check(self.dir / "meta.mkv"), [])
        self.assertEqual(meta.titled(self.dir / "meta.mkv"), ("NØNOS test", "CC-BY-4.0"))

    def test_a_loop_ends_where_it_begins(self):
        text = self.edl.read_text().split("[[audio]]")[0].replace('grade = "film"', 'grade = "neutral"\nloop = 20')
        looped = self.dir / "loop.toml"
        looped.write_text(text, encoding="utf-8")
        r = edl.build(looped, self.dir / "loop.mkv")
        self.assertEqual(r["frames"], 70 - 10 + 60 + 45 - 20)
        self.assertEqual(frames(self.dir / "loop.mkv"), r["frames"])
        from .capture import framemd5
        straight = self.dir / "straight.toml"
        straight.write_text(text.replace("loop = 20", ""), encoding="utf-8")
        edl.build(straight, self.dir / "straight.mkv")
        a, b = framemd5(self.dir / "loop.mkv"), framemd5(self.dir / "straight.mkv")
        # After the head is gone, the loop is the straight cut, frame for frame.
        self.assertEqual(a[:r["frames"] - 20], b[20:r["frames"]])
        # Its last frame is nearly the straight cut frame 19, the one just
        # before its new first: xfade ends one frame short of the whole.
        last, head, tail = raw(self.dir / "loop.mkv", r["frames"] - 1), raw(self.dir / "straight.mkv", 19), \
            raw(self.dir / "straight.mkv", r["frames"] + 19)
        self.assertLess(abs(last - head).mean(), abs(tail - head).mean() / 5)

    def test_a_still_from_the_tree_is_held(self):
        from .capture import ROOT
        golden = "userland/boot_screen_proofs/tests/goldens/quiet_1920x1080.png"
        text = self.edl.read_text().split("[[audio]]")[0] + (
            f'\n[[shot]]\nstill = "{golden}"\nsha256 = "{sha256(ROOT / golden)}"\nframes = 30\n')
        held = self.dir / "still.toml"
        held.write_text(text, encoding="utf-8")
        r = edl.build(held, self.dir / "still.mkv")
        self.assertEqual(r["frames"], 70 - 10 + 60 + 45 + 30)
        held.write_text(text.replace(sha256(ROOT / golden), "0" * 64), encoding="utf-8")
        with self.assertRaises(edl.EdlError):
            edl.build(held, self.dir / "bad-still.mkv")

    def test_a_held_film_is_refused(self):
        held = self.dir / "held.toml"
        held.write_text(self.edl.read_text().replace('grade = "film"', 'grade = "film"\nhold = "gate O-R5 open"'),
                        encoding="utf-8")
        with self.assertRaisesRegex(edl.EdlError, "O-R5"):
            edl.build(held, self.dir / "held.mkv")

    def test_a_master_not_named_is_refused(self):
        bad = self.dir / "bad.toml"
        bad.write_text(self.edl.read_text().replace('take = "b"', 'take = "a"'), encoding="utf-8")
        with self.assertRaises(edl.EdlError):
            edl.build(bad, self.dir / "bad.mkv")

    def test_a_stat_figure_comes_from_its_take(self):
        take = self.dir / "a"
        (take / "serial.log").write_text("[TIDE] 38.0 tok/s\n[TIDE] 41.2 tok/s\n")
        (take / "take.json").write_text('{"commit": "5a7e3c91d0be", "image_sha256": "9d6e3428ff",'
                                        ' "measure_command": "tide-run qwen3-0.6b"}')
        masters = {"a": {"take": "a"}}
        card = {"kind": "stat", "label": "Tide", "measure": {"master": "a", "pattern": r"([0-9.]+) tok/s"}}
        got = edl.measured(card, self.dir, masters)
        self.assertEqual(got["figure"], "41.2")
        self.assertIn("image 9d6e3428", got["source"])
        with self.assertRaises(edl.EdlError):
            edl.measured({"kind": "stat", "figure": "99"}, self.dir, masters)

    def test_a_step_mark_is_the_frame_its_step_began_on(self):
        marks = [(0, "boot"), (90, "shot:desktop"), (100, "key:ret"), (150, "shot:desktop")]
        self.assertEqual(edl.point("@shot:desktop", marks), 90)
        self.assertEqual(edl.point("@shot:desktop#2-15", marks), 135)
        self.assertEqual(edl.point("@key+4", marks), 104)
        self.assertEqual(edl.point(12, marks), 12)
        with self.assertRaises(edl.EdlError):
            edl.point("@shot:city", marks)


if __name__ == "__main__":
    unittest.main()
