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
"""The sample media (tools/nonos-sample-media): the same bytes every run, at
the store paths make and the seal declare and the folders Videos and Music
read, playable in the shapes those apps take, and a small share of the
store bound they count against."""

import importlib.machinery
import importlib.util
import json
import struct
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent.parent
LOADER = importlib.machinery.SourceFileLoader("sample_media", str(ROOT / "tools/nonos-sample-media"))
SPEC = importlib.util.spec_from_loader("sample_media", LOADER)
media = importlib.util.module_from_spec(SPEC)
LOADER.exec_module(media)

STORE_BOUND = 100663296
MADE = media.contents()


class SampleMedia(unittest.TestCase):
    def test_every_run_makes_the_same_bytes(self):
        self.assertEqual(media.contents(), MADE)

    def test_the_store_declares_each_file_at_its_path(self):
        groups = json.loads((ROOT / "tools/nix/store.json").read_text())
        declared = {(e["path"], e["file"]) for e in groups["media"]}
        made = {(path, "target/sample-media/" + name) for path, name in media.FILES}
        self.assertEqual(declared, made)
        self.assertEqual({name for _, name in media.FILES}, set(MADE))

    def test_each_file_sits_where_its_app_looks(self):
        videos = (ROOT / "userland/capsule_video_player/src/catalog/folders.rs").read_text()
        music = (ROOT / "userland/capsule_audio_player/src/fetch/name.rs").read_text()
        for path, _ in media.FILES:
            folder, name = path.rsplit("/", 1)
            if name.endswith(".avi"):
                self.assertIn(f'"{folder}"', videos)
            else:
                self.assertIn(f'pub const MUSIC_DIR: &str = "{folder}";', music)

    def test_the_film_is_an_mjpeg_avi_the_player_decodes(self):
        avi = MADE["test-pattern.avi"]
        self.assertEqual((avi[:4], avi[8:12]), (b"RIFF", b"AVI "))
        self.assertEqual(struct.unpack_from("<I", avi, 4)[0], len(avi) - 8)
        at = avi.index(b"strf") + 8
        width, height, _, _, codec = struct.unpack_from("<iiHH4s", avi, at + 4)
        self.assertEqual((width, height, codec), (320, 240, b"MJPG"))
        idx = avi.index(b"idx1")
        movi = avi.index(b"movi")
        entries = avi[idx + 8:idx + 8 + struct.unpack_from("<I", avi, idx + 4)[0]]
        self.assertEqual(len(entries) // 16, media.FRAMES)
        for k in range(media.FRAMES):
            _, flags, off, size = struct.unpack_from("<4sIII", entries, 16 * k)
            frame = avi[movi + off + 8:movi + off + 8 + size]
            self.assertEqual((flags, frame[:2], frame[-2:]), (0x10, b"\xff\xd8", b"\xff\xd9"))

    def test_the_tones_are_pcm_music_plays(self):
        for name in ("a440.wav", "c-major-scale.wav"):
            w = MADE[name]
            self.assertEqual((w[:4], w[8:12], w[12:16]), (b"RIFF", b"WAVE", b"fmt "), name)
            fmt, channels, rate, _, _, bits = struct.unpack_from("<HHIIHH", w, 20)
            self.assertEqual((fmt, channels, rate, bits), (1, 1, 44_100, 16), name)
            samples = struct.unpack_from(f"<{(len(w) - 44) // 2}h", w, 44)
            self.assertEqual((samples[0], samples[-1]), (0, 0), "a click at either end")
            self.assertLess(max(map(abs, samples)), 1 << 14)

    def test_they_take_under_one_percent_of_the_store_bound(self):
        total = sum(map(len, MADE.values()))
        self.assertLess(total, STORE_BOUND // 100)
        self.assertEqual(media.WIDTH % 8 + media.HEIGHT % 8, 0, "flat 8x8 blocks only")


if __name__ == "__main__":
    unittest.main()
