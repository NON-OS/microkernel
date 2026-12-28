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
"""The records of cc-test (userland/nonos_llvm/cc/runner.c) read as
libc-test records do: a step a name, its reason left out of the name, a
step the process never finished read as unfinished (no run resumes, so no
CRASH line is written), the serial label [cc-test], the Linux summary held
to the verdicts under --suite cc, and a later boot that starts cc-test at
its step in one fresh run. The Linux records are the ones
userland/nonos_llvm/test/host.sh wrote."""

import io
import tempfile
import unittest
from contextlib import redirect_stderr, redirect_stdout
from pathlib import Path

from nonos_libc_compare import __main__ as cli, parse, rounds
from nonos_libc_compare.suites import ROOT, SUITES

LINUX = (ROOT / "userland/nonos_llvm/test/cc-test.expected").read_text()
CASES = parse.report(LINUX)[1].total
UNTIL = [l for l in (ROOT / "userland/nonos_llvm/test/cc-test.steps").read_text().splitlines()
         if l.startswith(("until:", "then:"))][-1]

NONOS = """[serial] [cc-test] RUN 0 hello.compile
[serial] [cc-test] PASS hello.compile
[serial] [cc-test] RUN 1 hello.link
[serial] [cc-test] PASS hello.link
[serial] [cc-test] RUN 2 hello.elf
[serial] [cc-test] PASS hello.elf: static PIE, 17 relative relocations and no other
[serial] [cc-test] RUN 3 sqlite3.compile
[serial] [cc-test] RUN 7 hello.run
[serial] [cc-test] FAIL hello.run: posix_spawn out/hello: Operation not permitted
"""


class Cc(unittest.TestCase):
    def test_the_linux_records_are_whole(self):
        verdicts, summary = parse.report(LINUX)
        self.assertEqual(summary.total, len(verdicts))
        self.assertEqual(summary.counts, {"pass": CASES, "fail": 0, "crash": 0, "timeout": 0, "skip": 0})
        self.assertEqual(verdicts["sqlite3.file"], "pass")
        self.assertNotIn("unfinished", verdicts.values())

    def test_records_read_as_verdicts(self):
        self.assertEqual(parse.verdicts(NONOS)[0], {
            "hello.compile": "pass",
            "hello.link": "pass",
            "hello.elf": "pass",
            "sqlite3.compile": "unfinished",
            "hello.run": "fail",
        })

    def test_the_linux_summary_holds_and_the_report_names_the_suite(self):
        with tempfile.TemporaryDirectory() as d:
            lin, non = Path(d) / "linux", Path(d) / "nonos"
            lin.write_text(LINUX)
            non.write_text(NONOS)
            out = io.StringIO()
            with redirect_stdout(out):
                self.assertEqual(cli.main([str(lin), str(non), "--suite", "cc"]), 0)
            first = out.getvalue().splitlines()[0]
            self.assertTrue(first.startswith(f"cc: NONOS 3 pass of {CASES}, Linux {CASES}; both pass 3; "), first)
            self.assertIn("  lost hello.run: fail", out.getvalue())
            lin.write_text(LINUX.replace(f"pass {CASES} fail 0", f"pass {CASES + 1} fail 0"))
            err = io.StringIO()
            with redirect_stdout(io.StringIO()), redirect_stderr(err):
                self.assertEqual(cli.main([str(lin), str(non), "--suite", "cc"]), 1)
            self.assertIn("Linux cc", err.getvalue())

    def test_a_later_boot_starts_cc_test_at_its_step(self):
        cc = SUITES["cc"]
        lines = rounds.lines_of(cc)
        self.assertEqual(rounds.steps(cc, 0, 1), lines)
        self.assertFalse(any("resume" in l for l in lines))
        # Installed software allowed at Setup, or the kernel refuses what the run builds.
        review = lines.index("shot:review")
        self.assertEqual(lines[review - 5:review], ["then:[SETUP] screen 13 of 14: local software:300",
                                                  "key:down", "wait:2", "key:ret",
                                                  "then:[SETUP] screen 14 of 14: review:300"])
        out = rounds.steps(cc, 5, 1)
        commands = [l for l in out if l.startswith("type:cc-test")]
        # The second run, run.links alone, follows the verdict of the first.
        self.assertEqual(commands, ["type:cc-test 5", "type:cc-test 13"])
        self.assertEqual(out[-4:], [UNTIL, "type:cc-test 13", "key:ret", "after:SUMMARY total:900"])
        with self.assertRaises(ValueError):
            rounds.steps(cc, 5, 2)


if __name__ == "__main__":
    unittest.main()
