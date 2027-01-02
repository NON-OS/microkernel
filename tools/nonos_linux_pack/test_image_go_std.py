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


"""The Go library cache of the go image (image_go_std.py), with a stand-in
for the go of the tree: the commands it is run with, the packages it
builds, the settings of the box, and the refusals."""

import io
import re
import subprocess
import tarfile
import tempfile
import unittest
import unittest.mock
from pathlib import Path
from types import SimpleNamespace

from nonos_linux_pack import image_cli, image_go_std as g
from nonos_mirror_folder import make

ROOT = Path(__file__).resolve().parents[2]
LISTED = "errors\ninternal/abi\ntesting\ntesting [agent.test]\nagent\nagent [agent.test]\nagent.test\n"


def go_tar(with_go=True) -> bytes:
    out = io.BytesIO()
    with tarfile.open(fileobj=out, mode="w") as t:
        for name in (["usr/lib/go/bin/go"] if with_go else []) + ["usr/lib/go/VERSION"]:
            body = b"go"
            info = tarfile.TarInfo(name)
            info.size = len(body)
            t.addfile(info, io.BytesIO(body))
        link = tarfile.TarInfo("usr/bin/go")
        link.type, link.linkname = tarfile.SYMTYPE, "/usr/lib/go/bin/go"
        t.addfile(link)
    return out.getvalue()


def musl_tar() -> bytes:
    out = io.BytesIO()
    with tarfile.open(fileobj=out, mode="w") as t:
        info = tarfile.TarInfo("lib/ld-musl-x86_64.so.1")
        info.size = 4
        t.addfile(info, io.BytesIO(b"musl"))
    return out.getvalue()


class Go:
    """The go of the tree: answers list, lays `size` bytes of cache on build."""

    def __init__(self, size=g.LEAST, fail=None):
        self.calls, self.size, self.fail = [], size, fail

    def __call__(self, argv, env, **_):
        self.calls.append((argv, env))
        root, args = Path(argv[5]), argv[6:]
        if self.fail and self.fail in args:
            return SimpleNamespace(returncode=1, stdout="", stderr="go: no\ngo: it broke\n")
        self.loader = (root / "lib/ld-musl-x86_64.so.1").is_file()
        if "list" in args:
            return SimpleNamespace(returncode=0, stdout=LISTED, stderr="")
        (root / "tmp/std/ab").mkdir(parents=True)
        (root / "tmp/std/trim.txt").write_bytes(b"1798898392")
        (root / "tmp/std/ab/ab-d").write_bytes(b"x" * self.size)
        return SimpleNamespace(returncode=0, stdout="", stderr="")


