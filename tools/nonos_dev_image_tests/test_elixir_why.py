# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""The formatter of elixir-test (userland/nonos_elixir/suite/formatter.ex)
records what ExUnit says of each failing test, the assertion, its values
and where, on WHY lines beside the FAIL record, so a failure on NONOS reads
from the serial log alone; a passing test records nothing. Run by the
Elixir of the build machine, when it has one."""

import os
import shutil
import subprocess
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent.parent
SUITE = ROOT / "userland/nonos_elixir/suite"

SCRIPT = r'''
Code.require_file("records.ex")
Code.require_file("formatter.ex")
ExUnit.start(autorun: false, formatters: [ElixirTest.Formatter], seed: 0)
ElixirTest.Formatter.clear()
defmodule T do
  use ExUnit.Case
  test "reads one" do
    assert String.duplicate("x", 2) == "y"
  end
  test "fine", do: assert(1 == 1)
end
%{failures: f} = ExUnit.run()
IO.puts("failures #{f} #{inspect(ElixirTest.Formatter.failed())}")
'''


@unittest.skipUnless(shutil.which("elixir"), "no Elixir on this machine")
class ElixirWhy(unittest.TestCase):
    def test_a_failure_is_recorded_with_what_exunit_says_of_it(self):
        with tempfile.TemporaryDirectory() as d:
            for f in ("records.ex", "formatter.ex"):
                shutil.copy(SUITE / f, d)
            (Path(d) / "run.exs").write_text(SCRIPT)
            env = dict(os.environ, ELIXIR_ERL_OPTIONS="+fnu")
            out = subprocess.run(["elixir", "run.exs"], cwd=d, env=env, stdin=subprocess.DEVNULL,
                                 capture_output=True, text=True, timeout=300).stdout
        why = [l[4:] for l in out.splitlines() if l.startswith("WHY ")]
        self.assertTrue(any("test reads one (T)" in l for l in why), out)
        self.assertTrue(any("Assertion with == failed" in l for l in why), out)
        self.assertTrue(any('left:  "xx"' in l for l in why), out)
        self.assertTrue(any('right: "y"' in l for l in why), out)
        self.assertFalse(any("fine" in l for l in why), "a passing test records nothing")
        self.assertIn('failures 1 ["test reads one"]', out)


class Wired(unittest.TestCase):
    def test_why_lines_are_no_verdict(self):
        import sys
        sys.path.insert(0, str(ROOT / "tools"))
        from nonos_libc_compare import parse
        cases, _ = parse.report("RUN 1 io_test.exs\nWHY   1) test getn (IOTest)\nFAIL io_test.exs (1 of 2)\n")
        self.assertEqual(cases, {"io_test.exs": "fail"})


if __name__ == "__main__":
    unittest.main()
