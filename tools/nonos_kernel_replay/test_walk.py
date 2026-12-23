# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""The walk of every case on a stand-in machine whose loader refuses by the
rules of the real one: each case runs after a control that booted, on the
machine that control left, and the lane passes only when every case was
refused by its own check."""

import io
import json
import unittest

from nonos_kernel_replay import cases, fixture, footer, walk


def setup(**kw):
    keys = fixture.Keys()
    base = keys.sign(fixture.kernel())
    older = keys.sign(fixture.kernel(body=b"OLD" * 99, rollback=6))
    epoch = keys.sign(fixture.kernel(body=b"NEW" * 99, rollback=7), attested=False)
    return keys, base, {"older": older, "epoch": epoch}, fixture.Machine(base, keys, **kw)


def run(base, given, m, chosen=cases.CASES):
    out = io.StringIO()
    recs = walk.walk(chosen, base, given, m.boot, m.place, out)
    assert [json.loads(line) for line in out.getvalue().splitlines()] == recs
    return {r["case"]: r for r in recs}, walk.summary(recs, chosen)


class Walk(unittest.TestCase):
    def test_every_case_is_refused_by_its_own_check(self):
        _, base, given, m = setup()
        recs, (counts, ok) = run(base, given, m)
        self.assertEqual({k: r["status"] for k, r in recs.items()}, {c.name: "refused" for c in cases.CASES})
        self.assertTrue(ok)
        self.assertEqual(counts, {"refused": len(cases.CASES)})
        self.assertEqual(m.boots, [b for c in cases.CASES for b in ((f"{c.name}-control", True), (c.name, False))])

    def test_the_older_kernel_meets_the_floor_its_control_raised(self):
        _, base, given, m = setup()
        recs, _ = run(base, given, m, [cases.named("older-index")])
        self.assertEqual(recs["older-index"]["why"], "refused: [FATAL] rollback index below the floor")
        self.assertEqual(m.placed, [given["older"]])

    def test_without_the_given_images_those_cases_are_blocked_and_never_boot(self):
        _, base, _, m = setup()
        recs, (counts, ok) = run(base, {}, m)
        self.assertEqual(recs["older-index"]["status"], "blocked")
        self.assertEqual(recs["wrong-epoch"]["status"], "blocked")
        self.assertFalse(ok)
        self.assertNotIn("older-index", [n for n, _ in m.boots])
        self.assertEqual(counts["refused"], 4)

    def test_a_control_that_does_not_boot_stops_its_case(self):
        _, base, given, m = setup(fail={"cut-image-control"})
        recs, (_, ok) = run(base, given, m)
        self.assertEqual(recs["cut-image"]["status"], "error")
        self.assertIn("the control did not boot", recs["cut-image"]["why"])
        self.assertNotIn(("cut-image", False), m.boots)
        self.assertFalse(ok)

    def test_empty_failed_and_dead_boots_refuse_nothing(self):
        for kw in ({"dead": {c.name for c in cases.CASES}}, {"fail": {c.name for c in cases.CASES}},
                   {"dead": {f"{c.name}-control" for c in cases.CASES}}, {"bypass": True}):
            _, base, given, m = setup(**kw)
            recs, (_, ok) = run(base, given, m)
            self.assertFalse(ok, kw)
            self.assertEqual([k for k, r in recs.items() if r["status"] == "refused"], [], kw)
        self.assertEqual(walk.summary([], cases.CASES), ({}, False))
        self.assertEqual(walk.summary([], []), ({}, False), "a walk of nothing proves nothing")

    def test_a_loader_that_lets_a_case_through_fails_it(self):
        keys, base, given, m = setup()
        keys.sign(footer.made("changed-byte", base))  # as if the loader no longer read the kernel bytes
        recs, (_, ok) = run(base, given, m)
        self.assertEqual(recs["changed-byte"]["status"], "not-refused")
        self.assertIn("the kernel ran", recs["changed-byte"]["why"])
        self.assertFalse(ok)

    def test_a_refusal_by_another_check_is_not_this_cases(self):
        keys, base, given, m = setup()
        keys.attested.discard(fixture.regions(given["older"])[::2])
        recs, _ = run(base, given, m, [cases.named("older-index")])
        self.assertEqual(recs["older-index"]["status"], "not-refused")
        self.assertIn("self-attestation", recs["older-index"]["why"])

    def test_a_summary_counts_only_a_whole_walk(self):
        recs = [{"case": "wrong-signature", "status": "refused"}]
        self.assertEqual(walk.summary(recs, cases.CASES)[1], False)
        self.assertEqual(walk.summary(recs, [cases.named("wrong-signature")])[1], True)
        self.assertEqual(walk.summary(recs * 2, [cases.named("wrong-signature")])[1], False)


if __name__ == "__main__":
    unittest.main()
