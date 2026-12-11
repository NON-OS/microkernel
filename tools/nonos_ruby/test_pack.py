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
"""The files ruby-test carries and their pack: the case list of the suite
reads, only the listed test files and every helper beside them are
carried, RubyGems, Bundler and all but the Ruby files of the library are
left out, a listed file the tree lacks refuses the set, the pack holds
each file in the format the runner reads, and a name the runner would not
write is refused. That the runner refuses a broken pack is checked on its
own reader, suite/unpack.h, by suite/check.sh."""

import os
import struct
import tempfile
import unittest

from nonos_ruby import carry, pack

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
SUITE = os.path.join(ROOT, "userland/nonos_ruby/suite")


def tree(base, files):
    for name in files:
        path = os.path.join(base, name)
        os.makedirs(os.path.dirname(path), exist_ok=True)
        with open(path, "w") as f:
            f.write(f"# {name}\n")


class Carry(unittest.TestCase):
    def setUp(self):
        self.d = tempfile.TemporaryDirectory()
        b = self.d.name
        tree(b, ["src/bootstraptest/test_a.rb", "src/bootstraptest/test_yjit.rb",
                 "src/test/ruby/test_x.rb", "src/test/ruby/test_y.rb", "src/test/ruby/allpairs.rb",
                 "src/test/ruby/enc/test_e.rb", "src/test/lib/jit_support.rb",
                 "src/tool/lib/test/unit.rb", "lib/set.rb", "lib/rubygems.rb", "lib/rubygems/x.rb",
                 "lib/bundler/y.rb", "lib/x86_64-linux-musl/rbconfig.rb", "lib/x86_64-linux-musl/libx.a",
                 "suite/driver.rb", "suite/runner.c"])
        with open(os.path.join(b, "suite/cases.txt"), "w") as f:
            f.write("# a comment\nbtest test_a.rb\nunit test_x.rb\n")

    def tearDown(self):
        self.d.cleanup()

    def names(self, lib=True):
        b = self.d.name
        files = carry.carried(f"{b}/src", f"{b}/suite", f"{b}/lib" if lib else None)
        return [n for n, _ in files]

    def test_only_the_listed_tests_and_their_helpers(self):
        self.assertEqual(self.names(), [
            "bootstraptest/test_a.rb", "lib/set.rb", "lib/x86_64-linux-musl/rbconfig.rb",
            "suite/cases.txt", "suite/driver.rb", "test/lib/jit_support.rb", "test/ruby/allpairs.rb",
            "test/ruby/enc/test_e.rb", "test/ruby/test_x.rb", "tool/lib/test/unit.rb"])

    def test_the_linux_reference_runs_on_the_library_of_its_ruby(self):
        self.assertFalse([n for n in self.names(lib=False) if n.startswith("lib/")])

    def test_a_listed_file_the_tree_lacks_refuses_the_set(self):
        with open(os.path.join(self.d.name, "suite/cases.txt"), "a") as f:
            f.write("unit test_z.rb\n")
        with self.assertRaisesRegex(carry.Refused, "test_z.rb"):
            self.names()

    def test_a_line_the_list_does_not_know_refuses_it(self):
        for line in ("run test_a.rb", "btest", "unit ../test_a.rb", "unit helper.rb"):
            with open(os.path.join(self.d.name, "suite/cases.txt"), "w") as f:
                f.write(line + "\n")
            with self.assertRaises(carry.Refused, msg=line):
                self.names()

    def test_the_pack_holds_each_file(self):
        b = self.d.name
        files = carry.carried(f"{b}/src", f"{b}/suite", f"{b}/lib")
        want = [pack.MAGIC]
        for name, path in files:
            with open(path, "rb") as f:
                data = f.read()
            want += [struct.pack("<I", len(name)), name.encode(), struct.pack("<I", len(data)), data]
        self.assertEqual(pack.pack(files), b"".join(want + [struct.pack("<I", 0)]))


class Pack(unittest.TestCase):
    def test_names_the_runner_would_not_write(self):
        for name in ("", "/etc/x", "a/../b", "a//b", "./a", "a/", "x" * 256):
            self.assertFalse(pack.safe(name), name)
        self.assertTrue(pack.safe("test/ruby/enc/test_e.rb"))

    def test_a_name_the_runner_would_not_write_is_not_packed(self):
        with tempfile.NamedTemporaryFile() as f:
            for name in ("a/../b", "/etc/x", "x" * 256):
                with self.assertRaises(carry.Refused, msg=name):
                    pack.pack([(name, f.name)])

    def test_the_case_list_of_the_suite_reads(self):
        names = carry.listed(os.path.join(SUITE, "cases.txt"))
        self.assertGreater(len(names["btest"]), 20)
        self.assertGreater(len(names["unit"]), 50)
        self.assertFalse([n for n in names["btest"] if "yjit" in n], "YJIT is not built")
        self.assertNotIn("test_process.rb", names["unit"])


if __name__ == "__main__":
    unittest.main()
