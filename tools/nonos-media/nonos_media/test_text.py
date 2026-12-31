# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later

"""What a film says in words, and the sound under it: leaks caught (a host
path, an address, a prompt, a dev key notice, this machine name) and guest
paths let through; captions timed from the cut, in every locale, falling
back to English and saying so; every sound the same bytes twice."""

import hashlib
import json
import tempfile
import unittest
from pathlib import Path

import numpy as np

from . import captions, leaks, song, sound


class LeakTest(unittest.TestCase):
    def test_each_kind_is_caught(self):
        for text, kind in (("see /home/alice/build", "host path"), ("at 192.168.1.20", "ipv4"),
                           ("alice@forge:~$ ls", "prompt"), ("DEV KEY: not for release", "dev key"),
                           ("qemu-system-x86_64 -m 8G", "serial host")):
            self.assertIn(kind, [k for _, k, _ in leaks.scan(text)], text)

    def test_guest_paths_and_plain_words_pass(self):
        self.assertEqual(leaks.scan("linux python3 /home/nonos/tour.py 1.5x faster in 0.9.4"), [])

    def test_this_machine_is_named(self):
        found = leaks.scan("filmed on forge-7 by alice", names={"forge-7", "alice"})
        self.assertEqual(sorted(s for _, _, s in found), ["alice", "forge-7"])

    def test_the_shipped_scenes_and_strings_are_clean(self):
        here = Path(__file__).resolve().parents[1]
        strings = list((here / "i18n").rglob("*.json"))
        self.assertTrue(strings)
        self.assertEqual(leaks.scan_files(strings, names=set()), [])
        for f in (here / "scenes").glob("*.steps"):
            typed = "\n".join(l for l in f.read_text(encoding="utf-8").splitlines() if l.startswith("type:"))
            self.assertEqual(leaks.scan(typed, f.name), [], f.name)


class CaptionTest(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        d = Path(self.tmp.name)
        for loc, table in (("en", {"a": "Booted.", "b": "Proven."}), ("de", {"a": "Gestartet."})):
            (d / loc).mkdir()
            (d / loc / "media.json").write_text(json.dumps(table), encoding="utf-8")
        self.table = captions.strings(d)
        self.edl = {"shot": [{"caption": "a"}, {}, {"caption": "b"}]}

    def tearDown(self):
        self.tmp.cleanup()

    def test_cues_follow_the_cut(self):
        cues = captions.cues(self.edl, [(0, 120), (110, 60), (170, 90)])
        self.assertEqual(cues, [(0, 120, "a"), (170, 260, "b")])

    def test_vtt_in_a_locale_with_its_fallback_named(self):
        missing = []
        text = captions.vtt([(0, 120, "a"), (170, 260, "b")], self.table, "de", 60, missing)
        self.assertTrue(text.startswith("WEBVTT\n"))
        self.assertIn("00:00:00.000 --> 00:00:02.000\nGestartet.", text)
        self.assertIn("00:00:02.833 --> 00:00:04.333\nProven.", text)
        self.assertEqual(missing, [("de", "b")])

    def test_each_script_gets_a_face_and_rtl_sits_right(self):
        ar = captions.ass([(0, 60, "a")], self.table, "ar", 60, (1920, 1080))
        self.assertIn("Style: Default,Noto Sans Arabic,", ar)
        self.assertIn(",0,3,", ar.split("Style: Default,")[1].split("\n")[0][-30:])
        ja = captions.ass([(0, 60, "a")], self.table, "ja", 60, (1920, 1080))
        self.assertIn("Noto Sans CJK JP", ja)

    def test_ass_uses_the_brand_face(self):
        text = captions.ass([(0, 60, "a")], self.table, "en", 60, (1920, 1080))
        self.assertIn("Style: Default,Geist Medium,", text)
        self.assertIn("Dialogue: 0,0:00:00.00,0:00:01.00,Default,,0,0,0,,Booted.", text)


class SoundTest(unittest.TestCase):
    def test_the_boot_sound_is_the_website_one(self):
        self.assertEqual(sound.WEB["tones"]["fifth"], 329.63)
        chime = sound.chime()[:, 0]
        # The fifth enters 120 ms after the root.
        lag = round(0.12 * sound.RATE)
        head = abs(np.fft.rfft(chime[:lag], n=sound.RATE))
        self.assertGreater(head[220], 5 * head[330])
        spectrum = abs(np.fft.rfft(sound.refusal()[:, 0]))
        freqs = np.fft.rfftfreq(len(sound.refusal()), 1 / sound.RATE)
        top = sorted(freqs[np.argsort(spectrum)[-2:]])
        self.assertAlmostEqual(top[0], 220.0, delta=1.0)
        self.assertAlmostEqual(top[1], 233.08, delta=1.0)
        self.assertLess(abs(sound.tick()).max(), abs(sound.check()).max() / 4)

    def test_every_sound_repeats_to_the_byte(self):
        with tempfile.TemporaryDirectory() as d:
            for name, sig in (("chime", sound.chime), ("check", sound.check), ("refusal", sound.refusal),
                              ("tick", sound.tick), ("bed", lambda: sound.bed(4))):
                a, b = Path(d) / f"{name}1.wav", Path(d) / f"{name}2.wav"
                sound.write(a, sig())
                sound.write(b, sig())
                self.assertEqual(hashlib.sha256(a.read_bytes()).digest(), hashlib.sha256(b.read_bytes()).digest())
                self.assertIn(name, sound.LICENCES)

    def test_the_song_drops_on_its_bar_out_of_silence(self):
        s = song.song(1, 1, 3, 2, 1)
        self.assertIn("song", sound.LICENCES)
        self.assertTrue(np.array_equal(s, song.song(1, 1, 3, 2, 1)))
        self.assertEqual(len(s), round((8 * song.BAR + song.TAIL_S) * song.RATE))
        self.assertLessEqual(np.abs(s).max(), 1.0)
        drop = round(5 * song.BAR * song.RATE)
        loud = lambda a, b: float(np.sqrt((s[drop + round(a * song.RATE):drop + round(b * song.RATE)] ** 2).mean()))
        self.assertLess(loud(-0.05, 0), loud(0, 0.3) / 20)
        self.assertLess(loud(-3, -1), loud(0, 2))


if __name__ == "__main__":
    unittest.main()
