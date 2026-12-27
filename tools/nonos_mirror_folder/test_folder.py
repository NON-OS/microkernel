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
"""The mirror folder: what it must hold, how a file is held to its pin, and
the command each image is made by. No test here reaches the network. Run:
python3 -m unittest discover -s tools/nonos_mirror_folder -t tools"""

import hashlib
import io
import json
import re
import tempfile
import unittest
from pathlib import Path
from unittest import mock

from . import main, make, pins

ROOT = pins.ROOT


def b3(data: bytes) -> str:
    """A stand-in digest: the rule is that the pin is the digest, whichever."""
    return hashlib.sha256(data).hexdigest()


def chunks(image: bytes, chunk: int) -> bytes:
    return b"L" + b"".join(b3(image[i:i + chunk]).encode() for i in range(0, len(image), chunk))


class Pins(unittest.TestCase):
    def test_every_content_and_image_the_tree_pins_is_wanted(self):
        lock = json.loads((ROOT / pins.LOCK).read_text())["sources"]
        files = pins.wanted()
        self.assertEqual({f.name for f in files if f.kind == "content"}, {f"{p['B']}.tar" for p in lock.values()})
        entries = [json.loads(p.read_text()) for p in sorted((ROOT / pins.IMAGES).glob("*.json"))]
        for e in entries:
            m = e["measurement"]
            self.assertIn(pins.File(f"{m}.image", e["image_size"], m, "image", e["name"], mock.ANY, e["chunk"]), files)
            self.assertIn(pins.File(f"{m}.chunks", e["list_size"], m, "chunks", e["name"], mock.ANY, e["chunk"]),
                          files)
        self.assertEqual(len(files), len(lock) + 2 * len(entries))

    def test_each_kind_is_held_to_its_own_pin(self):
        with tempfile.TemporaryDirectory() as d:
            at = Path(d) / "x"
            judge = lambda f: pins.problem(f, at, b3, b3, chunks)  # noqa: E731
            body = b"content"
            tar = pins.File("x", len(body), b3(body), "content", "p", "w")
            self.assertEqual(judge(tar), "missing")
            at.write_bytes(body)
            self.assertEqual(judge(tar), "")
            at.write_bytes(b"contenT")
            self.assertEqual(judge(tar), "not the pinned content")
            at.write_bytes(b"content!")
            self.assertEqual(judge(tar), "8 bytes, pinned 7")
            image = b"abcdefgh"
            listed = chunks(image, 4)
            at.write_bytes(image)
            self.assertEqual(judge(pins.File("x", 8, b3(listed), "image", "p", "w", 4)), "")
            self.assertEqual(judge(pins.File("x", 8, b3(listed), "image", "p", "w", 2)), "not the pinned image")
            at.write_bytes(listed)
            self.assertEqual(judge(pins.File("x", len(listed), b3(listed), "chunks", "p", "w")), "")
            self.assertEqual(judge(pins.File("x", len(listed), b3(b"other"), "chunks", "p", "w")),
                             "not the pinned chunk list")


class Recipes(unittest.TestCase):
    def test_every_image_entry_has_a_recipe_with_its_mask_and_program(self):
        for p in sorted((ROOT / pins.IMAGES).glob("*.json")):
            e = json.loads(p.read_text())
            args = make.IMAGES[e["name"]]
            box = e["box"]
            self.assertEqual(set(args[args.index("--mask") + 1].split()), set(box["mask"]), e["name"])
            self.assertEqual(args[args.index("--program") + 1], box["program"], e["name"])
        self.assertEqual(set(make.IMAGES), {json.loads(p.read_text())["name"]
                                            for p in (ROOT / pins.IMAGES).glob("*.json")})

    def test_the_pages_give_the_same_commands(self):
        pages = "".join((ROOT / f"docs/market/{n}").read_text() for n in ("app-images-build.md",
                                                                           "app-images-toolchains.md"))
        pages = re.sub(r"\\\n\s*", "", pages)
        for package, args in make.IMAGES.items():
            if package == "telegram-desktop":
                continue
            line = next(l for l in pages.splitlines() if f"image --package {package} " in l)
            withs = re.findall(r"--with (\S+)", line)
            self.assertEqual(withs, [args[i + 1] for i, a in enumerate(args) if a == "--with"], package)

    def test_an_image_is_built_by_its_command_and_only_its_two_files_kept(self):
        def run(cmd, cwd):
            out = Path(cmd[cmd.index("--out") + 1])
            for suffix in (".image", ".chunks", ".json"):
                (out / f"m{suffix}").write_bytes(b"x")
            self.assertEqual(cmd[1:6], ["-m", "nonos_linux_pack", "image", "--package", "nodejs"])
            self.assertIn("npm", cmd)
            return mock.Mock(returncode=0)
        with tempfile.TemporaryDirectory() as d:
            make.image("nodejs", Path(d), Path(d) / "cache", run)
            self.assertEqual(sorted(p.name for p in Path(d).iterdir()), ["m.chunks", "m.image"])

    def test_a_content_comes_from_the_first_place_that_holds_it(self):
        f = pins.File("b.tar", 1, "b", "content", "darkfi-drk", "w")
        with tempfile.TemporaryDirectory() as d:
            first, second, linux = (Path(d) / n for n in ("first", "second", "linux"))
            for p in (first, second, linux):
                p.mkdir()
            (second / "b.tar").write_bytes(b"2")
            ran = mock.Mock()
            make.content(f, linux, [None, first, second], {"commit": "c"}, ran)
            self.assertEqual((linux / "b.tar").read_bytes(), b"2")
            (first / "b.tar").write_bytes(b"1")
            make.content(f, linux, [None, first, second], {"commit": "c"}, ran)
            self.assertEqual((linux / "b.tar").read_bytes(), b"1", "the first place that holds it")
            (linux / "b.tar").unlink()
            make.content(f, linux, [Path(d) / "none"], {"commit": "c"}, ran)
            ran.assert_not_called()
            self.assertFalse((linux / "b.tar").exists(), "a built recipe is never fetched from upstream")
            make.content(f, linux, [Path(d) / "none"], {"asset": "https://x"}, ran)
            self.assertIn("--package-out", ran.call_args[0][0])
        self.assertIn("nonos-darkfi-contents", make.how(f))
        self.assertIn("--write-lock", make.how(pins.File("s.tar", 1, "s", "content", "simplex-core", "w")))

    def test_check_names_what_lacks_and_what_no_pin_names(self):
        with tempfile.TemporaryDirectory() as d:
            (Path(d) / "linux").mkdir()
            (Path(d) / "linux" / "stray.tar").write_bytes(b"x")
            with mock.patch("sys.stdout", new_callable=io.StringIO) as said:
                self.assertEqual(main.main(["--out", d, "--check", "--only", "nodejs"]), 1)
            text = said.getvalue()
        self.assertIn("missing; made by tools/nonos-mirror-folder", text)
        self.assertIn("linux/stray.tar: no listing names it", text)
        self.assertIn("0 of 2 files hold their pins", text)


if __name__ == "__main__":
    unittest.main()
