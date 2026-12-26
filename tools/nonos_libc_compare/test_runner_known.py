# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""The libc-test runner (userland/nonos_musl/test/runner.c), compiled by the C
compiler of the build machine over three stand-in cases, two of them on its
known list: the case that fails as listed is XFAIL and counted known, the
listed case that passes is a FAIL, and the counts hold across resumes into
the one SUMMARY line, which the summary parser reads."""

import shutil
import subprocess
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
TEST = ROOT / "userland/nonos_musl/test"

TABLE = r"""
volatile int t_status;
static int a(int c, char **v) { (void)c; (void)v; return 0; }
static int b(int c, char **v) { (void)c; (void)v; t_status = 1; return 0; }
static int d(int c, char **v) { (void)c; (void)v; return 0; }
const struct { const char *name; int (*fn)(int, char **); int flags; } t_table[] = {
	{ "functional/a", a, 0 }, { "functional/vfork", b, 2 }, { "functional/popen", d, 2 }, { 0, 0, 0 } };
const char *t_skips[][2] = { { 0, 0 } };
const char *t_known[][2] = { { "functional/vfork", "no fork" }, { "functional/popen", "no kill" }, { 0, 0 } };
"""


def cc():
    return shutil.which("cc") or shutil.which("gcc") or shutil.which("clang")


@unittest.skipUnless(cc(), "no C compiler on this machine")
class RunnerKnown(unittest.TestCase):
    def test_known_cases_are_counted_apart_across_resumes(self):
        with tempfile.TemporaryDirectory() as d:
            work = Path(d)
            (work / "table.c").write_text(TABLE)
            exe = work / "runner"
            subprocess.run([cc(), "-std=gnu11", "-D_GNU_SOURCE", f'-DAT_FILE="{work}/at"',
                            f'-DDONE_FILE="{work}/done"', "-w", "-I", str(TEST), str(TEST / "runner.c"),
                            str(work / "table.c"), "-lpthread", "-o", str(exe)], check=True)
            out = "".join(subprocess.run([str(exe)] + extra, capture_output=True, text=True).stdout
                          for extra in ([], ["resume"], ["resume"]))
        self.assertIn("XFAIL functional/vfork (status 1): no fork", out)
        self.assertIn("FAIL functional/popen (passed, but the known list says it fails", out)
        self.assertIn("SUMMARY total 3 pass 1 fail 1 known 1 crash 0 timeout 0 skip 0", out)
        from nonos_libc_compare import parse
        cases, summary = parse.report(out)
        self.assertEqual(summary.counts["known"], 1)
        self.assertEqual(cases["functional/vfork"], "known")
        self.assertEqual(cases["functional/popen"], "fail")


if __name__ == "__main__":
    unittest.main()
