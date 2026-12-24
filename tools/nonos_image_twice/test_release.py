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
"""nonos-image-twice --release: a release profile, or the flake outputs
--attr names, built from the checkout and then every derivation of it again,
with no image and no key; the sha256 of every file goes to a record. A
profile that is not a release is refused, and a shallow clone is named as
one so Nix does not look for history it lacks."""

import io
import json
import subprocess
import tempfile
import unittest
from pathlib import Path
from unittest import mock

from nonos_image_twice.test_command import load


class Release(unittest.TestCase):
    def setUp(self):
        self.tool = load()
        self.work = tempfile.TemporaryDirectory()
        self.addCleanup(self.work.cleanup)
        self.out = Path(self.work.name) / "out"
        (self.out / "kernel").mkdir(parents=True)
        (self.out / "kernel/nonos-kernel").write_bytes(b"elf")

    def run_release(self, argv, release=True, again=0, shallow=False):
        calls, checked = [], []

        def run(cmd, **kw):
            calls.append(list(cmd))
            done = lambda out: subprocess.CompletedProcess(cmd, 0, out, "")
            if cmd[:2] == ["git", "rev-parse"]:
                return done("true\n" if shallow else "false\n")
            if "eval" in cmd:
                return done(json.dumps(release))
            if "build" in cmd:
                return done(f"{self.out}\n")
            return done("")
        with mock.patch("subprocess.run", side_effect=run), \
                mock.patch.object(self.tool, "ROOT", Path(self.work.name)), \
                mock.patch.object(self.tool, "again", side_effect=lambda n, w: checked.append((n, w)) or again), \
                mock.patch.object(self.tool, "build", side_effect=AssertionError("no image is built")):
            code = self.tool.main(argv)
        return code, calls, checked

    def test_the_profile_is_built_then_each_derivation_again_from_the_checkout(self):
        code, calls, checked = self.run_release(["--release", "standard"])
        self.assertEqual(code, 0)
        self.assertIn([*self.tool.NIX, "build", "--no-link", "--print-out-paths", ".#standard"], calls)
        self.assertEqual(checked, [("standard", Path(self.work.name))])
        record = json.loads((Path(self.work.name) / "target/image-twice/release-standard.json").read_text())
        self.assertEqual(list(record["standard"][str(self.out)]), ["kernel/nonos-kernel"])

    def test_a_profile_that_is_no_release_is_refused(self):
        code, calls, checked = self.run_release(["--release", "city"], release=False)
        self.assertEqual(code, 1)
        self.assertEqual(checked, [])
        self.assertFalse([c for c in calls if "build" in c])

    def test_attrs_take_the_place_of_the_profile(self):
        code, _, checked = self.run_release(["--release", "standard", "--attr", "capsule-a", "--attr", "capsule-b"])
        self.assertEqual(code, 0)
        self.assertEqual([n for n, _ in checked], ["capsule-a", "capsule-b"])
        self.assertTrue((Path(self.work.name) / "target/image-twice/release-capsule-a-capsule-b.json").is_file())

    def test_an_output_built_other_bytes_fails(self):
        self.assertEqual(self.run_release(["--release", "standard"], again=1)[0], 1)

    def test_a_shallow_clone_is_named_as_one(self):
        _, calls, _ = self.run_release(["--release", "standard"], shallow=True)
        build = next(c for c in calls if "build" in c)
        self.assertEqual(build[-1], f"git+file://{self.work.name}?shallow=1#standard")

    def test_a_first_build_that_fails_names_the_error_and_checks_nothing(self):
        def run(cmd, **kw):
            if cmd[:2] == ["git", "rev-parse"]:
                return subprocess.CompletedProcess(cmd, 0, "false\n", "")
            if "build" in cmd:
                raise subprocess.CalledProcessError(1, cmd, "", "error: Cannot build 'x.drv'.\n  > fatal: unable to access\n")
            return subprocess.CompletedProcess(cmd, 0, "true", "")
        checked = []
        with mock.patch("subprocess.run", side_effect=run), \
                mock.patch.object(self.tool, "ROOT", Path(self.work.name)), \
                mock.patch.object(self.tool, "again", side_effect=lambda n, w: checked.append(n) or 0), \
                mock.patch("sys.stdout", new_callable=io.StringIO) as out:
            code = self.tool.main(["--release", "standard", "--attr", "standard.kernel"])
        self.assertEqual(code, 1)
        self.assertEqual(checked, [])
        self.assertIn("error: Cannot build 'x.drv'.", out.getvalue())
        self.assertIn("> fatal: unable to access", out.getvalue())

    def test_attr_without_release_is_refused(self):
        with self.assertRaises(SystemExit):
            self.tool.main(["--attr", "capsule-a"])


if __name__ == "__main__":
    unittest.main()
