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
"""The full gate passes REL-8 only by its own summary: of this commit,
finished, every step passed. With no summary handed back, the step stays a
bench job and a live run stops there."""

import os
import sys
import tempfile
import unittest
from types import SimpleNamespace

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", "nonos-ci"))

from release_procedure import checks_bench  # noqa: E402
from release_procedure.step import BENCH, PASSED, Result, Step  # noqa: E402
from release_procedure.shell import Ctx  # noqa: E402
from release_procedure.walk import OK, STOPPED, walk  # noqa: E402

from nonos_release_tests.test_release_verify import lay  # noqa: E402

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..")

C = "a" * 40
GOOD = (f"commit {C}\nhost h 6\nstarted 2027-01-01T00:00:00Z\nstatic passed 5024s\nimage passed 1854s\n"
        "selftest passed 7929s\ncity-image passed 900s\ncity passed 300s\nfinished 2027-01-01T05:00:00Z\n")


class GateSummary(unittest.TestCase):
    def test_a_whole_run_of_this_commit_passes(self):
        self.assertEqual(checks_bench.gate_lines(GOOD, C), [])

    def test_another_commit_an_unfinished_run_or_a_failed_step_fails(self):
        self.assertEqual(len(checks_bench.gate_lines(GOOD, "b" * 40)), 1)
        self.assertEqual(len(checks_bench.gate_lines(GOOD.replace("finished", "stopped"), C)), 1)
        self.assertEqual(len(checks_bench.gate_lines(GOOD.replace("selftest passed", "selftest failed (exit 2)"), C)), 1)

    def test_a_skipped_or_missing_step_fails(self):
        skipped = GOOD.replace("city-image passed 900s\ncity passed 300s\n", "city skipped: no city image\n")
        self.assertEqual(len(checks_bench.gate_lines(skipped, C)), 2)


def ctx(live):
    return SimpleNamespace(opts=SimpleNamespace(live=live, start="b", skip=set()))


class PublishedAssets(unittest.TestCase):
    def test_the_published_assets_pass_only_as_published(self):
        with tempfile.TemporaryDirectory() as d, tempfile.TemporaryDirectory() as out:
            lay(d)
            ctx = Ctx(ROOT, out, SimpleNamespace(assets=d))
            self.assertEqual(checks_bench.assets(ctx).verdict, PASSED)
            with open(os.path.join(d, "verifier.wasm"), "ab") as f:
                f.write(b"x")
            self.assertEqual(checks_bench.assets(ctx).verdict, "failed")
            self.assertIsNone(checks_bench.assets(Ctx(ROOT, out, SimpleNamespace(assets=None))))


class BenchReadBack(unittest.TestCase):
    def test_a_live_run_passes_a_bench_step_only_with_its_result(self):
        handed = (Step("b", "R-1", BENCH, "bench", lambda c: Result(PASSED), ("bench: run",)),)
        empty = (Step("b", "R-1", BENCH, "bench", lambda c: None, ("bench: run",)),)
        self.assertEqual(walk(handed, ctx(True), lambda s, r: None)[0], OK)
        self.assertEqual(walk(empty, ctx(True), lambda s, r: None)[0], STOPPED)


if __name__ == "__main__":
    unittest.main()
