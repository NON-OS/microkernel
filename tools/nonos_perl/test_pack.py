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
"""The files perl-test carries and their pack: the case list reads, its run
lines are the files of test/records in order but the skipped ones, a line
it does not know or a case named twice refuses it, only the run cases and
carry.txt are carried, a file the build tree lacks refuses the set, and the
pack is in the format of the reader of the runner (unpack.h of
userland/nonos_ruby/suite, checked by userland/nonos_perl/suite/check.sh)."""

import os
import struct
import tempfile
import unittest

from nonos_perl import carry
from nonos_ruby import pack

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
PERL = os.path.join(ROOT, "userland/nonos_perl")


def tree(base, files):
    for name in files:
        path = os.path.join(base, name)
        os.makedirs(os.path.dirname(path), exist_ok=True)
        with open(path, "w") as f:
            f.write(f"# {name}\n")


class Carry(unittest.TestCase):
    def setUp(self):
        self.d = tempfile.TemporaryDirectory()
        self.b = self.d.name
        tree(self.b, ["t/op/a.t", "t/op/b.t", "t/re/c.t", "t/test.pl", "lib/strict.pm", "lib/big.pm"])
        self.write("cases.txt", "# a comment\nrun op/a.t\nskip op/b.t forks: no fork\nrun re/c.t\n")
        self.write("carry.txt", "# a comment\nt/test.pl\nlib/strict.pm\n")

    def tearDown(self):
        self.d.cleanup()

    def write(self, name, text):
        with open(os.path.join(self.b, name), "w") as f:
            f.write(text)

    def names(self):
        return [n for n, _ in carry.carried(self.b, self.b)]

    def test_the_run_cases_and_the_carried_files_alone(self):
        self.assertEqual(self.names(), ["cases.txt", "lib/strict.pm", "t/op/a.t", "t/re/c.t", "t/test.pl"])

    def test_the_lists_read_in_their_order(self):
        run, skip = carry.cases(os.path.join(self.b, "cases.txt"))
        self.assertEqual(run, ["op/a.t", "re/c.t"])
        self.assertEqual(skip, [("op/b.t", "forks: no fork")])

    def test_a_file_the_tree_lacks_refuses_the_set(self):
        for name, line in (("carry.txt", "lib/gone.pm\n"), ("cases.txt", "run op/gone.t\n")):
            with open(os.path.join(self.b, name)) as f:
                kept = f.read()
            self.write(name, kept + line)
            with self.assertRaisesRegex(carry.Refused, "gone", msg=line):
                self.names()
            self.write(name, kept)

    def test_a_line_the_lists_do_not_know_refuses_them(self):
        for line in ("walk op/a.t", "run op/a.t now", "run ../a.t", "run lib/a.t", "skip op/a.t",
                     "run op/a.t\nskip op/a.t twice", "run op/a.pl"):
            self.write("cases.txt", line + "\n")
            with self.assertRaises(carry.Refused, msg=line):
                self.names()
        self.write("cases.txt", "skip op/b.t no case runs\n")
        with self.assertRaisesRegex(carry.Refused, "no case to run"):
            self.names()
        self.write("cases.txt", "run op/a.t\n")
        for line in ("/etc/passwd", "../lib/strict.pm", "lib/a.pm lib/b.pm"):
            self.write("carry.txt", line + "\n")
            with self.assertRaises(carry.Refused, msg=line):
                self.names()

    def test_the_pack_holds_each_file(self):
        files = carry.carried(self.b, self.b)
        want = [pack.MAGIC]
        for name, path in files:
            with open(path, "rb") as f:
                data = f.read()
            want += [struct.pack("<I", len(name)), name.encode(), struct.pack("<I", len(data)), data]
        self.assertEqual(pack.pack(files), b"".join(want + [struct.pack("<I", 0)]))


class Suite(unittest.TestCase):
    def test_the_cases_are_the_recorded_files_but_the_skipped(self):
        recorded = []
        for part in ("op", "re", "uni"):
            with open(os.path.join(PERL, f"test/records/{part}.expected")) as f:
                recorded += [l.split()[1] for l in f if l.strip()]
        run, skip = carry.cases(os.path.join(PERL, "suite/cases.txt"))
        skipped = {n for n, _ in skip}
        self.assertEqual(run, [n for n in recorded if n not in skipped])
        self.assertEqual(sorted(skipped & set(recorded)), [f"re/uniprops{i:02}.t" for i in range(1, 11)])
        self.assertTrue(all(why for _, why in skip))

    def test_carry_names_no_case_and_no_table_of_the_skipped(self):
        with open(os.path.join(PERL, "suite/carry.txt")) as f:
            names = [l.strip() for l in f if l.strip() and not l.startswith("#")]
        self.assertFalse([n for n in names if carry.CASE.fullmatch(n[2:])])
        self.assertNotIn("lib/unicore/TestProp.pl", names)
        self.assertIn("lib/Config.pm", names)
        self.assertEqual(names, sorted(set(names)))


if __name__ == "__main__":
    unittest.main()
