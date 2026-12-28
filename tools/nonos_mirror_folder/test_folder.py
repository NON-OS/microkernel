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
import os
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
        tars = {f"{p['B']}.tar" for p in lock.values()}
        self.assertEqual({f.name for f in files if f.kind == "content" and f.where == pins.LOCK}, tars)
        # A content the signed index still names and the lock no longer pins
        # stays wanted until the seal signs the index again.
        index = json.loads((ROOT / pins.INDEX).read_text())["entries"]
        listed = {r.get("package_url", "").rsplit("/", 1)[-1] for e in index for r in e.get("releases", [])}
        self.assertEqual({f.name for f in files if f.kind == "content" and f.where == pins.INDEX},
                         {n for n in listed if n.endswith(".tar")} - tars)
        entries = [json.loads(p.read_text()) for p in sorted((ROOT / pins.IMAGES).glob("*.json"))]
        for e in entries:
            m = e["measurement"]
            self.assertIn(pins.File(f"{m}.image", e["image_size"], m, "image", e["name"], mock.ANY, e["chunk"]), files)
            self.assertIn(pins.File(f"{m}.chunks", e["list_size"], m, "chunks", e["name"], mock.ANY, e["chunk"]),
                          files)
        signed = [f for f in files if f.where == pins.INDEX]
        self.assertEqual(len(files), len(lock) + 2 * len(entries) + len(signed))

    def test_what_the_committed_signed_index_still_lists_is_wanted_until_it_is_signed_again(self):
        index = json.loads((ROOT / pins.INDEX).read_text())
        pinned = {f.name for f in pins.wanted() if f.where != pins.INDEX}
        listed = {r["package_url"].rsplit("/", 1)[-1] for e in index["entries"] for r in e["releases"]
                  if r["release_id"].startswith("nonos-image-")}
        held = {f.name for f in pins.wanted() if f.where == pins.INDEX and f.kind == "chunks"}
        self.assertEqual(held, listed - pinned, "each chunk list the index names and no entry pins")
        self.assertEqual(pins.pinned(), [f for f in pins.wanted() if f.where != pins.INDEX])

    def test_a_signed_release_no_entry_pins_gives_its_image_and_chunk_list(self):
        rel = {"release_id": "nonos-image-office@1-r0", "package_url": "http://m:80/linux/" + "ab" * 32 + ".chunks",
               "validation": {"note": "an app image of 9 packages, 8388609 bytes, pinned by its chunk list"}}
        other = dict(rel, release_id="nonos-node@1", package_url="http://m:80/linux/cd.zip")
        tar = {"release_id": "nonos-simplex-core@v1", "package_url": "http://m:80/linux/" + "ef" * 32 + ".tar",
               "package_hash": "ef" * 32, "validation": {"note": "upstream's binary, sha256 ab; content of 77 bytes"}}
        with tempfile.TemporaryDirectory() as d:
            (Path(d) / pins.INDEX).parent.mkdir(parents=True)
            (Path(d) / pins.INDEX).write_text(json.dumps({"entries": [{"releases": [rel, other]}]}))
            got = pins.signed(Path(d), set())
            self.assertEqual(got, [
                pins.File("ab" * 32 + ".image", 8388609, "ab" * 32, "image", "office", pins.INDEX, 4 << 20),
                pins.File("ab" * 32 + ".chunks", 32 + 3 * 32, "ab" * 32, "chunks", "office", pins.INDEX, 4 << 20)])
            self.assertEqual(pins.signed(Path(d), {"ab" * 32 + ".chunks"}), [], "an entry pins it already")
            (Path(d) / pins.INDEX).write_text(json.dumps({"entries": [{"releases": [tar]}]}))
            self.assertEqual(pins.signed(Path(d), set()),
                             [pins.File("ef" * 32 + ".tar", 77, "ef" * 32, "content", "simplex-core", pins.INDEX)])
            self.assertEqual(pins.signed(Path(d), {"ef" * 32 + ".tar"}), [], "the lock pins it already")
            rel["validation"]["note"] = "an app image"
            (Path(d) / pins.INDEX).write_text(json.dumps({"entries": [{"releases": [rel]}]}))
            with self.assertRaises(ValueError):
                pins.signed(Path(d), set())

    def test_a_file_only_the_signed_index_names_is_kept_not_built_and_never_stray(self):
        old = pins.File("ab.image", 1, "ab", "image", "libreoffice", pins.INDEX, 4 << 20)
        self.assertIn("keep the copy the mirror serves now", make.how(old))
        built = []
        with mock.patch.object(main, "checked", lambda linux, files: [(old, "missing")]), \
                mock.patch.object(main, "recipes", dict), \
                mock.patch.object(make, "image", lambda *a, **k: built.append(a)):
            main.made(Path("L"), [old], [], Path("C"))
        self.assertEqual(built, [], "its recipe now makes the release that replaced it")
        content = pins.File("ef.tar", 1, "ef", "content", "simplex-core", pins.INDEX)
        with mock.patch.object(main, "checked", lambda linux, files: [(content, "missing")]), \
                mock.patch.object(main, "recipes", dict), \
                mock.patch.object(make, "content", lambda *a: built.append(a)):
            main.made(Path("L"), [content], [], Path("C"))
        self.assertEqual(built, [], "its recipe now makes the content that replaced it")
        with tempfile.TemporaryDirectory() as d:
            (Path(d) / "ab.image").write_bytes(b"x")
            self.assertEqual(main.stray(Path(d), [old]), [])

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

    def test_a_relative_folder_builds_into_it_not_into_the_tree(self):
        with tempfile.TemporaryDirectory() as d:
            here = Path.cwd()
            try:
                os.chdir(d)
                at = Path(d).resolve()
                for extra, cache in (([], at / "folder/.cache"), (["--cache", "alpine"], at / "alpine")):
                    with mock.patch.object(main, "made") as made, mock.patch.object(main, "checked", lambda *a: []), \
                            mock.patch("sys.stdout", new_callable=io.StringIO):
                        main.main(["--out", "folder", "--only", "telegram-desktop", *extra])
                    linux, _, _, given = made.call_args.args[:4]
                    self.assertEqual((linux, given), (at / "folder/linux", cache))
            finally:
                os.chdir(here)

    def test_check_says_to_keep_what_only_the_signed_index_lists(self):
        with tempfile.TemporaryDirectory() as d:
            with mock.patch("sys.stdout", new_callable=io.StringIO) as said:
                main.main(["--out", d, "--check", "--only", "libreoffice"])
            text = said.getvalue()
        lines = [l for l in text.splitlines() if f"pinned in {pins.INDEX}" in l]
        self.assertEqual(len(lines), 2, text)
        for line in lines:
            self.assertIn("missing; keep the copy the mirror serves now", line)
            self.assertNotIn("made by", line)


if __name__ == "__main__":
    unittest.main()