class Cache(unittest.TestCase):
    def test_the_cache_is_built_by_the_go_of_the_tree_in_a_namespace_of_its_own(self):
        run = Go()
        with tempfile.TemporaryDirectory() as into:
            self.assertEqual(g.lay([go_tar(), musl_tar()], Path(into), run), g.LEAST)
            self.assertTrue((Path(into) / g.PATH / "ab/ab-d").is_file())
            self.assertFalse((Path(into) / g.PATH / "trim.txt").exists(), "the time of the build")
        self.assertTrue(run.loader, "the go is linked to the C library of the image")
        (listed, env), (built, _) = run.calls
        self.assertEqual(listed[:5], ["unshare", "-rm", "sh", "-c", g.RUN])
        self.assertIn('exec chroot "$0" /usr/lib/go/bin/go "$@"', g.RUN)
        self.assertEqual(listed[6:], ["-C", "/tmp/w", "list", "-deps", "-test", "."])
        self.assertEqual(built[6:9], ["-C", "/tmp/w", "build"])
        self.assertEqual(built[9:], ["errors", "internal/abi", "testing", "maps", "math/big",
                                     "container/heap", "container/list"], "each package once, the module left out")
        for k, v in {"CGO_ENABLED": "0", "GOFLAGS": "-vet=off -p=1", "GOPROXY": "off",
                     "GOCACHE": "/tmp/std", "GOROOT": "/usr/lib/go"}.items():
            self.assertEqual(env[k], v, k)

    def test_the_settings_are_those_of_the_box_and_of_go_std_sh(self):
        script = (ROOT / "userland/tool_agent/go_std.sh").read_text()
        box = (ROOT / "userland/tool_agent/src/script.rs").read_text()
        for k in ("GOFLAGS", "CGO_ENABLED", "GOTOOLCHAIN", "GOENV", "GOTELEMETRY", "GOPROXY"):
            v = g.ENV[k]
            said = f"{k}='{v}'" if " " in v else f"{k}={v}"
            self.assertIn(said, script, k)
            self.assertIn(said, box, k)
        self.assertIn(f"/{g.PATH}", box, "GO_STD")
        self.assertEqual(re.search(r"\) (maps math/big container/heap container/list)\n", script).group(1),
                         " ".join(g.BESIDES))

    def test_two_builds_at_two_times_give_the_same_cache(self):
        head = b"v1 " + b"a" * 64 + b" " + b"b" * 64 + b" " + b"2830".rjust(20) + b" "
        seen = []
        for at in (b"1798898392015983449", b"1798898394015983449"):
            with tempfile.TemporaryDirectory() as t:
                (Path(t) / "aa").mkdir()
                (Path(t) / "aa/aa-a").write_bytes(head + at.rjust(20) + b"\n")
                (Path(t) / "aa/bb-d").write_bytes(b"built")
                (Path(t) / "trim.txt").write_bytes(at)
                g.steady(Path(t))
                seen.append({p.name: p.read_bytes() for p in Path(t).rglob("*") if p.is_file()})
        self.assertEqual(seen[0], seen[1])
        self.assertEqual(seen[0], {"aa-a": head + b"1".rjust(20) + b"\n", "bb-d": b"built"})
        with tempfile.TemporaryDirectory() as t:
            (Path(t) / "aa").mkdir()
            (Path(t) / "aa/aa-a").write_bytes(b"v2 something else\n")
            with self.assertRaisesRegex(ValueError, "is not of the form known"):
                g.steady(Path(t))

    def test_a_cache_too_small_or_missing_is_refused(self):
        with tempfile.TemporaryDirectory() as into:
            with self.assertRaisesRegex(ValueError, r"would carry no prebuilt standard library at "
                                                    r"/usr/lib/go/nonos-std \(0 bytes in 0 files"):
                g.check(Path(into))
            with self.assertRaisesRegex(ValueError, "no prebuilt standard library"):
                g.lay([go_tar(), musl_tar()], Path(into), Go(size=1000))

    def test_a_go_that_fails_or_a_package_without_go_is_refused(self):
        with tempfile.TemporaryDirectory() as into:
            with self.assertRaisesRegex(ValueError, "go -C /tmp/w build failed: go: it broke"):
                g.lay([go_tar(), musl_tar()], Path(into), Go(fail="build"))
            with self.assertRaisesRegex(ValueError, "the go package holds no /usr/lib/go/bin/go"):
                g.lay([go_tar(with_go=False)], Path(into), Go())

    def test_the_go_recipe_ships_the_cache_and_the_cli_knows_it(self):
        self.assertIn("--go-std", make.IMAGES["go"])
        self.assertFalse(any("--go-std" in args for name, args in make.IMAGES.items() if name != "go"))
        self.assertTrue(image_cli.parser().parse_args(["--package", "go", "--out", "o", "--go-std"]).go_std)
        a = SimpleNamespace(package="gcc", extras=[], mirror="m", release="v3.25")
        with unittest.mock.patch.object(image_cli.image_closure, "closure", return_value=[SimpleNamespace(name="gcc")]):
            with self.assertRaisesRegex(ValueError, "--go-std: the closure holds no go and no musl package"):
                image_cli.go_std(a, None, None, Path("c"), None, Path("i"))


if __name__ == "__main__":
    unittest.main()
