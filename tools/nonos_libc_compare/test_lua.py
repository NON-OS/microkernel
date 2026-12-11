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
"""The records of the Lua runner (userland/nonos_lua/suite/runner.c) read as
libc-test records do: a file of the suite a name, a CRASH from a resume,
BATCH lines left out, the serial label [lua-test], and the Linux summary
held to the verdicts under --suite lua. The Linux records are the ones
userland/nonos_lua/test/run.sh holds the reference run to."""

import io
import tempfile
import unittest
from contextlib import redirect_stderr, redirect_stdout
from pathlib import Path

from nonos_libc_compare import __main__ as cli, parse
from nonos_libc_compare.suites import ROOT

LINUX = (ROOT / "userland/nonos_lua/test/lua-test.expected").read_text()

NONOS = """[serial] [lua-test] SKIP main.lua: returns at once in the portable mode
[serial] [lua-test] RUN 0 gc.lua
[serial] [lua-test] PASS gc.lua
[serial] [lua-test] RUN 1 db.lua
[serial] [lua-test] BATCH stops before 2 calls.lua: run lua-test resume
[serial] [lua-test] RUN 2 calls.lua
[serial] [lua-test] CRASH calls.lua (it ended the process or was stopped)
[serial] [lua-test] RUN 3 strings.lua
[serial] [lua-test] FAIL strings.lua (strings.lua:12: assertion failed!)
[serial] [lua-test] RUN 4 literals.lua
[serial] [lua-test] FAIL literals.lua (literals.lua:300: assertion failed!)
"""


class Lua(unittest.TestCase):
    def test_the_linux_records_are_whole(self):
        verdicts, summary = parse.report(LINUX)
        self.assertEqual(summary.total, len(verdicts))
        self.assertEqual(summary.counts["skip"], 2)
        self.assertEqual(verdicts["main.lua"], "skip")
        self.assertEqual(verdicts["big.lua"], "skip")
        self.assertEqual(verdicts["files.lua"], "pass")
        self.assertNotIn("unfinished", verdicts.values())

    def test_records_read_as_verdicts(self):
        self.assertEqual(parse.verdicts(NONOS)[0], {
            "main.lua": "skip",
            "gc.lua": "pass",
            "db.lua": "unfinished",
            "calls.lua": "crash",
            "strings.lua": "fail",
            "literals.lua": "fail",
        })

    def test_the_linux_summary_holds_and_the_report_names_the_suite(self):
        with tempfile.TemporaryDirectory() as d:
            lin, non = Path(d) / "linux", Path(d) / "nonos"
            lin.write_text(LINUX)
            non.write_text(NONOS)
            out = io.StringIO()
            with redirect_stdout(out):
                self.assertEqual(cli.main([str(lin), str(non), "--suite", "lua"]), 0)
            first = out.getvalue().splitlines()[0]
            self.assertTrue(first.startswith("lua: NONOS 1 pass of 30, Linux 27; both pass 1; "), first)
            self.assertIn("  lost strings.lua: fail", out.getvalue())
            self.assertNotIn("lost literals.lua", out.getvalue(), "it fails on Linux as well")
            lin.write_text(LINUX.replace("pass 27 fail 1", "pass 28 fail 0"))
            err = io.StringIO()
            with redirect_stdout(io.StringIO()), redirect_stderr(err):
                self.assertEqual(cli.main([str(lin), str(non), "--suite", "lua"]), 1)
            self.assertIn("Linux Lua", err.getvalue())


if __name__ == "__main__":
    unittest.main()
