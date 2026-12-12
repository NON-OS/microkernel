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
"""A test is left out for the first rule it meets, with that reason, and
runs otherwise; the extensions the selection counts as built are those of
userland/nonos_php/configure.args and the core ones; the case list in the
tree is the one select.py makes of the pinned release, by its counts."""

import os
import tempfile
import unittest

from nonos_php import carry, select

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
PHP = os.path.join(ROOT, "userland/nonos_php")
CORE = {"core", "date", "hash", "json", "pcre", "random", "reflection", "spl", "standard"}


def phpt(code, extra=b"", expect=b"--EXPECT--\nok\n"):
    return b"--TEST--\nt\n" + extra + b"--FILE--\n<?php " + code + b"\n" + expect


class Reason(unittest.TestCase):
    def setUp(self):
        self.d = tempfile.TemporaryDirectory()

    def tearDown(self):
        self.d.cleanup()

    def why(self, data):
        path = os.path.join(self.d.name, "t.phpt")
        with open(path, "wb") as f:
            f.write(data)
        return select.reason(path)

    def test_a_plain_test_runs(self):
        self.assertIsNone(self.why(phpt(b"echo 'ok';", b"--INI--\nprecision=14\n--EXTENSIONS--\nmbstring\n")))

    def test_each_rule_and_its_reason(self):
        for code, why in ((b"shell_exec('ls');", "starts another process"),
                          (b"echo PHP_BINARY;", "starts another process"),
                          (b"fsockopen('h', 1);", "uses the network"),
                          (b"file('http://h/');", "uses the network"),
                          (b"sleep(1);", "needs a timer or waits"),
                          (b"include '../x.inc';", "reads a file outside its directory"),
                          (b"require 'arginfo_zpp_mismatch.inc';",
                           "calls every function, chroot and proc_nice among them")):
            self.assertEqual(self.why(phpt(code)), why, code)

    def test_the_skipif_and_clean_count_too(self):
        self.assertEqual(self.why(phpt(b"", b"--SKIPIF--\n<?php exec('x');\n")), "starts another process")
        self.assertEqual(self.why(phpt(b"", expect=b"--CLEAN--\n<?php sleep(1);\n--EXPECT--\n")),
                         "needs a timer or waits")

    def test_sections_extensions_ini_and_signals(self):
        self.assertEqual(self.why(phpt(b"", b"--STDIN--\nx\n")), "section STDIN")
        self.assertEqual(self.why(b"--TEST--\nt\n--EXPECT--\n"), "no FILE section")
        self.assertEqual(self.why(phpt(b"", b"--EXTENSIONS--\nzend_test\n")), "needs the extension zend_test")
        self.assertEqual(self.why(phpt(b"", b"--INI--\nx={PWD}\n")), "an INI value the runner does not fill in")
        self.assertEqual(self.why(phpt(b"", b"--INI--\ndisplay_errors = stderr\n")), "errors on the standard error")
        self.assertEqual(self.why(phpt(b"", expect=b"--EXPECTF--\nTermsig=9\n")), "ends its process with a signal")
        self.assertRegex(self.why(b"<?php\n"), "^not run by run-tests as a plain test")

    def test_chosen_walks_the_directories_in_order(self):
        for name, data in (("Zend/tests/b.phpt", phpt(b"")), ("Zend/tests/a/c.phpt", phpt(b"sleep(1);")),
                           ("Zend/tests/a.phpt", phpt(b"")), ("ext/standard/tests/file/d.phpt", phpt(b""))):
            path = os.path.join(self.d.name, name)
            os.makedirs(os.path.dirname(path), exist_ok=True)
            with open(path, "wb") as f:
                f.write(data)
        self.assertEqual(select.chosen(self.d.name),
                         (["Zend/tests/a", "Zend/tests/b"], [("Zend/tests/a/c", "needs a timer or waits")]))


class Built(unittest.TestCase):
    def test_built_is_the_configured_extensions(self):
        with open(os.path.join(PHP, "configure.args")) as f:
            args = [l.strip() for l in f if l.startswith("--enable-") or l.startswith("--with-")]
        exts = {a.split("-", 3)[3].split("=")[0] for a in args} - {"cli", "embed", "static"}
        self.assertEqual(exts, {"ctype", "filter", "mbstring", "tokenizer", "zlib"})
        self.assertEqual(select.BUILT, CORE | exts)


class Cases(unittest.TestCase):
    def test_the_case_list_of_the_pinned_release(self):
        run, skip = carry.listed(os.path.join(PHP, "suite/cases.txt"))
        self.assertEqual((len(run), len(skip)), (6936, 184))
        self.assertEqual(run, sorted(run))
        self.assertTrue(all(n.startswith(select.DIRS) for n in run + [n for n, _ in skip]))
        self.assertEqual(len(set(run) | {n for n, _ in skip}), 7120)


if __name__ == "__main__":
    unittest.main()
