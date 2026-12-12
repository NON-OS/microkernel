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
"""wrap.py and text.py: a case module is the source of its test with the
module named after the case and the flags of all.T as its OPTIONS_GHC,
a header placed after the leading comments and pragmas; Cases.hs lists
the cases in order; the expected output of 64-bit words is preferred, and
a source that asks for what one case cannot give is a skip."""

import os
import tempfile
import unittest

from nonos_haskell import text, wrap
from nonos_haskell.fake_tree import tree


class Wrap(unittest.TestCase):
    def test_module_main_is_renamed(self):
        got = wrap.wrapped("-- x\nmodule Main (main) where\nmain = pure ()\n", "a/b-c.hs", "-O")
        self.assertEqual(got, "{-# OPTIONS_GHC -O #-}\n-- x\nmodule Case_a_b_c (main) where\nmain = pure ()\n")

    def test_a_header_goes_after_comments_and_pragmas(self):
        src = "{-# LANGUAGE CPP #-}\n{- a {- b -} -}\n-- c\nimport Data.List\nmain = pure ()\n"
        got = wrap.wrapped(src, "d/x.hs", "")
        self.assertEqual(got, "{-# LANGUAGE CPP #-}\n{- a {- b -} -}\n-- c\n"
                              "module Case_d_x (main) where\nimport Data.List\nmain = pure ()\n")

    def test_an_operator_is_not_a_comment(self):
        self.assertEqual(wrap.header_at("-->> 1\n"), 0)
        self.assertEqual(wrap.header_at("--- c\nx"), 6)

    def test_write_gives_every_run_and_the_list(self):
        with tempfile.TemporaryDirectory() as d:
            t = tree(os.path.join(d, "t"))
            out = os.path.join(d, "out")
            names = wrap.write(t, out)
            self.assertEqual(len(names), 5)
            mods = sorted(f for f in os.listdir(out) if f.startswith("Case_"))
            self.assertEqual(len(mods), 5)
            with open(os.path.join(out, "Cases.hs"), encoding="utf-8") as f:
                cases = f.read()
            self.assertIn("import qualified Case_numeric_should_run_arith001\n", cases)
            self.assertLess(cases.index("arith001.main"), cases.index("cg001.main"))
            with open(os.path.join(out, "Case_array_should_run_arr001.hs"), encoding="utf-8") as f:
                self.assertTrue(f.read().startswith("{-# OPTIONS_GHC -O2 #-}\n{-# LANGUAGE CPP #-}"))


class Text(unittest.TestCase):
    def setUp(self):
        self.dir = tempfile.TemporaryDirectory()
        self.tree = tree(self.dir.name)
        self.here = os.path.join(self.tree, "testsuite/tests/numeric/should_run")

    def tearDown(self):
        self.dir.cleanup()

    def source(self, name, body, out="x\n"):
        path = os.path.join(self.here, name + ".hs")
        with open(path, "w") as f:
            f.write(body)
        with open(path[:-3] + ".stdout", "w") as f:
            f.write(out)
        return path

    def test_the_64_bit_output_is_preferred(self):
        self.assertTrue(text.stdout_of(os.path.join(self.here, "arith002.hs")).endswith(".stdout-ws-64"))
        self.assertTrue(text.stdout_of(os.path.join(self.here, "arith001.hs")).endswith(".stdout"))

    def test_what_one_case_cannot_give_is_a_skip(self):
        for body, why in (("main = getLine >>= putStrLn\n", "standard input"),
                          ("foreign import ccall \"wrapper\" mk :: IO ()\n", "C callback"),
                          ("import System.Process\n", "another process"),
                          ("import GHC.Stats\n", "counters"),
                          ("import qualified Data.ByteString as B\n", "does not build"),
                          ("module Other where\n", "not Main")):
            self.assertIn(why, text.why_not(self.source("t", body)), body)

    def test_a_case_with_output_on_its_error_is_a_skip(self):
        path = self.source("e", "main = pure ()\n")
        with open(path[:-3] + ".stderr", "w") as f:
            f.write("oops\n")
        self.assertIn("standard error", text.why_not(path))
        self.assertIsNone(text.why_not(self.source("ok", "main = pure ()\n")))


if __name__ == "__main__":
    unittest.main()
