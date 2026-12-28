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
"""The fuzz plan of nonos-ci/fuzz_targets.py: every target of the ci list in
exactly one job, jobs in crate order within the minutes one job may take,
never more jobs than a GitHub matrix starts, and a target no job can hold
named; and nonos-ci/fuzz-group.sh runs every target of a job, a failing one
included, and fails at the end naming it."""

import importlib.util
import json
import os
import shutil
import subprocess
import tempfile
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.join(HERE, "..", "..")
SPEC = importlib.util.spec_from_file_location("fuzz_targets", os.path.join(ROOT, "nonos-ci", "fuzz_targets.py"))
fuzz_targets = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(fuzz_targets)


def target(crate, name, minutes=30):
    return {"crate": crate, "target": name, "seed": False, "slug": fuzz_targets.slug(crate, name),
            "minutes": minutes}


def held(jobs):
    return [t for j in jobs for t in json.loads(j["targets"])]


class Plan(unittest.TestCase):
    def test_the_trees_targets_fit_a_matrix_each_once_and_each_job_in_its_minutes(self):
        with open(os.path.join(ROOT, fuzz_targets.LIST), encoding="utf-8") as src:
            listed = json.load(src)["ci"]
        targets = [target(t["crate"], t["target"], t.get("minutes", 30)) for t in listed]
        jobs = fuzz_targets.plan(targets)
        self.assertLessEqual(len(jobs), fuzz_targets.MATRIX_MAX)
        self.assertEqual(sorted(t["slug"] for t in held(jobs)), sorted(t["slug"] for t in targets))
        for j in jobs:
            self.assertLessEqual(j["minutes"], fuzz_targets.JOB_MINUTES, j["name"])
            self.assertEqual(j["count"], len(json.loads(j["targets"])))
            self.assertEqual(j["corpora"].splitlines(),
                             [f"{t['crate']}/fuzz/corpus/{t['target']}" for t in json.loads(j["targets"])])

    def test_a_job_is_filled_in_crate_order_and_a_cold_build_counted_once_a_crate(self):
        targets = [target("b", "y"), target("a", "x2"), target("a", "x1")]
        [only] = fuzz_targets.plan(targets)
        self.assertEqual([t["target"] for t in json.loads(only["targets"])], ["x1", "x2", "y"])
        s, f, n = fuzz_targets.SETUP, fuzz_targets.FIRST_BUILD, fuzz_targets.NEXT_BUILD
        self.assertEqual(only["minutes"], s + (f + 30) + (n + 30) + (f + 30))

    def test_a_job_never_passes_its_minutes_and_the_next_one_starts_cold(self):
        room = fuzz_targets.JOB_MINUTES - fuzz_targets.SETUP
        per = room // 3
        targets = [target("a", f"t{i}", per - fuzz_targets.FIRST_BUILD) for i in range(4)]
        jobs = fuzz_targets.plan(targets)
        self.assertEqual([j["count"] for j in jobs], [3, 1])
        self.assertTrue(all(j["minutes"] <= fuzz_targets.JOB_MINUTES for j in jobs))
        self.assertEqual(jobs[1]["minutes"], fuzz_targets.SETUP + per)

    def test_more_jobs_than_a_matrix_starts_is_refused_by_name(self):
        targets = [target("a", f"t{i}", 265) for i in range(fuzz_targets.MATRIX_MAX + 1)]
        with self.assertRaisesRegex(ValueError, "at most 256"):
            fuzz_targets.plan(targets)
        self.assertEqual(len(fuzz_targets.plan(targets[:fuzz_targets.MATRIX_MAX])), fuzz_targets.MATRIX_MAX)

    def test_a_target_no_job_holds_is_named(self):
        room = fuzz_targets.JOB_MINUTES - fuzz_targets.SETUP - fuzz_targets.FIRST_BUILD
        self.assertEqual(len(fuzz_targets.plan([target("a", "fits", room)])), 1)
        with self.assertRaisesRegex(ValueError, "a long: 266 run minutes do not fit"):
            fuzz_targets.plan([target("a", "long", room + 1)])

    def test_the_same_targets_keep_their_corpus_key(self):
        a = fuzz_targets.plan([target("a", "x"), target("a", "y")])[0]["key"]
        self.assertEqual(a, fuzz_targets.plan([target("a", "y"), target("a", "x")])[0]["key"])
        self.assertNotEqual(a, fuzz_targets.plan([target("a", "x")])[0]["key"])

    def test_the_minutes_given_must_be_whole(self):
        self.assertIsNone(fuzz_targets.override(["x"]))
        self.assertIsNone(fuzz_targets.override(["x", "--minutes", ""]))
        self.assertEqual(fuzz_targets.override(["x", "--minutes", "12"]), 12)
        for bad in ("0", "1.5", "-3"):
            with self.assertRaises(SystemExit):
                fuzz_targets.override(["x", "--minutes", bad])


class Group(unittest.TestCase):
    """fuzz-group.sh over a stand-in fuzz-run.sh that records each call and
    fails for the target named `bad`, leaving a crash input."""

    def run_group(self, targets, minutes=""):
        with tempfile.TemporaryDirectory() as d:
            os.mkdir(os.path.join(d, "nonos-ci"))
            shutil.copy(os.path.join(ROOT, "nonos-ci", "fuzz-group.sh"), os.path.join(d, "nonos-ci"))
            with open(os.path.join(d, "nonos-ci", "fuzz-run.sh"), "w", encoding="utf-8") as f:
                f.write('cd "$(dirname "$0")/.."\necho "$1 $2 $3 $4" >> calls\n'
                        'if [ "$2" = bad ]; then mkdir -p "$1/fuzz/artifacts/$2"; '
                        'echo x > "$1/fuzz/artifacts/$2/crash-1"; exit 1; fi\n')
            r = subprocess.run(["bash", os.path.join(d, "nonos-ci", "fuzz-group.sh"), json.dumps(targets), minutes],
                               capture_output=True, text=True, check=False)
            with open(os.path.join(d, "calls"), encoding="utf-8") as f:
                calls = f.read().splitlines()
            top = os.path.join(d, "fuzz-out", "artifacts")
            kept = sorted(os.path.relpath(os.path.join(w, f), top) for w, _, fs in os.walk(top) for f in fs)
            return r, calls, kept

    def test_every_target_runs_and_a_failure_fails_the_job_at_the_end_by_name(self):
        targets = [target("c", "one"), target("c", "bad"), target("d", "three", 7)]
        r, calls, kept = self.run_group(targets)
        self.assertEqual(calls, ["c one 30 false", "c bad 30 false", "d three 7 false"])
        self.assertEqual(r.returncode, 1)
        self.assertIn("2 of 3 targets ran clean", r.stdout)
        self.assertIn("failed: c bad", r.stdout)
        self.assertEqual(kept, ["c-bad/crash-1"], "the crash input is kept under its target")

    def test_a_clean_job_passes_and_the_minutes_given_apply_to_each(self):
        r, calls, kept = self.run_group([target("c", "one"), target("c", "two")], "5")
        self.assertEqual(r.returncode, 0, r.stdout + r.stderr)
        self.assertEqual(calls, ["c one 5 false", "c two 5 false"])
        self.assertEqual(kept, [])


if __name__ == "__main__":
    unittest.main()
