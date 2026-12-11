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
"""The go test report of NONOS held against the go test -json of Linux: package and
test verdicts read, subtests left to their parents, the last verdict kept of a re-run test, the counts and the named losses, and a side with no package
refused."""

import io
import json
import tempfile
import unittest
from contextlib import redirect_stderr, redirect_stdout
from pathlib import Path

from nonos_go_compare import __main__ as cli, compare, read

EVENTS = [
    {"Action": "run", "Package": "strings", "Test": "TestA"},
    {"Action": "pass", "Package": "strings", "Test": "TestA"},
    {"Action": "pass", "Package": "strings", "Test": "TestB/sub"},
    {"Action": "pass", "Package": "strings", "Test": "TestB"},
    {"Action": "pass", "Package": "strings"},
    {"Action": "pass", "Package": "os", "Test": "TestOpen"},
    {"Action": "fail", "Package": "os", "Test": "TestLink"},
    {"Action": "pass", "Package": "os", "Test": "TestLink"},
    {"Action": "pass", "Package": "os"},
    {"Action": "pass", "Package": "net", "Test": "TestDial"},
    {"Action": "pass", "Package": "net"},
]
REPORT = {"totals": {}, "packages": {
    "strings": {"status": "ok", "pass": 2, "fail": [], "skip": []},
    "os": {"status": "FAIL", "pass": 1, "fail": ["TestLink"], "skip": [["TestChown", "no owners"]]},
}}
LINUX = "noise line\n" + "\n".join(json.dumps(e) for e in EVENTS) + "\n"


class Compare(unittest.TestCase):
    def test_linux_events_read_by_package_and_test(self):
        lin = read.linux(LINUX)
        self.assertEqual(lin["strings"]["pass"], {"TestA", "TestB"})
        self.assertEqual(lin["os"]["pass"], {"TestOpen", "TestLink"}, "the last verdict is kept")
        self.assertEqual(lin["os"]["fail"], set())
        self.assertEqual(lin["net"]["status"], "ok")

    def test_started_packages_without_a_verdict_remain_unfinished(self):
        started = [
            {"Action": "start", "Package": "fmt"},
            {"Action": "start", "Package": "strings"},
        ]
        linux = read.linux(LINUX + "\n".join(json.dumps(e) for e in started))
        self.assertEqual(linux["fmt"]["status"], "unfinished")
        self.assertEqual(linux["strings"]["status"], "unfinished")
        self.assertEqual(linux["strings"]["pass"], set())
        self.assertEqual(linux["os"]["status"], "ok")

    def test_nonos_is_held_against_linux(self):
        r = compare.compare(read.linux(LINUX), read.nonos(REPORT))
        self.assertEqual(r["ok"], {"nonos": 1, "linux": 3})
        self.assertEqual(r["lost_packages"], [("net", "not run"), ("os", "FAIL")])
        self.assertEqual(r["lost_tests"], [("os", "TestLink")])
        self.assertEqual(r["tests_pass"], {"nonos": 3, "linux": 5})
        self.assertEqual(r["not_run_on_nonos"], ["net"])
        self.assertTrue(compare.lines(r)[0].startswith("go test std: packages ok NONOS 1 of 3, Linux 3"))

    def test_the_command_reports_and_refuses_an_empty_side(self):
        with tempfile.TemporaryDirectory() as d:
            rep, ev, empty = (Path(d) / n for n in ("r.json", "e.json", "x.json"))
            rep.write_text(json.dumps(REPORT))
            ev.write_text(LINUX)
            empty.write_text("no events\n")
            out = io.StringIO()
            with redirect_stdout(out):
                self.assertEqual(cli.main([str(rep), str(ev)]), 0)
            self.assertIn("test os TestLink", out.getvalue())
            self.assertEqual(cli.main([str(rep), str(empty)]), 1)

    def test_the_command_refuses_a_truncated_linux_run(self):
        with tempfile.TemporaryDirectory() as d:
            rep, ev = (Path(d) / n for n in ("report.json", "events.json"))
            rep.write_text(json.dumps(REPORT))
            ev.write_text(LINUX + json.dumps({"Action": "start", "Package": "fmt"}))
            out, err = io.StringIO(), io.StringIO()
            with redirect_stdout(out), redirect_stderr(err):
                self.assertEqual(cli.main([str(rep), str(ev)]), 1)
            self.assertEqual(out.getvalue(), "")
            self.assertIn("Linux packages without a verdict: fmt", err.getvalue())


if __name__ == "__main__":
    unittest.main()
