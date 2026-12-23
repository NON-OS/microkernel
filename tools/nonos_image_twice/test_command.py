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
"""The make line nonos-image-twice runs: the plain build, and the same build
inside a network namespace of its own when --no-network asks for it."""

import importlib.machinery
import importlib.util
import json
import subprocess
import unittest
from pathlib import Path
from unittest import mock

TOOL = Path(__file__).resolve().parent.parent / "nonos-image-twice"


def load():
    loader = importlib.machinery.SourceFileLoader("image_twice", str(TOOL))
    spec = importlib.util.spec_from_loader("image_twice", loader)
    module = importlib.util.module_from_spec(spec)
    loader.exec_module(module)
    return module


class CommandTests(unittest.TestCase):
    def setUp(self):
        self.tool = load()

    def test_the_plain_build_is_make_alone(self):
        self.assertEqual(self.tool.command("city"), ["make", "dev-image", "PROFILE=city"])

    def test_root_builds_in_a_network_namespace(self):
        with mock.patch("os.geteuid", return_value=0):
            self.assertEqual(self.tool.command("city", True)[:2], ["unshare", "-n"])

    def test_a_user_gets_a_user_namespace_too(self):
        with mock.patch("os.geteuid", return_value=1000):
            self.assertEqual(self.tool.command("city", True), ["unshare", "-rn", "make", "dev-image", "PROFILE=city"])

    def steps(self, argv, again=0, same=0):
        """main with every build stood in: the steps it took in order, and its exit."""
        seen = []
        build = lambda *a: seen.append(("build",) + a) or Path("/nonexistent")
        with mock.patch.object(self.tool, "build", side_effect=build), \
                mock.patch("shutil.copyfile", return_value=Path("/nonexistent")), \
                mock.patch.object(self.tool, "key_hashes", return_value={}), \
                mock.patch.object(self.tool, "again", side_effect=lambda n: seen.append(("again", n)) or again), \
                mock.patch.object(self.tool, "compare", side_effect=lambda *a: seen.append(("compare",)) or same):
            code = self.tool.main(argv)
        return seen, code

    def test_the_flag_reaches_each_build(self):
        seen, _ = self.steps(["--no-network"])
        self.assertEqual([s for s in seen if s[0] == "build"], [("build", "city", True), ("build", "city", True)])

    def test_every_derivation_is_built_again_between_the_two_seals(self):
        seen, code = self.steps(["--profile", "standard"])
        self.assertEqual(seen, [("build", "standard", False), ("again", "standard-dev"),
                                ("build", "standard", False), ("compare",)])
        self.assertEqual(code, 0)

    def test_a_derivation_that_differs_fails_even_when_the_images_match(self):
        self.assertEqual(self.steps([], again=1, same=0)[1], 1)
        self.assertEqual(self.steps([], again=0, same=1)[1], 1)

    def test_the_image_of_a_profile_is_read_where_its_twin_is_sealed(self):
        self.assertEqual(self.tool.attr("dev"), "dev")
        self.assertEqual(self.tool.attr("city"), "city-dev")
        with mock.patch("subprocess.run"):
            self.assertEqual(self.tool.build("dev"), self.tool.TREE / "target/release/dev/nonos.img")
            self.assertEqual(self.tool.build("city"), self.tool.TREE / "target/release/city-dev/nonos.img")



