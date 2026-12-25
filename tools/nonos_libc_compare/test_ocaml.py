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
"""The records of the OCaml runner (userland/nonos_ocaml/suite/runner.c)
read as libc-test records do: a test path a name, the reason of a skip
left out of the name, a CRASH from a resume, BATCH lines left out, the
serial label [ocaml-test], the Linux summary held to the verdicts under
--suite ocaml, and a later boot that starts ocaml-test at its case. The
Linux records are the ones userland/nonos_ocaml/suite/host.sh wrote."""

import io
import tempfile
import unittest
from contextlib import redirect_stderr, redirect_stdout
from pathlib import Path

from nonos_libc_compare import __main__ as cli, parse, rounds
from nonos_libc_compare.suites import ROOT, SUITES

LINUX = (ROOT / "userland/nonos_ocaml/test/ocaml-test.expected").read_text()

NONOS = """[serial] [ocaml-test] SKIP lib-sys/opaque.ml: counts the words its code allocates
[serial] [ocaml-test] RUN 0 array-functions/test.ml
[serial] [ocaml-test] PASS array-functions/test.ml
[serial] [ocaml-test] RUN 1 basic/arrays.ml
[serial] [ocaml-test] BATCH stops before 2 basic/bigints.ml: run ocaml-test resume
[serial] [ocaml-test] RUN 2 basic/bigints.ml
[serial] [ocaml-test] CRASH basic/bigints.ml (it ended the process or was stopped)
[serial] [ocaml-test] RUN 3 parallel/join.ml
[serial] [ocaml-test] FAIL parallel/join.ml (exit 2)
"""


class Ocaml(unittest.TestCase):
    def test_the_linux_records_are_whole(self):
        verdicts, summary = parse.report(LINUX)
        self.assertEqual(summary.total, len(verdicts))
        self.assertEqual(summary.counts, {"pass": 285, "fail": 0, "crash": 0, "timeout": 0, "skip": 126})
        self.assertEqual(verdicts["lib-sys/opaque.ml"], "skip")
        self.assertEqual(verdicts["parallel/join.ml"], "pass")
        self.assertNotIn("unfinished", verdicts.values())

    def test_records_read_as_verdicts(self):
        self.assertEqual(parse.verdicts(NONOS)[0], {
            "lib-sys/opaque.ml": "skip",
            "array-functions/test.ml": "pass",
            "basic/arrays.ml": "unfinished",
            "basic/bigints.ml": "crash",
            "parallel/join.ml": "fail",
        })

    def test_the_linux_summary_holds_and_the_report_names_the_suite(self):
        with tempfile.TemporaryDirectory() as d:
            lin, non = Path(d) / "linux", Path(d) / "nonos"
            lin.write_text(LINUX)
            non.write_text(NONOS)
            out = io.StringIO()
            with redirect_stdout(out):
                self.assertEqual(cli.main([str(lin), str(non), "--suite", "ocaml"]), 0)
            first = out.getvalue().splitlines()[0]
            self.assertTrue(first.startswith("ocaml: NONOS 1 pass of 411, Linux 285; both pass 1; "), first)
            self.assertIn("  lost parallel/join.ml: fail", out.getvalue())
            lin.write_text(LINUX.replace("pass 285 fail 0", "pass 286 fail 0"))
            err = io.StringIO()
            with redirect_stdout(io.StringIO()), redirect_stderr(err):
                self.assertEqual(cli.main([str(lin), str(non), "--suite", "ocaml"]), 1)
            self.assertIn("Linux OCaml", err.getvalue())

    def test_a_later_boot_starts_ocaml_test_at_its_case(self):
        ocaml = SUITES["ocaml"]
        out = rounds.steps(ocaml, 120, 2)
        commands = [l for l in out if l.startswith("type:ocaml-test")]
        self.assertEqual(commands, ["type:ocaml-test 120", ocaml.resume])
        self.assertEqual(out[-1], "ends:SUMMARY total|BATCH:900")


if __name__ == "__main__":
    unittest.main()
