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
"""A small tree of the GHC release for the tests of select.py, wrap.py and
pack.py: the four directories of select.DIRS, each with an all.T, and the
files of FILES."""

import os

from nonos_haskell import select

ALL = {
    "numeric/should_run": (
        "test('arith001', normal, compile_and_run, [''])\n"
        "test('arith002', [when(fast(), skip), js_broken(1)], compile_and_run, ['-O'])\n"
        "test('exits', exit_code(1), compile_and_run, [''])\n"
        "test('args', normal, compile_and_run, [''])\n"
        "test('nostdout', normal, compile_and_run, [''])\n"
        "test('cmd', normal, compile_and_run, ['-package ghc'])\n"),
    "array/should_run": "test('arr001', omit_ghci, compile_and_run, ['-O2'])\n",
    "concurrent/should_run": (
        "test('conc001', only_threaded_ways, compile_and_run, [''])\n"
        "test('multi',\n     normal, compile_and_run, [''])\n"
        "test('ghcion', normal, ghci_script, ['x.script'])\n"),
    "codeGen/should_run": (
        "test('cg001', normal, compile_and_run, [''])\n"
        "test('cgmod', normal, compile_and_run, [''])\n"),
}
FILES = {
    "numeric/should_run/arith001.hs": "main :: IO ()\nmain = print (1 + 2 :: Int)\n",
    "numeric/should_run/arith001.stdout": "3\n",
    "numeric/should_run/arith002.hs": "-- the sum\nmodule Main where\nmain = print 4\n",
    "numeric/should_run/arith002.stdout": "4\n",
    "numeric/should_run/arith002.stdout-ws-64": "4 on 64\n",
    "numeric/should_run/exits.hs": "main = error \"x\"\n",
    "numeric/should_run/exits.stdout": "",
    "numeric/should_run/args.hs": "import System.Environment\nmain = getArgs >>= print\n",
    "numeric/should_run/args.stdout": "[]\n",
    "numeric/should_run/nostdout.hs": "main = pure ()\n",
    "array/should_run/arr001.hs": "{-# LANGUAGE CPP #-}\n{- a\n {- nested -} -}\nimport Data.Array\nmain = print (listArray (0, 1) \"ab\" :: Array Int Char)\n",
    "array/should_run/arr001.stdout": "array (0,1) [(0,'a'),(1,'b')]\n",
    "concurrent/should_run/conc001.hs": "import Control.Concurrent\nmain = forkIO (pure ()) >> putStrLn \"ok\"\n",
    "concurrent/should_run/conc001.stdout": "ok\n",
    "codeGen/should_run/cg001.hs": "module Main (main) where\nmain = putStrLn \"cg\"\n",
    "codeGen/should_run/cg001.stdout": "cg\n",
    "codeGen/should_run/cg001.stderr": "",
    "codeGen/should_run/cgmod.hs": "import Helper\nmain = helper\n",
    "codeGen/should_run/cgmod.stdout": "h\n",
    "codeGen/should_run/Helper.hs": "module Helper where\nhelper = putStrLn \"h\"\n",
}


def tree(root):
    """Lay the tree out under ROOT; returns ROOT."""
    tests = os.path.join(root, "testsuite", "tests")
    for d in select.DIRS:
        os.makedirs(os.path.join(tests, d), exist_ok=True)
        with open(os.path.join(tests, d, "all.T"), "w", encoding="utf-8") as f:
            f.write(ALL[d])
    for name, text in FILES.items():
        with open(os.path.join(tests, name), "w", encoding="utf-8") as f:
            f.write(text)
    return root