class Fake:
    """subprocess.run for again(): a two-derivation image, a store that built
    both, and a second build whose stderr and exit are given."""
    SHOW = {"version": 4, "derivations": {
        "aa-img.drv": {"name": "img", "outputs": {"out": {"path": "bb-img"}},
                       "inputs": {"drvs": {"cc-kernel.drv": {"outputs": ["out"]}}}},
        "cc-kernel.drv": {"name": "kernel", "outputs": {"out": {"path": "dd-kernel"}}, "inputs": {"drvs": {}}}}}

    def __init__(self, stderr="", code=0, local=None, path_info="json"):
        self.stderr, self.code, self.calls = stderr, code, []
        self.local = {"/nix/store/bb-img": {"signatures": []}, "/nix/store/dd-kernel": {"signatures": []}} \
            if local is None else local
        self.path_info = path_info

    def __call__(self, cmd, **kw):
        self.calls.append(cmd)
        done = lambda out="", err="", code=0: subprocess.CompletedProcess(cmd, code, out, err)
        if "derivation" in cmd:
            return done(json.dumps(self.SHOW))
        if "eval" in cmd:
            return done("/nix/store/aa-img.drv\n")
        if "path-info" in cmd:
            asked = [c for c in cmd if c.startswith("/nix/store/")]
            if self.path_info != "json":
                return done("", "cannot reach the cache", 1)
            return done(json.dumps({a: self.local.get(a) for a in asked}))
        if "--check" in cmd:
            return done(None, self.stderr, self.code)
        return done()


class AgainTests(unittest.TestCase):
    def setUp(self):
        self.tool = load()

    def again(self, fake):
        with mock.patch("subprocess.run", side_effect=fake):
            return self.tool.again("city-dev")

    def test_each_derivation_built_here_is_checked_in_one_nix_call(self):
        fake = Fake()
        self.assertEqual(self.again(fake), 0)
        check = [c for c in fake.calls if "--check" in c]
        self.assertEqual(check, [["nix-store", "--realise", "--check", "--keep-going", "--keep-failed",
                                  "/nix/store/aa-img.drv", "/nix/store/cc-kernel.drv"]])
        self.assertFalse([c for c in fake.calls if c[:2] == ["nix-store", "--realise"] and "--check" not in c])
        self.assertIn(".#city-dev", [x for c in fake.calls for x in c])

    def test_an_output_with_other_bytes_fails_and_a_failed_build_fails(self):
        err = "error: ... output '/nix/store/dd-kernel' differs from '/nix/store/dd-kernel.check'\n"
        with mock.patch.object(self.tool.rebuild, "named", return_value=["nonos-kernel: differs"]):
            self.assertEqual(self.again(Fake(err, 1)), 1)
        self.assertEqual(self.again(Fake("error: build failed\n", 1)), 1)

    def test_what_this_store_lacks_is_built_once_before_the_check(self):
        fake = Fake(local={"/nix/store/bb-img": {"signatures": []}})
        self.assertEqual(self.again(fake), 0)
        first = [c for c in fake.calls if c[:2] == ["nix-store", "--realise"] and "--check" not in c]
        self.assertEqual(first, [["nix-store", "--realise", "/nix/store/cc-kernel.drv"]])
        self.assertLess(fake.calls.index(first[0]), next(i for i, c in enumerate(fake.calls) if "--check" in c))

    def test_an_image_with_nothing_to_build_again_fails(self):
        fake = Fake(local={"/nix/store/bb-img": {"signatures": ["cache.nixos.org-1:x"]},
                           "/nix/store/dd-kernel": {"signatures": ["cache.nixos.org-1:x"]}})
        self.assertEqual(self.again(fake), 1)
        self.assertFalse([c for c in fake.calls if "--check" in c])

    def test_empty_and_missing_images_compare_as_nothing(self):
        import tempfile
        with tempfile.TemporaryDirectory() as d:
            a, b = Path(d) / "a.img", Path(d) / "b.img"
            a.write_bytes(b"")
            b.write_bytes(b"")
            self.assertEqual(self.tool.compare(a, b), 1)
            self.assertEqual(self.tool.compare(a, Path(d) / "gone.img"), 1)
            a.write_bytes(b"x")
            b.write_bytes(b"x")
            self.assertEqual(self.tool.compare(a, b), 0)
            b.write_bytes(b"y")
            self.assertEqual(self.tool.compare(a, b), 1)

    def test_a_store_that_cannot_answer_stops_with_its_words(self):
        with self.assertRaises(SystemExit) as e:
            self.again(Fake(path_info="down"))
        self.assertIn("cannot reach the cache", str(e.exception))


if __name__ == "__main__":
    unittest.main()
