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
"""Fuzz crashes are triaged by the next day (SEC-4): a ledger row goes to a
fix on main, a holes.md row or another input; a run whose crash has no row
fails once a day has passed. Each test makes a repository with one fix."""

import datetime
import importlib.util
import os
import subprocess
import tempfile
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
SPEC = importlib.util.spec_from_file_location("fuzz_triage", os.path.join(HERE, "..", "..", "nonos-ci", "fuzz_triage.py"))
triage = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(triage)

A = "userland/kernel_proofs/fuzz/artifacts/syscall_gate/crash-0a1b"
B = "userland/kernel_proofs/fuzz/artifacts/syscall_gate/crash-2c3d"
HOLES = "| id | where |\n|---|---|\n| H-07 | x |\n"


def ledger(*lines):
    return "| input | found | triaged | outcome |\n|---|---|---|---|\n" + "".join(f"| `{l[0]}` | {l[1]} | {l[2]} | {l[3]} |\n" for l in lines)


def run(date, *crashes):
    return {"date": f"{date}T01:30:00+00:00", "targets": [{"crate": "c", "target": "t", "crashes": list(crashes)}]}


class Triage(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.root = self.tmp.name
        env = dict(os.environ, GIT_AUTHOR_NAME="t", GIT_AUTHOR_EMAIL="t@t", GIT_COMMITTER_NAME="t",
                   GIT_COMMITTER_EMAIL="t@t", GIT_CONFIG_GLOBAL=os.devnull, GIT_CONFIG_NOSYSTEM="1")
        for a in (["init", "-q", "-b", "main"], ["commit", "-q", "--allow-empty", "-m", "fix"]):
            subprocess.run(["git", *a], cwd=self.root, env=env, check=True, capture_output=True)
        self.fix = subprocess.run(["git", "rev-parse", "HEAD"], cwd=self.root, capture_output=True, text=True).stdout.strip()

    def tearDown(self):
        self.tmp.cleanup()

    def check(self, *lines):
        return triage.ledger_problems(triage.rows(ledger(*lines)), HOLES, self.root, "main")

    def test_each_outcome_holds(self):
        self.assertEqual(self.check((A, "2027-01-02", "2027-01-03", f"fixed {self.fix}"),
                                    (B, "2027-01-02", "2027-01-02", f"duplicate of {A}")), [])
        self.assertEqual(self.check((A, "2027-01-02", "2027-01-02", "H-07")), [])

    def test_a_triage_two_days_late_or_before_the_find_fails(self):
        self.assertEqual(len(self.check((A, "2027-01-02", "2027-01-04", "H-07"))), 1)
        self.assertEqual(len(self.check((A, "2027-01-02", "2027-01-01", "H-07"))), 1)

    def test_an_outcome_that_leads_nowhere_fails(self):
        self.assertEqual(len(self.check((A, "2027-01-02", "2027-01-02", "fixed " + "0" * 40))), 1)
        self.assertEqual(len(self.check((A, "2027-01-02", "2027-01-02", "H-99"))), 1)
        self.assertEqual(len(self.check((A, "2027-01-02", "2027-01-02", f"duplicate of {B}"))), 1)
        self.assertEqual(len(self.check((A, "2027-01-02", "2027-01-02", "looked at it"))), 1)

    def test_a_duplicate_of_a_duplicate_fails(self):
        self.assertEqual(len(self.check((A, "2027-01-02", "2027-01-02", f"duplicate of {B}"),
                                        (B, "2027-01-02", "2027-01-02", f"duplicate of {A}"))), 2)

    def test_a_crash_with_no_row_fails_after_a_day(self):
        today = datetime.date(2027, 1, 5)
        bad, wait = triage.run_problems(run("2027-01-03", A), {}, today)
        self.assertEqual((len(bad), wait), (1, []))
        bad, wait = triage.run_problems(run("2027-01-04", A), {}, today)
        self.assertEqual((bad, wait), ([], [A]))
        bad, wait = triage.run_problems(run("2027-01-01", A), {A: ("2027-01-01", "2027-01-02", "H-07")}, today)
        self.assertEqual((bad, wait), ([], []))


if __name__ == "__main__":
    unittest.main()
