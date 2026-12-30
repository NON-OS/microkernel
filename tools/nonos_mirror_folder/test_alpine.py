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
"""The kept Alpine tree: what it must hold, how a package gets there, and
how each is held to the kept signed index. No test here reaches the
network. Run: python3 -m unittest discover -s tools/nonos_mirror_folder -t tools"""

import io
import json
import tempfile
import unittest
from pathlib import Path
from types import SimpleNamespace
from unittest import mock

from . import alpine, main, make, pins


class Index:
    def __init__(self, *names):
        self.pkgs = [SimpleNamespace(name=n.rsplit("-", 2)[0], version="-".join(n.rsplit("-", 2)[1:])) for n in names]


class Alpine(unittest.TestCase):
    def test_every_package_an_image_names_is_wanted_once(self):
        named = set()
        for p in (pins.ROOT / pins.IMAGES).glob("*.json"):
            named.update(json.loads(p.read_text())["packages"])
        self.assertEqual(alpine.packages(), sorted(named))

    def test_the_indexes_and_each_apk_are_kept_in_alpine_layout(self):
        with tempfile.TemporaryDirectory() as d:
            cache, out = Path(d) / "cache", Path(d) / "out"
            (cache / "community").mkdir(parents=True)
            (cache / "main").mkdir()
            (cache / "main-APKINDEX.tar.gz").write_bytes(b"i")
            (cache / "community" / "npm-1-r0.apk").write_bytes(b"a")
            self.assertEqual(alpine.kept(cache, out, ["npm-1-r0", "zlib-2-r0"]), ["zlib-2-r0"])
            top = out / "alpine" / "v3.20"
            self.assertEqual((top / "community" / "x86_64" / "npm-1-r0.apk").read_bytes(), b"a")
            self.assertEqual((top / "main" / "x86_64" / "APKINDEX.tar.gz").read_bytes(), b"i")

    def test_only_what_the_cache_lacks_is_fetched_and_held_to_the_index(self):
        with tempfile.TemporaryDirectory() as d:
            cache = Path(d)
            (cache / "main").mkdir()
            (cache / "main" / "musl-1-r0.apk").write_bytes(b"m")
            got = []
            gone = alpine.fill(cache, ["musl-1-r0", "npm-1-r0", "old-1-r0"], "https://m",
                               lambda mirror, c, release: Index("musl-1-r0", "npm-1-r0"),
                               lambda mirror, c, p, release: got.append(f"{p.name}-{p.version}"))
            self.assertEqual(got, ["npm-1-r0"])
            self.assertEqual(gone, ["old-1-r0"], "a version the index no longer has is named")
            self.assertEqual(alpine.fill(cache, ["musl-1-r0"], "https://m", None, None), [], "nothing to fetch")

    def test_each_kept_package_is_held_to_the_kept_signed_index(self):
        def files(mirror, cache, p, release):
            Path(cache).mkdir(parents=True, exist_ok=True)
            (Path(cache) / f"{p.name}.apk").write_bytes(b"x")
            if p.name == "bad":
                raise ValueError("bad: 3 bytes where the signed index says 4")
        with tempfile.TemporaryDirectory() as d:
            out = Path(d)
            ix = lambda mirror, cache, release: Index("ok-1-r0", "bad-1-r0")  # noqa: E731
            said = alpine.problems(out, ["ok-1-r0", "bad-1-r0", "gone-1-r0"], ix, files)
            self.assertEqual(said, [("bad-1-r0", "bad: 3 bytes where the signed index says 4"),
                                    ("gone-1-r0", "not in the kept signed index")])

            def unsigned(mirror, cache, release):
                raise ValueError("not signed by a pinned key")
            self.assertEqual(alpine.problems(out, ["ok-1-r0"], unsigned, files)[0][0], "APKINDEX")
            self.assertFalse((out / "alpine" / ".check").exists(), "the check leaves nothing behind")

    def test_an_image_is_built_from_the_kept_tree_when_asked(self):
        cmd = make.image_command("nodejs", Path("o"), Path("c"), "file:///kept/alpine")
        self.assertEqual(cmd[cmd.index("--mirror") + 1], "file:///kept/alpine")
        self.assertNotIn("--mirror", make.image_command("nodejs", Path("o"), Path("c")))

    def test_a_kept_tree_holds_the_build_to_its_committed_entry(self):
        cmd = make.image_command("nodejs", Path("o"), Path("c"), kept="file:///kept/alpine")
        self.assertEqual(cmd[cmd.index("--kept") + 1], "file:///kept/alpine")
        self.assertTrue(cmd[cmd.index("--pinned") + 1].endswith("images/linux.nonos-image-nodejs.json"))
        plain = make.image_command("nodejs", Path("o"), Path("c"), "file:///kept/alpine")
        self.assertNotIn("--pinned", plain)
        self.assertNotIn("--kept", plain)
        ran = []
        with mock.patch.object(make, "image", lambda *a, **k: ran.append(k)):
            f = pins.File("x.image", 1, "00", "image", "nodejs", "e.json")
            main.made(Path("L"), [f], [], Path("C"), kept="file:///kept/alpine")
        self.assertEqual(ran[0]["kept"], "file:///kept/alpine")

    def test_each_image_names_the_release_it_is_built_from(self):
        self.assertEqual(make.release_of("gcc"), "v3.25")
        self.assertEqual(make.release_of("clang23"), "v3.25")
        with mock.patch.dict(make.IMAGES, {"plain": ["--mask", "TTY"]}):
            self.assertEqual(make.release_of("plain"), make.RELEASE, "no --release: the catalogue's")
        cmd = make.image_command("rust", Path("o"), Path("c"))
        self.assertEqual(cmd[cmd.index("--release") + 1], "v3.25")

    def test_a_release_is_fetched_kept_and_held_in_its_own_tree(self):
        asked = []
        with tempfile.TemporaryDirectory() as d:
            cache, out = Path(d) / "cache", Path(d) / "out"
            (cache / "main").mkdir(parents=True)
            (cache / "main" / "npm-1-r0.apk").write_bytes(b"a")
            alpine.fill(cache, ["zlib-2-r0"], "M", lambda m, c, r: asked.append(("index", r)) or Index("zlib-2-r0"),
                        lambda m, c, p, r: asked.append(("apk", r)), "v3.25")
            self.assertEqual(alpine.kept(cache, out, ["npm-1-r0"], "v3.25"), [])
            self.assertTrue((out / "alpine/v3.25/main/x86_64/npm-1-r0.apk").is_file())
            alpine.problems(out, ["npm-1-r0"], lambda m, c, r: asked.append(("held", r)) or Index("npm-1-r0"),
                            lambda m, c, p, r: asked.append(("held-apk", r)), "v3.25")
        self.assertEqual(asked, [("index", "v3.25"), ("apk", "v3.25"), ("held", "v3.25"), ("held-apk", "v3.25")])

    def test_each_release_is_kept_apart_and_counted_once(self):
        seen = []
        a = SimpleNamespace(check=False, cache=Path("C"), out=Path("O"), alpine_mirror="M")
        with mock.patch.object(alpine, "fill", lambda c, w, m, i, f, r: seen.append(("fill", c, r, w)) or []), \
                mock.patch.object(alpine, "kept", lambda c, o, w, r: seen.append(("kept", c, r, w))), \
                mock.patch.object(alpine, "problems", lambda o, w, i, f, r: [(r, len(w))]), \
                mock.patch("sys.stdout", new_callable=io.StringIO) as said:
            found = main.kept_alpine(a, ["gcc", "telegram-desktop"])
        releases = sorted({s[2] for s in seen})
        self.assertEqual(releases, ["v3.23", "v3.25"])
        for _, cache, release, wanted in seen:
            self.assertEqual(cache, Path("C/alpine") / release)
        gcc = json.loads((pins.ROOT / pins.IMAGES / "linux.nonos-image-gcc.json").read_text())["packages"]
        self.assertIn(("fill", Path("C/alpine/v3.25"), "v3.25", sorted(set(gcc))), seen)
        other = json.loads((pins.ROOT / pins.IMAGES / "linux.nonos-image-telegram-desktop.json").read_text())["packages"]
        self.assertEqual(dict(found), {"v3.25": len(set(gcc)), "v3.23": len(set(other))})
        total = len(set(gcc)) + len(set(other))
        self.assertIn(f"{total - 2} of {total} Alpine packages", said.getvalue())

    def test_an_image_is_built_with_the_cache_of_its_release(self):
        built = []
        f = SimpleNamespace(package="gcc", kind="image", where=pins.IMAGES)
        with mock.patch.object(main, "checked", lambda linux, files: [(f, "missing")]), \
                mock.patch.object(main, "recipes", dict), \
                mock.patch.object(make, "image", lambda p, l, c, mirror=None: built.append((p, c))):
            main.made(Path("L"), [f], [], Path("C"))
        self.assertEqual(built, [("gcc", Path("C/alpine/v3.25"))])


if __name__ == "__main__":
    unittest.main()
