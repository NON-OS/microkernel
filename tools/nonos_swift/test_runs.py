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
"""requires.py and runs.py: lit expressions are read with the features the
build holds, and a RUN line is either part of the compile, link and run of
one case or the reason the test is a skip."""

import unittest

from nonos_swift import requires, runs
from nonos_swift.fake_tree import FRONTEND, RUN_SIMPLE


class Requires(unittest.TestCase):
    def test_expressions(self):
        self.assertTrue(requires.value("OS=macosx || OS=linux-gnu"))
        self.assertFalse(requires.value("OS=macosx"))
        self.assertTrue(requires.value("!(VENDOR=apple && CPU=x86_64)"))
        self.assertFalse(requires.value("OS=linux-gnu && CPU=aarch64"))
        for bad in ("OS=linux-gnu &&", "(CPU=x86_64", "a b", "&& a"):
            with self.assertRaises(ValueError):
                requires.value(bad)

    def test_lines(self):
        self.assertIsNone(requires.unmet(["// REQUIRES: executable_test, OS=linux-gnu"]))
        self.assertEqual(requires.unmet(["// REQUIRES: OS=macosx"]),
                         "it requires OS=macosx, which the build does not meet")
        self.assertEqual(requires.unmet(["// UNSUPPORTED: CPU=x86_64"]), "it is unsupported on CPU=x86_64")
        self.assertEqual(requires.unmet(["// XFAIL: *"]), "it is xfail on *")
        self.assertIsNone(requires.unmet(["// UNSUPPORTED: OS=linux-gnu && CPU=aarch64"]))


class Runs(unittest.TestCase):
    def test_a_simple_run_and_a_frontend_compile(self):
        self.assertEqual(runs.plan(RUN_SIMPLE.splitlines()), [("-enable-experimental-feature", "Embedded")])
        self.assertEqual(runs.plan(FRONTEND.splitlines()),
                         [("-enable-experimental-feature", "Extern", "-enable-experimental-feature", "Embedded")])

    def test_each_simple_run_is_a_build(self):
        line = "// RUN: %target-run-simple-swift(-enable-experimental-feature Embedded{}) | %FileCheck %s"
        got = runs.plan([line.format(""), line.format(" -O"), line.format(" -Osize -g")])
        self.assertEqual(got, [("-enable-experimental-feature", "Embedded"),
                               ("-enable-experimental-feature", "Embedded", "-O"),
                               ("-enable-experimental-feature", "Embedded", "-Osize", "-g")])

    def test_driver_flags_are_frontend_flags(self):
        line = ("// RUN: %target-run-simple-swift(-enable-experimental-feature Embedded -parse-as-library "
                "-runtime-compatibility-version none -wmo -Xfrontend -disable-objc-interop) | %FileCheck %s")
        self.assertEqual(runs.plan([line]), [("-enable-experimental-feature", "Embedded", "-parse-as-library",
                                              "-runtime-compatibility-version", "none", "-disable-objc-interop")])

    def test_a_continued_build_line(self):
        lines = ["// RUN: %target-build-swift -enable-experimental-feature Embedded \\",
                 "// RUN:   -O %s -o %t/a.out", "// RUN: %target-run %t/a.out | %FileCheck %s"]
        self.assertEqual(runs.plan(lines), [("-enable-experimental-feature", "Embedded", "-O")])

    def test_skips(self):
        cases = {
            "// RUN: %target-run-simple-swift(-wmo) | %FileCheck %s": "its compile is not of Embedded Swift",
            "// RUN: %target-run-simple-swift(-enable-experimental-feature Embedded -lto=llvm-full) | %FileCheck %s":
                "a flag the build does not take: -lto=llvm-full",
            "// RUN: %target-run %t/a.out | %FileCheck %s --check-prefix=X": "a RUN line the build does not take: %target-run",
            "// RUN: split-file %s %t": "a RUN line the build does not take: split-file",
            "// RUN: %target-swift-frontend %s -enable-experimental-feature Embedded -c -o %t/x.ll":
                "a frontend RUN line with an output the build does not take",
        }
        for line, why in cases.items():
            with self.subTest(line=line), self.assertRaises(runs.Skip) as e:
                runs.plan([line, "// RUN: %target-run %t/a.out | %FileCheck %s"])
            self.assertEqual(str(e.exception), why)

    def test_a_link_of_more_and_no_run(self):
        link = "// RUN: %target-clang %t/main.o -o %t/a.out -lfoo"
        with self.assertRaises(runs.Skip):
            runs.plan(FRONTEND.replace("// RUN: %target-clang %t/main.o", "// RUN: %target-clang -lfoo %t/main.o")
                      .splitlines())
        with self.assertRaises(runs.Skip):
            runs.plan([link])
        with self.assertRaises(runs.Skip) as e:
            runs.plan(FRONTEND.splitlines()[:-1])
        self.assertEqual(str(e.exception), "no compile of the test with a run of its program")
        with self.assertRaises(runs.Skip):
            runs.plan(["// RUN: %target-build-swift -enable-experimental-feature Embedded %s -o %t/a.out \\"])


if __name__ == "__main__":
    unittest.main()
