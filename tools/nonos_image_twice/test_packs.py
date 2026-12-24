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
"""nonos-image-twice --packs: every NONOS-TOOLS pack of tools/nix/store.json
is built, then built again with --check, from the checkout and without an
image; a pack that differs is named down to each file in it. Each build
ends with a [STEP] line and the whole with a [BUDGET] line."""

import contextlib
import io
import os
import re
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path
from unittest import mock

HERE = Path(__file__).resolve().parent
ROOT = HERE.parent.parent
sys.path.insert(0, str(ROOT / "tools"))

from nonos_build_budget import steps as table  # noqa: E402
from nonos_image_twice import rebuild  # noqa: E402
from nonos_image_twice.test_command import load  # noqa: E402
from nonos_ruby.pack import pack  # noqa: E402

STORE = ROOT / "tools/nix/store.json"


def write_pack(path, files):
    """A pack of {name: bytes}, in the given order, by tools/nonos_ruby/pack.py."""
    with tempfile.TemporaryDirectory() as d:
        pairs = []
        for i, (name, data) in enumerate(files.items()):
            p = os.path.join(d, str(i))
            Path(p).write_bytes(data)
            pairs.append((name, p))
        Path(path).write_bytes(pack(pairs))


class Packs(unittest.TestCase):
    def test_every_pack_the_capsules_install_is_checked(self):
        installed = set(re.findall(r"install -D -m 0644 \$\{upstream\.([a-z0-9-]+)\}/share/[^ ]+\.pack",
                                   (ROOT / "tools/nix/capsules.nix").read_text()))
        self.assertTrue(installed)
        self.assertEqual(rebuild.packs(STORE), sorted(installed))

    def test_an_entry_from_no_upstream_build_is_refused(self):
        with tempfile.TemporaryDirectory() as d:
            p = Path(d) / "store.json"
            p.write_text('{"g": [{"path": "/toolchains/x/x.pack", "file": "target/x/x.pack"}]}')
            with self.assertRaises(ValueError):
                rebuild.packs(p)

    def test_the_files_of_a_pack_are_read_back(self):
        with tempfile.TemporaryDirectory() as d:
            p = Path(d) / "a.pack"
            write_pack(p, {"cases.txt": b"run a\n", "R/library/base/DESCRIPTION": b"Built: x\n"})
            got = rebuild.members(p)
            self.assertEqual(list(got), ["cases.txt", "R/library/base/DESCRIPTION"])
            self.assertEqual(len(got["cases.txt"]), 64)
            raw = p.read_bytes()
            for cut in (raw[:-1], raw[:12], raw + b"x", b"NOTAPACK" + raw[8:]):
                p.write_bytes(cut)
                self.assertIsNone(rebuild.members(p))

    def test_each_file_that_differs_in_a_pack_is_named(self):
        with tempfile.TemporaryDirectory() as d:
            first, second = Path(d) / "1", Path(d) / "2"
            for top, built in ((first, b"Built: 10:00\n"), (second, b"Built: 10:01\n")):
                (top / "share").mkdir(parents=True)
                files = {"cases.txt": b"run a\n", "R/doc/COPYING": b"same\n", "R/library/base/DESCRIPTION": built}
                if top == second:
                    files["R/extra"] = b"new\n"
                write_pack(top / "share/r-test.pack", files)
            self.assertEqual(rebuild.named(first, second), [
                "share/r-test.pack: differs",
                "  R/extra: only in the second pack",
                "  R/library/base/DESCRIPTION: differs"])

    def test_the_same_files_in_another_order_are_named(self):
        with tempfile.TemporaryDirectory() as d:
            a, b = Path(d) / "a.pack", Path(d) / "b.pack"
            write_pack(a, {"x": b"1", "y": b"2"})
            write_pack(b, {"y": b"2", "x": b"1"})
            self.assertEqual(rebuild.inside(a, b), ["the same files in another order"])


class Command(unittest.TestCase):
    def setUp(self):
        self.tool = load()

    def run_packs(self, stderr="", code=0, args=()):
        calls = []

        def run(cmd, **kw):
            calls.append((cmd, kw.get("cwd")))
            if "eval" in cmd:
                slug = re.search(r"\.#upstream-([a-z0-9-]+)\.drvPath", " ".join(cmd)).group(1)
                return subprocess.CompletedProcess(cmd, 0, f"/nix/store/x-{slug}.drv\n", "")
            if "--check" in cmd:
                return subprocess.CompletedProcess(cmd, code, None, stderr)
            return subprocess.CompletedProcess(cmd, 0, "", "")
        out = io.StringIO()
        with mock.patch("subprocess.run", side_effect=run), \
                mock.patch.object(self.tool, "build", side_effect=AssertionError("no image is built")), \
                contextlib.redirect_stdout(out):
            code = self.tool.main(["--packs", *args])
        self.out = out.getvalue()
        return code, calls

    def test_each_pack_is_built_then_checked_from_the_checkout(self):
        code, calls = self.run_packs()
        self.assertEqual(code, 0)
        drvs = [f"/nix/store/x-{s}.drv" for s in rebuild.packs(STORE)]
        realise = [c for c, _ in calls if c[:2] == ["nix-store", "--realise"]]
        self.assertEqual(realise, [["nix-store", "--realise", *drvs],
                                   ["nix-store", "--realise", "--check", "--keep-going", "--keep-failed", *drvs]])
        self.assertEqual({cwd for _, cwd in calls}, {self.tool.ROOT})

    def test_one_pack_alone_is_built_and_an_unknown_one_refused(self):
        code, calls = self.run_packs(args=["--pack", "r-test"])
        self.assertEqual(code, 0)
        realise = [c for c, _ in calls if c[:2] == ["nix-store", "--realise"]]
        self.assertEqual(realise[0], ["nix-store", "--realise", "/nix/store/x-r-test.drv"])
        code, calls = self.run_packs(args=["--pack", "no-such"])
        self.assertEqual(code, 1)
        self.assertIn("no NONOS-TOOLS pack no-such", self.out)
        self.assertFalse([c for c, _ in calls if c[:2] == ["nix-store", "--realise"]])
        with self.assertRaises(SystemExit), contextlib.redirect_stderr(io.StringIO()):
            self.tool.main(["--pack", "r-test"])

    def test_each_build_prints_its_step_and_the_whole_its_budget(self):
        self.run_packs()
        steps = re.findall(r"^\[STEP\] (packs \w+ build) wall=", self.out, re.M)
        self.assertEqual(steps, ["packs first build", "packs second build"])
        self.assertRegex(self.out, r"\[BUDGET\] wall=[0-9.]+s peak=[0-9.]+GiB disk=[0-9.]+GB\n$")
        runs, budgets = table.parse(self.out)
        self.assertEqual([(t, len(b)) for t, b in runs], [("packs", 2)])
        self.assertEqual(len(budgets), 1)

    def test_a_pack_with_other_bytes_fails(self):
        err = "error: output '/nix/store/o-r-test' differs from '/nix/store/o-r-test.check'\n"
        with mock.patch.object(self.tool.rebuild, "named", return_value=["share/r-test.pack: differs"]):
            self.assertEqual(self.run_packs(err, 1)[0], 1)
        self.assertEqual(self.run_packs("error: build failed\n", 1)[0], 1)


if __name__ == "__main__":
    unittest.main()
