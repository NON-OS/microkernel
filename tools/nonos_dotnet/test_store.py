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
"""store.py with the NAR hash and the evaluation given, and the command
line of agree."""

import contextlib
import copy
import io
import tempfile
import unittest

from nonos_dotnet import __main__ as cli, pins as pinlib, store
from nonos_dotnet.test_agree import tree

PINS = pinlib.load()


def pinned(path):
    return {p["path"]: p["nar_hash"] for p in PINS["store"].values()}[path]


class Store(unittest.TestCase):
    def test_a_path_of_its_nar_hash_is_held(self):
        with tempfile.TemporaryDirectory() as d:
            pin = dict(PINS["store"]["sdk"], path=d)
            self.assertEqual(store.problems("sdk", pin, lambda p: pin["nar_hash"]), [])

    def test_a_path_of_another_nar_hash_is_refused(self):
        with tempfile.TemporaryDirectory() as d:
            pin = dict(PINS["store"]["sdk"], path=d)
            other = "sha256-" + "A" * 43 + "="
            self.assertEqual(store.problems("sdk", pin, lambda p: other),
                             [f"store sdk: NAR hash {other}, pinned {pin['nar_hash']}"])

    def test_a_path_not_in_the_store_is_refused(self):
        pin = dict(PINS["store"]["musl"], path="/nix/store/" + "0" * 32 + "-absent")
        self.assertEqual(store.problems("musl", pin, pinned), [f"store musl: {pin['path']} is not in the store"])

    def test_held_names_no_path_it_refuses(self):
        pins = copy.deepcopy(PINS)
        with tempfile.TemporaryDirectory() as d:
            for p in pins["store"].values():
                p["path"] = d
            paths, bad = store.held(pins, realise=False, hasher=lambda p: PINS["store"]["sdk"]["nar_hash"])
        self.assertEqual(sorted(paths), ["sdk"])
        self.assertEqual(len(bad), 3)

    def test_verify_needs_the_store_path_of_each_attribute(self):
        quiet = io.StringIO()
        with contextlib.redirect_stdout(quiet):
            self.assertEqual(store.verify(PINS, lambda attr, locked: {
                p["attr"]: p["path"] for p in PINS["store"].values()}[attr]), [])
            bad = store.verify(PINS, lambda attr, locked: "/nix/store/" + "0" * 32 + "-other")
        self.assertEqual(len(bad), 4)

    def test_verify_reads_the_nixpkgs_of_flake_lock(self):
        self.assertRegex(store.nixpkgs()["narHash"], pinlib.SRI)


class Cli(unittest.TestCase):
    def agree(self, **kw):
        err = io.StringIO()
        with tempfile.TemporaryDirectory() as root, contextlib.redirect_stderr(err):
            tree(root, **kw)
            return cli.main(["agree", root]), err.getvalue()

    def test_agree_takes_the_packages_of_the_pins(self):
        self.assertEqual(self.agree(), (0, "nonos_dotnet agree: ok\n"))

    def test_agree_refuses_a_pack_of_another_release(self):
        code, err = self.agree(versions="0" * 40 + "\n10.0.12\n")
        self.assertEqual(code, 1)
        self.assertIn("the NativeAOT pack is of", err)

    def test_fetch_and_agree_need_out(self):
        with contextlib.redirect_stderr(io.StringIO()), self.assertRaises(SystemExit):
            cli.main(["agree"])

    def test_agree_of_a_missing_tree_is_refused(self):
        err = io.StringIO()
        with tempfile.TemporaryDirectory() as root, contextlib.redirect_stderr(err):
            self.assertEqual(cli.main(["agree", root + "/absent"]), 1)
        self.assertIn("nonos_dotnet: agree: ", err.getvalue())


if __name__ == "__main__":
    unittest.main()
