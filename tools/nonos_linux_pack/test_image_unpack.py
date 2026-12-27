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

"""image_unpack.py: an image laid out as the tree it was built from, its
files byte for byte and a file carried in pieces put back whole; a member
off its digest, a cut image or pieces that do not make their file are
refused. Also the release an image is built from reaches every fetch."""

import tempfile
import unittest
from pathlib import Path
from unittest import mock

from . import image_build, image_cli, image_format, image_members, image_unpack, image_vector
from .test_image_pieces import PAGE, body, small

WHOLE = body(10 * PAGE + 123)
TREE = {"usr/lib/libhuge.so": WHOLE, "usr/bin/hello": b"\x7fELF hello", "etc/hello.conf": b"x = 1\n"}


def image(tree=TREE) -> bytes:
    raw, room = small()
    with raw, room:
        parts = image_members.members([("hello", image_vector.tar(tree))], "/usr/bin/hello")
    return image_format.build(parts, image_members.version(parts))


def unpacked(img: bytes) -> dict:
    with tempfile.TemporaryDirectory() as d:
        image_unpack.unpack(img, Path(d))
        return {str(p.relative_to(d)): p.read_bytes() for p in Path(d).rglob("*") if p.is_file()}


class Unpack(unittest.TestCase):
    def test_every_file_comes_back_and_the_one_in_pieces_whole(self):
        img = image(TREE)
        self.assertEqual(int.from_bytes(img[8:10], "little"), image_format.VERSION_PIECES, "cut into pieces")
        self.assertEqual(unpacked(img), TREE)

    def test_an_image_with_no_pieces_comes_back_too(self):
        small_tree = {k: v for k, v in TREE.items() if k != "usr/lib/libhuge.so"}
        self.assertEqual(unpacked(image(small_tree)), small_tree)

    def test_a_member_off_its_digest_is_refused(self):
        img = bytearray(self.rebuilt(image_unpack.members(image()), lambda i, t: t))
        img[-1] ^= 1
        with self.assertRaisesRegex(ValueError, "not the member"):
            image_unpack.members(bytes(img))

    def rebuilt(self, parts, change) -> bytes:
        """The image of `parts`, each stored plain and passed through `change`."""
        made = [image_format.Part(n.encode(), image_format.TAR, change(i, t), change(i, t))
                for i, (n, t) in enumerate(parts)]
        return image_format.build(made, image_format.VERSION_PIECES)

    def test_a_cut_image_is_refused(self):
        with self.assertRaisesRegex(ValueError, "whole"):
            image_unpack.members(image()[:-1])
        bad = bytearray(image())
        bad[0] ^= 1
        with self.assertRaisesRegex(ValueError, "whole"):
            image_unpack.members(bytes(bad))

    def test_pieces_that_do_not_make_their_file_are_refused(self):
        parts = image_unpack.members(image())
        run = WHOLE[2 * PAGE:2 * PAGE + 64]
        held = [i for i, (_, t) in enumerate(parts) if run in t]
        self.assertTrue(held)
        img = self.rebuilt(parts, lambda i, t: t.replace(run, bytes(64), 1) if i == held[0] else t)
        with tempfile.TemporaryDirectory() as d, self.assertRaisesRegex(ValueError, "pieces do not make"):
            image_unpack.unpack(img, Path(d))

    def test_the_command_takes_an_image_and_a_folder(self):
        with tempfile.TemporaryDirectory() as d:
            (Path(d) / "a.image").write_bytes(image())
            self.assertEqual(image_unpack.main([str(Path(d) / "a.image"), str(Path(d) / "t")]), 0)
            self.assertEqual((Path(d) / "t/usr/lib/libhuge.so").read_bytes(), WHOLE)
            self.assertEqual(image_unpack.main([str(Path(d) / "a.image")]), 2)


class Release(unittest.TestCase):
    def test_the_release_given_is_the_one_every_fetch_asks_for(self):
        asked = []

        def fetch(url, at, cap, fresh=False):
            asked.append(url)
            raise ValueError("offline")
        with mock.patch.object(image_build, "fetch", fetch), tempfile.TemporaryDirectory() as d:
            for call in (lambda: image_build.index("M", Path(d), "v3.25"),
                         lambda: image_build.files("M", Path(d), mock.Mock(branch=0, name="p", version="1", size=1),
                                                   "v3.25")):
                with self.assertRaises(ValueError):
                    call()
        self.assertEqual(len(asked), 2)
        self.assertTrue(all(u.startswith("M/v3.25/") for u in asked), asked)

    def test_the_build_fetches_each_package_from_its_release(self):
        asked = []

        def files(mirror, cache, pkg, release):
            asked.append(release)
            raise ValueError("offline")
        pkg = mock.Mock(branch=0, version="1")
        pkg.name = "p"
        with mock.patch.object(image_build, "files", files), \
                mock.patch.object(image_build.image_closure, "closure", lambda ix, name, extras: [pkg]):
            with self.assertRaises(ValueError):
                image_build.build(None, "M", Path("."), "p", (), 1 << 16, release="v3.25")
        self.assertEqual(asked, ["v3.25"])

    def test_with_none_given_it_is_the_catalogues(self):
        a = image_cli.parser().parse_args(["--package", "p", "--out", "o"])
        self.assertEqual(a.release, image_build.RELEASE)
        self.assertEqual(image_cli.parser().parse_args(["--package", "p", "--out", "o", "--release", "v3.25"]).release,
                         "v3.25")

    def test_the_command_hands_its_release_to_the_build(self):
        seen = {}

        def index(mirror, cache, release):
            seen["index"] = release
            return object()

        def build(*args):
            seen["build"] = args[-1]
            raise ValueError("stop")
        with mock.patch.object(image_build, "index", index), mock.patch.object(image_build, "build", build), \
                tempfile.TemporaryDirectory() as d:
            self.assertEqual(image_cli.main(["--package", "p", "--out", d, "--release", "v3.25"]), 1)
        self.assertEqual(seen, {"index": "v3.25", "build": "v3.25"})


if __name__ == "__main__":
    unittest.main()
