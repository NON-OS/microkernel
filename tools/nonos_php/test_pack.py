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
"""The files php-test carries and their pack: the INI section is passed as
php -d passes it, NAME.case holds its sections in order, a case line the
list does not know refuses it, a list that is not the one select.py makes
of the tree refuses the set, the helpers of the test directories are
carried and no .phpt, and the pack is in the format of the reader of the
runner (unpack.h of userland/nonos_ruby/suite, checked by
userland/nonos_php/suite/check.sh)."""

import io
import os
import struct
import tempfile
import unittest
from contextlib import redirect_stderr, redirect_stdout

from nonos_php import carry, pack
from nonos_ruby.pack import MAGIC

A = b"--TEST--\na\n--INI--\nprecision = 14\nx=1\r\nx=.5\n--SKIPIF--\n<?php\n--FILE--\n<?php echo 1;\n" \
    b"--CLEAN--\n<?php\n--EXPECTF--\n%d\n"


class Carry(unittest.TestCase):
    def setUp(self):
        self.d = tempfile.TemporaryDirectory()
        self.t = os.path.join(self.d.name, "tree")
        for name, data in (("Zend/tests/a.phpt", A), ("Zend/tests/b.phpt", A.replace(b"echo", b"sleep(1);")),
                           ("Zend/tests/a.inc", b"<?php\n"), ("ext/standard/tests/strings/d.txt", b"d")):
            path = os.path.join(self.t, name)
            os.makedirs(os.path.dirname(path), exist_ok=True)
            with open(path, "wb") as f:
                f.write(data)
        self.s = self.d.name
        self.write(carry.written(self.t))

    def tearDown(self):
        self.d.cleanup()

    def write(self, text):
        with open(os.path.join(self.s, "cases.txt"), "w") as f:
            f.write(text)

    def test_ini_as_php_d_passes_it(self):
        self.assertEqual(carry.ini(b"a = 1\nb='x'\n\nc=\nd=.5\rd=;x\ne"), b"a=1\nb='x'\nc=\nd=\";x\"\n")

    def test_the_case_holds_its_sections_in_order(self):
        self.assertEqual(carry.case(A), b"INI 20\nprecision=14\nx=\".5\"\n\nSKIPIF 6\n<?php\n\n"
                         b"FILE 14\n<?php echo 1;\n\nCLEAN 6\n<?php\n\nRE 3\n\\d+\n")

    def test_the_list_and_the_carried_files(self):
        self.assertEqual(carry.written(self.t), "# Made by python3 -m nonos_php.pack --cases "
                         "(tools/nonos_php/select.py).\nrun Zend/tests/a\nskip Zend/tests/b needs a timer or waits\n")
        files = dict(carry.carried(self.t, self.s))
        self.assertEqual(sorted(files), ["Zend/tests/a.case", "Zend/tests/a.inc", "cases.txt",
                                         "ext/standard/tests/strings/d.txt"])
        self.assertEqual(files["Zend/tests/a.case"], carry.case(A))

    def test_another_list_refuses_the_set(self):
        for text in ("run Zend/tests/a\n", carry.written(self.t) + "run Zend/tests/b\n"):
            self.write(text)
            with self.assertRaisesRegex(carry.Refused, "not the list"):
                carry.carried(self.t, self.s)

    def test_a_line_the_list_does_not_know_refuses_it(self):
        for line in ("walk a", "run a b", "skip a"):
            self.write(line + "\n")
            with self.assertRaises(carry.Refused, msg=line):
                carry.listed(os.path.join(self.s, "cases.txt"))

    def test_the_pack_holds_each_file(self):
        files = [("a/b", b"xy"), ("c", b"")]
        want = MAGIC + struct.pack("<I", 3) + b"a/b" + struct.pack("<I", 2) + b"xy" \
            + struct.pack("<I", 1) + b"c" + struct.pack("<I", 0) + struct.pack("<I", 0)
        self.assertEqual(pack.pack(files), want)
        for name in ("../x", "/x", "a//b"):
            with self.assertRaises(carry.Refused, msg=name):
                pack.pack([(name, b"")])

    def test_the_command_packs_lays_and_lists(self):
        out = os.path.join(self.d.name, "out")
        with redirect_stdout(io.StringIO()):
            self.assertEqual(pack.main([out + ".pack", "--tree", self.t, "--suite", self.s]), 0)
            self.assertEqual(pack.main([out, "--tree", self.t, "--suite", self.s, "--lay"]), 0)
            self.assertEqual(pack.main([out + ".txt", "--tree", self.t, "--suite", self.s, "--cases"]), 0)
        with open(out + ".pack", "rb") as f:
            self.assertEqual(f.read(), pack.pack(carry.carried(self.t, self.s)))
        with open(os.path.join(out, "Zend/tests/a.case"), "rb") as f:
            self.assertEqual(f.read(), carry.case(A))
        with open(out + ".txt") as f:
            self.assertEqual(f.read(), carry.written(self.t))
        self.write("run Zend/tests/b\n")
        with redirect_stdout(io.StringIO()), redirect_stderr(io.StringIO()) as err:
            self.assertEqual(pack.main([out + ".pack", "--tree", self.t, "--suite", self.s]), 1)
        self.assertIn("not the list", err.getvalue())


if __name__ == "__main__":
    unittest.main()
