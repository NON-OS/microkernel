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
"""The release procedure stops where a release has to stop: a live run halts
at an owner step, a bench job, a blocked row or a failure, and refuses a
development image or a skipped step; a dry run walks every step and fails
only on a broken check. Every owner-only part of a release is an owner
step, and every step names the rows it serves."""

import os
import sys
import unittest
from types import SimpleNamespace

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", "nonos-ci"))

from release_procedure import options, plan, report  # noqa: E402
from release_procedure.step import BLOCKED, CHECK, FAILED, OWNER, PASSED, Result, Step  # noqa: E402
from release_procedure.walk import BROKEN, OK, STOPPED, walk  # noqa: E402

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..")


def check(verdict):
    return lambda ctx: Result(verdict)


STEPS = (
    Step("a", "R-1", CHECK, "passes", check(PASSED)),
    Step("b", "R-2", CHECK, "blocked", check(BLOCKED)),
    Step("c", "R-3", OWNER, "owner", hand=("owner: acts",)),
    Step("d", "R-4", CHECK, "passes", check(PASSED)),
)


def ctx(live=False, start="a", skip=()):
    return SimpleNamespace(opts=SimpleNamespace(live=live, start=start, skip=set(skip)))


def quiet(step, result):
    pass


class Walk(unittest.TestCase):
    def test_a_dry_run_walks_every_step_past_blocked_and_owner(self):
        code, done = walk(STEPS, ctx(), quiet)
        self.assertEqual((code, [s.id for s, _ in done]), (OK, ["a", "b", "c", "d"]))

    def test_a_live_run_stops_at_a_blocked_row_and_at_the_owner(self):
        code, done = walk(STEPS, ctx(live=True), quiet)
        self.assertEqual((code, done[-1][0].id), (STOPPED, "b"))
        code, done = walk(STEPS, ctx(live=True, start="c"), quiet)
        self.assertEqual((code, [s.id for s, _ in done]), (STOPPED, ["c"]))

    def test_a_failed_check_fails_either_run(self):
        steps = STEPS[:1] + (Step("x", "R-9", CHECK, "broken", check(FAILED)),) + STEPS[3:]
        self.assertEqual(walk(steps, ctx(), quiet)[0], BROKEN)
        self.assertEqual(walk(steps, ctx(live=True), quiet)[0], BROKEN)

    def test_a_skipped_check_is_never_run(self):
        steps = (Step("x", "R-9", CHECK, "would fail", check(FAILED)),)
        code, done = walk(steps, ctx(start="x", skip=("x",)), quiet)
        self.assertEqual((code, done[0][1].verdict), (OK, "skipped"))


class Plan(unittest.TestCase):
    def test_every_owner_only_part_is_an_owner_step(self):
        kinds = {s.id: s.kind for s in plan.STEPS}
        for owner_only in ("version", "cut", "seal", "publish"):
            self.assertEqual(kinds[owner_only], OWNER, owner_only)

    def test_every_release_row_has_a_step(self):
        named = " ".join(s.rows for s in plan.STEPS)
        for row in ("S1", "S2", "S3", "S4", "SEC-4", "SEC-6") + tuple(f"REL-{n}" for n in range(2, 10)):
            self.assertIn(row, named.replace(",", " ").split(), row)

    def test_the_checklist_holds_every_owner_and_bench_step_and_no_check(self):
        listed = [l.split()[2] for l in report.hands(plan.STEPS).splitlines() if l.startswith("[ ]")]
        self.assertEqual(listed, [s.id for s in plan.STEPS if s.kind != CHECK])

    def test_the_seal_comes_after_the_version_and_before_the_cut(self):
        # The tag's production build and preflight read the sealed trust set,
        # so it is committed before anything is judged or tagged.
        order = plan.ids()
        self.assertEqual(order.index("seal"), order.index("version") + 1)
        self.assertLess(order.index("seal"), order.index("preflight"))
        self.assertLess(order.index("seal"), order.index("cut"))
        self.assertLess(order.index("seal"), order.index("floor"))
        self.assertEqual(order[-1], "publish")


class Options(unittest.TestCase):
    def refused(self, argv):
        with self.assertRaises(SystemExit) as e, open(os.devnull, "w") as null:
            err, sys.stderr = sys.stderr, null
            try:
                options.parse(argv, ROOT)
            finally:
                sys.stderr = err
        self.assertEqual(e.exception.code, 2)

    def test_a_live_run_refuses_a_development_image_and_a_skip(self):
        self.refused(["--live", "--image", "x", "--dev-image", "--base", "v0"])
        self.refused(["--live", "--image", "x", "--skip", "static", "--base", "v0"])

    def test_a_run_needs_an_image(self):
        self.refused(["--base", "v0"])


if __name__ == "__main__":
    unittest.main()
