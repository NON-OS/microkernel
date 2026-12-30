# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""What a walk took (seen.py), and the shares dealt by it (share.py): a
row a walk timed weighs what it took, a row it did not time its bound times
the part the timed rows took, a prelude the longest one taken, and what a
share can wait at most stays its bounds."""

import json
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

import tomllib

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools"))

import nonos_test_image as ti  # noqa: E402
from nonos_test_image import seen, share  # noqa: E402
from nonos_test_image.rows import Row, load  # noqa: E402

PRELUDE = ("until:[SETUP] ready:600",)


def row(ident, wait=600, alone=False):
    return Row(id=ident, steps=f"{ident}.steps", prelude=PRELUDE, body=(f"expect:x:{wait}",), alone=alone)


def walk(at, started, records):
    at.mkdir(parents=True)
    (at / "walk.json").write_text(json.dumps({"started": started}))
    (at / "results.jsonl").write_text("".join(json.dumps(r) + "\n" for r in records))
    return at


class Took(unittest.TestCase):
    def test_rows_that_reached_a_verdict_and_the_longest_prelude(self):
        with tempfile.TemporaryDirectory() as tmp:
            one = walk(Path(tmp) / "one", "2026-01-01T00:00:00Z", [
                {"row": "a", "status": "pass", "seconds": 50.4, "started": "2026-01-01T00:01:40Z"},
                {"row": "b", "status": "fail", "seconds": 900.6, "started": "2026-01-01T00:02:40Z"},
                {"row": "c", "status": "not run", "seconds": 0}])
            two = walk(Path(tmp) / "two", "2026-01-01T00:00:00Z", [
                {"row": "d", "status": "skipped"},
                {"row": "e", "status": "error", "seconds": 30, "started": "2026-01-01T00:02:00Z"}])
            got = seen.took([one, two, Path(tmp) / "none"])
        self.assertEqual(got, {"rows": {"a": 50, "b": 901}, "prelude": 120})

    def test_the_record_reads_back_as_written(self):
        record = {"rows": {"b-row": 7, "a": 3}, "prelude": 101}
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp) / seen.RECORD
            path.parent.mkdir(parents=True)
            path.write_text(seen.text(record, "from a walk"))
            self.assertEqual(seen.read(tmp), record)
            self.assertTrue(path.read_text().startswith("# from a walk\n"))
        self.assertEqual(seen.read(tempfile.gettempdir() + "/no-tree-here"), {})

    def test_the_committed_record_names_rows_of_the_registry(self):
        rows, _ = load(ROOT, (ROOT / ti.REGISTRY).read_text())
        named = set(tomllib.loads((ROOT / seen.RECORD).read_text())["rows"])
        self.assertLessEqual(named, {r.id for r in rows})

    def test_seen_is_written_only_beside_a_table(self):
        r = subprocess.run([sys.executable, str(ROOT / "tools/nonos-drive-rows"), "--plan", "--seen", "x.toml"],
                           capture_output=True, text=True, timeout=60, check=False)
        self.assertEqual(r.returncode, 2)
        self.assertIn("--seen is written from the walks --table reads", r.stderr)

    def test_the_table_writes_what_its_walks_took(self):
        with tempfile.TemporaryDirectory() as tmp:
            one = walk(Path(tmp) / "rows-one", "2026-01-01T00:00:00Z", [
                {"row": "zig-test", "status": "pass", "seconds": 54.6, "judged": True,
                 "started": "2026-01-01T00:01:41Z"}])
            out, record = Path(tmp) / "table", Path(tmp) / "seen.toml"
            r = subprocess.run([sys.executable, str(ROOT / "tools/nonos-drive-rows"), "--out", str(out),
                                "--seen", str(record), "--table", str(one)], capture_output=True, text=True, timeout=60, check=False)
            self.assertEqual(r.returncode, 1, r.stderr)
            got = tomllib.loads(record.read_text())
        self.assertEqual(got, {"prelude": 101, "rows": {"zig-test": 55}})

    def test_the_table_of_a_walk_writes_the_record_its_artifact_keeps(self):
        text = (ROOT / ".github/workflows/ci-test-rows.yml").read_text()
        self.assertIn("--seen target/rows-table/seen.toml", text)
        self.assertIn("            target/rows-table/seen.toml\n", text)


class DealtBySeen(unittest.TestCase):
    def test_a_timed_row_weighs_what_it_took(self):
        rows = [row("long"), row("short"), row("other")]
        by_bound, _ = share.shares(rows, 2)
        self.assertEqual(by_bound, [["long", "other"], ["short"]])
        took = {"rows": {"long": 500, "short": 10, "other": 20}, "prelude": 30}
        ids, _ = share.shares(rows, 2, took)
        self.assertEqual(ids, [["long"], ["short", "other"]])

    def test_an_untimed_row_weighs_its_bound_scaled_as_the_timed_took(self):
        rows = [row("a"), row("b"), row("new", wait=1200, alone=True)]
        took = {"rows": {"a": 60, "b": 60}}
        dealt = {u[0][0]: u[3] for u in share.units(rows, took)}
        timed = share.bound(share.BETWEEN) + 600
        self.assertEqual(dealt["a"], 60)
        self.assertAlmostEqual(dealt["new"], share.bound(PRELUDE) * 120 / (2 * timed))

    def test_the_rows_of_a_walk_end_near_one_another(self):
        """Dealt by the committed record, no share of the seven of a walk is
        dealt much more than its longest unit or an even part of them all."""
        rows = ti.pick(ROOT, load(ROOT, (ROOT / ti.REGISTRY).read_text())[0], "all")
        took = seen.read(ROOT)
        dealt = {tuple(u[0]): u[3] for u in share.units(rows, took)}
        ids, _ = share.shares(rows, 7, took)
        each = [sum(w for unit, w in dealt.items() if unit[0] in s) for s in ids]
        self.assertLessEqual(max(each), 1.05 * max(max(dealt.values()), sum(each) / 7), each)

    def test_a_prelude_is_paid_once_a_share_and_no_more_than_its_bound(self):
        """A share that holds two boots has paid two preludes: a row of one
        of them joins it while that stays lighter than opening the boot in
        a share of none, and a prelude is never dearer than its bound."""
        rows = [row("z", alone=True), Row(id="x", steps="x.steps", machine=("--smp", "1"), prelude=PRELUDE,
                body=("expect:x:600",)), row("y"), row("w")]
        took = {"rows": {"z": 1000, "x": 100, "y": 100, "w": 100}}
        for prelude in (600, 10 ** 6, None):
            self.assertEqual(share.shares(rows, 2, dict(took, prelude=prelude))[0], [["z"], ["x", "y", "w"]], prelude)

    def test_what_a_share_can_wait_stays_its_bounds(self):
        rows = [row("long"), row("short"), row("other")]
        took = {"rows": {"long": 500, "short": 10, "other": 20}, "prelude": 30}
        _, most = share.shares(rows, 2, took)
        body = share.bound(share.BETWEEN) + 600
        self.assertEqual(most, [share.bound(PRELUDE) + body, share.bound(PRELUDE) + 2 * body])


if __name__ == "__main__":
    unittest.main()
