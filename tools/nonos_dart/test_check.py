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
"""check.py and pins.py: the pins hold every entry the build reads and no
other, the tree checked is the pinned one, and the pins file is of its
form. The committed pins are read the same way."""

import copy
import tempfile
import unittest
from unittest import mock

from nonos_dart import __main__ as cli, check, fake_tree, pins as pinlib

ZLIB, SSL = fake_tree.REVS["zlib"], fake_tree.REVS["ssl"]


class Problems(unittest.TestCase):
    def setUp(self):
        self.dir = tempfile.TemporaryDirectory()
        self.root = self.dir.name
        self.text, self.pins = fake_tree.make(self.root)

    def tearDown(self):
        self.dir.cleanup()

    def problems(self):
        return check.problems(self.pins, self.text, self.root)

    def test_the_exact_pins_pass(self):
        self.assertEqual(self.problems(), [])

    def test_an_entry_read_and_not_pinned_is_refused(self):
        del self.pins["sources"][SSL]
        self.assertEqual(self.problems(),
                         ["third_party/boringssl/src: read by the build (third_party/boringssl) and not pinned"])

    def test_a_pin_of_another_commit_is_refused(self):
        self.pins["sources"]["5" * 40] = self.pins["sources"].pop(ZLIB)
        self.assertRegex(self.problems()[0], r"^third_party/zlib: pinned at .*@5{40}, DEPS has .*@1{40}$")

    def test_a_pin_of_another_repository_is_refused(self):
        self.pins["sources"][ZLIB]["url"] = "https://example.org/zlib.git"
        self.assertRegex(self.problems()[0], "^third_party/zlib: pinned at https://example.org/zlib.git@")

    def test_a_cipd_entry_read_with_nothing_in_its_place_is_refused(self):
        self.pins["replaced"] = {}
        self.assertRegex(self.problems()[0], "^buildtools/linux-x64/clang: a cipd entry read by the build")

    def test_a_pin_the_build_does_not_read_is_refused(self):
        self.pins["sources"][fake_tree.REVS["http"]] = {"path": "third_party/pkg/http", "url": "u", "hash": "h"}
        self.assertEqual(self.problems(), ["third_party/pkg/http: pinned and not a git entry of DEPS the build reads"])

    def test_an_entry_of_another_host_needs_no_pin(self):
        self.pins["replaced"]["buildtools/mac-x64/clang"] = "not of this host"
        self.assertEqual(self.problems(), ["replaced buildtools/mac-x64/clang: not a cipd entry of DEPS the build reads"])

    def test_the_tree_must_be_the_pinned_one(self):
        other = "sha256-" + "B" * 43 + "="
        self.assertRegex(check.check_tree(self.pins, self.root, lambda _: other)[0], "the sdk pin is sha256-A")
        self.assertEqual(check.check_tree(self.pins, self.root, lambda _: fake_tree.HASH), [])

    def test_the_self_test(self):
        self.assertEqual(cli.self_test(), [])
        with mock.patch.object(check, "problems", return_value=[]):
            self.assertEqual(cli.self_test(), ["fake_tree with its boringssl pin left out is taken"])


class Form(unittest.TestCase):
    def bad(self, change):
        pins = copy.deepcopy(fake_tree.PINS)
        change(pins)
        return pinlib.form(pins)

    def test_the_fake_pins_are_of_the_form(self):
        self.assertEqual(self.bad(lambda p: None), [])

    def test_each_part_is_held(self):
        cases = {
            "release: a version": lambda p: p["release"].update(tag="3.14.2"),
            "sdk_zip: not the x64 Linux SDK": lambda p: p["sdk_zip"].update(url=p["sdk_zip"]["url"].replace("x64", "arm64")),
            "sdk_zip: no sha256": lambda p: p["sdk_zip"].update(sha256="0" * 63),
            ": not a commit": lambda p: p["sources"].update({"main": p["sources"].pop(ZLIB)}),
            ": no https repository": lambda p: p["sources"][ZLIB].update(url="git://x/zlib"),
            ": no tree hash": lambda p: p["sources"][ZLIB].update(hash=None),
            "sources: not one sdk": lambda p: p["sources"][ZLIB].update(path="."),
            "sources: one path pinned twice": lambda p: p["sources"][ZLIB].update(path="third_party/boringssl/src"),
            "release: the commit": lambda p: p["release"].update(commit=ZLIB),
            "replaced buildtools/linux-x64/clang: no reason": lambda p: p["replaced"].update(
                {"buildtools/linux-x64/clang": " "}),
        }
        for want, change in cases.items():
            self.assertTrue(any(want in b for b in self.bad(change)), want)


class Committed(unittest.TestCase):
    def test_the_committed_pins_are_of_the_form(self):
        pins = pinlib.load()
        self.assertEqual(pins["release"]["version"], "3.14.3")
        self.assertEqual(pinlib.by_path(pins)["."]["commit"], pins["release"]["commit"])
        for path in ("third_party/zlib", "third_party/boringssl/src", "third_party/icu", "third_party/perfetto/src",
                     "third_party/libcxx", "third_party/libcxxabi", "third_party/libc"):
            self.assertIn(path, pinlib.by_path(pins))


if __name__ == "__main__":
    unittest.main()
