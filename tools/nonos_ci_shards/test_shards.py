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
"""The shard plan of the flake checks: every check in exactly one shard, the
long ones apart, the weights measured from logs, the weight files sound."""

import io
import json
import os
import tempfile
import unittest
from contextlib import redirect_stderr, redirect_stdout

import nonos_ci_shards as cs
from nonos_ci_shards.__main__ import main

HERE = os.path.dirname(os.path.abspath(__file__))
LOG = """\
2026-12-26T00:14:00.0000000Z building '/nix/store/aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa-big.drv'...
2026-12-26T00:14:00.5000000Z big> configuring
2026-12-26T00:15:00.1000000Z small> one line
2026-12-26T00:44:00.9000000Z big> done
2026-12-26T00:45:00.0000000Z not a build line
2026-12-26T00:46:00.0000000Z shared> start
2026-12-26T00:56:00.0000000Z shared> end
"""


class Spans(unittest.TestCase):
    def test_first_to_last_line_of_each_build(self):
        s = cs.spans(LOG)
        self.assertAlmostEqual(s["big"], 30.0, places=1)
        self.assertEqual(s["small"], 0.0)
        self.assertAlmostEqual(s["shared"], 10.0, places=1)
        self.assertNotIn("not", s)

    def test_a_cut_build_counts_to_the_end_of_the_log(self):
        s = cs.spans(LOG, cut=["small", "absent"])
        self.assertAlmostEqual(s["small"], 41.0, places=1)
        self.assertAlmostEqual(s["big"], 30.0, places=1)
        self.assertNotIn("absent", s)

    def test_merge_keeps_the_longest(self):
        self.assertEqual(cs.merge([{"a": 3.0, "b": 5.0}, {"a": 1.0}]), {"a": 3.0, "b": 5.0})


class Weights(unittest.TestCase):
    def test_shared_derivations_split_among_their_checks(self):
        took = {"big": 30.0, "shared": 10.0}
        w = cs.weights({"one": ["big", "shared"], "two": ["shared", "cheap"], "three": []}, took)
        self.assertEqual(w["one"], cs.FLOOR + 30.0 + 5.0)
        self.assertEqual(w["two"], cs.FLOOR + 5.0)
        self.assertEqual(w["three"], cs.FLOOR)


class Plan(unittest.TestCase):
    NAMES = ["heavy-a", "heavy-b", "x1", "x2", "x3", "x4", "unknown"]
    W = {"heavy-a": 100.0, "heavy-b": 90.0, "x1": 10.0, "x2": 10.0, "x3": 10.0, "x4": 10.0}

    def test_every_check_in_exactly_one_shard(self):
        for n in range(1, 9):
            parts = cs.plan(self.NAMES, self.W, n)
            self.assertEqual(len(parts), n)
            flat = [x for p in parts for x in p]
            self.assertEqual(sorted(flat), sorted(self.NAMES))

    def test_long_checks_go_apart(self):
        parts = cs.plan(self.NAMES, self.W, 2)
        self.assertFalse(any("heavy-a" in p and "heavy-b" in p for p in parts))
        self.assertEqual(cs.loads(parts, self.W), [120.0, 111.0])

    def test_least_loaded_shard_takes_the_next(self):
        parts = cs.plan(["a", "b", "c"], {"a": 5.0, "b": 3.0, "c": 3.0}, 2)
        self.assertEqual(parts, [["a"], ["b", "c"]])

    def test_longest_first_whatever_the_names(self):
        parts = cs.plan(["a", "b", "c", "z"], {"z": 10.0, "a": 1.0, "b": 1.0, "c": 1.0}, 2)
        self.assertEqual(parts, [["z"], ["a", "b", "c"]])

    def test_unknown_checks_count_as_default(self):
        parts = cs.plan(["new"], {}, 3)
        self.assertEqual(cs.loads(parts, {}), [cs.DEFAULT, 0.0, 0.0])

    def test_deterministic_and_sorted_within_a_shard(self):
        a = cs.plan(self.NAMES, self.W, 3)
        b = cs.plan(list(reversed(self.NAMES)), self.W, 3)
        self.assertEqual(a, b)
        self.assertTrue(all(p == sorted(p) for p in a))

    def test_refuses_no_shards_and_a_name_twice(self):
        with self.assertRaises(cs.ShardError):
            cs.plan(["a"], {}, 0)
        with self.assertRaises(cs.ShardError):
            cs.plan(["a", "a"], {}, 2)


class Cover(unittest.TestCase):
    def test_a_plan_covers_every_check_once(self):
        for n in range(1, 9):
            self.assertEqual(cs.cover(Plan.NAMES, cs.plan(Plan.NAMES, Plan.W, n)), [])

    def test_a_check_missing_twice_or_unknown_is_named(self):
        bad = cs.cover(["a", "b", "c"], [["a", "b"], ["b", "x"]])
        self.assertIn("b: in shards 0 and 1", bad)
        self.assertIn("c: in no shard", bad)
        self.assertIn("x: not a check", bad)
        self.assertEqual(len(bad), 3)

    def test_the_committed_weights_cover_their_checks(self):
        for system, shards in (("x86_64-linux", 10), ("aarch64-darwin", 7)):
            w = cs.load(os.path.join(HERE, "weights-%s.json" % system))
            names = sorted(w)
            self.assertEqual(cs.cover(names, cs.plan(names, w, shards)), [], system)


class Files(unittest.TestCase):
    def test_the_committed_weight_files_are_sound(self):
        for system in ("x86_64-linux", "aarch64-darwin"):
            path = os.path.join(HERE, "weights-%s.json" % system)
            data = cs.load(path)
            self.assertGreater(len(data), 100, system)
            self.assertIn("release-names-cc-test", data)

    def test_problems_of_a_weight_file(self):
        self.assertEqual(cs.problems({"a": 1, "b": 2.5}), [])
        self.assertTrue(cs.problems([1]))
        self.assertTrue(cs.problems({"b": 1, "a": 2}))
        self.assertTrue(cs.problems({"a": -1}))
        self.assertTrue(cs.problems({"a": "5"}))
        self.assertTrue(cs.problems({"a": True}))


class Cli(unittest.TestCase):
    def run_main(self, argv):
        out, err = io.StringIO(), io.StringIO()
        with redirect_stdout(out), redirect_stderr(err):
            rc = main(argv)
        return rc, out.getvalue(), err.getvalue()

    def test_plan_prints_one_shard_and_all_shards_cover_the_names(self):
        d = tempfile.mkdtemp()
        names = os.path.join(d, "names.json")
        weights = os.path.join(d, "w.json")
        with open(names, "w") as f:
            json.dump(Plan.NAMES, f)
        with open(weights, "w") as f:
            json.dump(dict(sorted(Plan.W.items())), f)
        seen = []
        for i in range(3):
            rc, out, err = self.run_main(["plan", "--weights", weights, "--shards", "3", "--shard", str(i), "--loads", names])
            self.assertEqual(rc, 0)
            self.assertIn("shard minutes", err)
            seen += out.split()
        self.assertEqual(sorted(seen), sorted(Plan.NAMES))
        rc, _, err = self.run_main(["plan", "--weights", weights, "--shards", "3", "--shard", "3", names])
        self.assertEqual(rc, 1)
        with open(weights, "w") as f:
            json.dump({"b": 1, "a": 1}, f)
        rc, _, err = self.run_main(["plan", "--weights", weights, "--shards", "3", "--shard", "0", names])
        self.assertEqual(rc, 1)
        self.assertIn("not sorted", err)

    def test_cover_prints_every_shard_and_fails_on_a_gap(self):
        d = tempfile.mkdtemp()
        names, weights = os.path.join(d, "n.json"), os.path.join(d, "w.json")
        with open(names, "w") as f:
            json.dump(Plan.NAMES, f)
        with open(weights, "w") as f:
            json.dump(dict(sorted(Plan.W.items())), f)
        rc, out, _ = self.run_main(["cover", "--weights", weights, "--shards", "3", names])
        self.assertEqual(rc, 0)
        self.assertIn("shard 2:", out)
        self.assertIn("exactly one of 3 shards", out)
        self.assertEqual(sorted(l.strip() for l in out.splitlines() if l.startswith("  ")), sorted(Plan.NAMES))

    def test_check_names_a_bad_file(self):
        d = tempfile.mkdtemp()
        good, bad = os.path.join(d, "g.json"), os.path.join(d, "b.json")
        with open(good, "w") as f:
            json.dump({"a": 1}, f)
        with open(bad, "w") as f:
            json.dump({"a": -2}, f)
        self.assertEqual(self.run_main(["check", good])[0], 0)
        rc, _, err = self.run_main(["check", good, bad])
        self.assertEqual(rc, 1)
        self.assertIn("b.json: a:", err)


if __name__ == "__main__":
    unittest.main()
