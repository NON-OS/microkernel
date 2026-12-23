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
"""The budget measuring, judging and one-file edit, on host commands."""

import os
import shutil
import sys
import tempfile
import unittest
from unittest import mock

from nonos_build_budget import budget, measure, tree

GIB = budget.GIB


def rec(seconds, gib, rc=0, over=False):
    return {"seconds": seconds, "peak_bytes": int(gib * GIB), "returncode": rc, "over_memory": over}


LIMITS = {"clean": {"seconds": 100, "peak_gib": 6}, "incremental": {"seconds": 10, "peak_gib": 6}}


class Measure(unittest.TestCase):
    def test_a_command_is_timed_and_its_tree_counted(self):
        r = measure.run([sys.executable, "-c", "import time; b = bytearray(64 << 20); time.sleep(0.5)"], every=0.05)
        self.assertEqual(r["returncode"], 0)
        self.assertGreaterEqual(r["seconds"], 0.5)
        self.assertGreater(r["peak_bytes"], 64 << 20)

    def test_a_child_of_a_child_is_counted(self):
        inner = "import time; b = bytearray(48 << 20); time.sleep(0.5)"
        outer = f"import subprocess, sys; subprocess.run([sys.executable, '-c', {inner!r}])"
        r = measure.run([sys.executable, "-c", outer], every=0.05)
        self.assertGreater(r["peak_bytes"], 48 << 20)

    @unittest.skipUnless(shutil.which("ps"), "ps tells it where there is no /proc")
    def test_without_proc_ps_tells_the_same_tree(self):
        with mock.patch("os.path.isdir", return_value=False), mock.patch.object(tree, "from_proc", side_effect=OSError):
            by_ps = tree.tree_rss(os.getpid(), uids=set())
        self.assertLess(abs(by_ps - tree.tree_rss(os.getpid(), uids=set())), 32 << 20)
        self.assertGreater(by_ps, 1 << 20)

    def test_the_build_users_of_linux_and_macos_are_known(self):
        users = [mock.Mock(pw_name=n, pw_uid=i) for i, n in enumerate(("root", "nixbld1", "_nixbld12", "nix"))]
        with mock.patch("pwd.getpwall", return_value=users):
            self.assertEqual(tree.build_uids(), {1, 2})

    def test_past_the_cap_it_is_stopped(self):
        r = measure.run([sys.executable, "-c", "import time; b = bytearray(96 << 20); time.sleep(30)"],
                        mem_cap=32 << 20, every=0.05)
        self.assertTrue(r["over_memory"])
        self.assertLess(r["seconds"], 10)

    def test_cores_limit_where_it_runs(self):
        r = measure.run([sys.executable, "-c", "import os, sys; sys.exit(len(os.sched_getaffinity(0)))"], cores=1)
        self.assertEqual(r["returncode"], 1)


    def test_the_disk_a_command_fills_is_counted(self):
        with tempfile.TemporaryDirectory() as d:
            got = measure.run(["sh", "-c", f"head -c 33554432 /dev/zero > {d}/f; sleep 0.5"], disk=[d])
        self.assertGreaterEqual(got["disk_bytes"], 30 << 20)


class Judge(unittest.TestCase):
    def test_within_says_nothing(self):
        self.assertEqual(budget.judge({"clean": rec(50, 2), "incremental": rec(5, 1)}, LIMITS), [])

    def test_each_way_past_is_named(self):
        got = budget.judge({"clean": rec(150, 7), "incremental": rec(5, 1, over=True)}, LIMITS)
        self.assertEqual(len(got), 3, got)
        self.assertIn("150 s, limit 100 s", got[0])
        self.assertIn("ran out of memory", got[2])

    def test_disk_past_its_limit_is_named(self):
        r = {"clean": {**rec(1, 1), "disk_bytes": 31 * 10**9}}
        self.assertEqual(budget.judge(r, {"clean": {"seconds": 9, "peak_gib": 8, "disk_gb": 30}}),
                         ["clean: disk 31.0 GB, limit 30 GB"])

    def test_a_phase_not_measured_fails(self):
        self.assertEqual(budget.judge({"clean": rec(1, 1)}, LIMITS), ["incremental: not measured"])

    def test_a_failed_build_fails_however_fast(self):
        self.assertIn("exited 2", budget.judge({"clean": rec(1, 1, rc=2), "incremental": rec(1, 1)}, LIMITS)[0])


class Phase(unittest.TestCase):
    def test_the_touched_file_is_changed_then_put_back(self):
        with tempfile.TemporaryDirectory() as d:
            path = os.path.join(d, "main.rs")
            with open(path, "w") as f:
                f.write("fn main() {}\n")
            seen = []

            def runner(cmd, cores, mem_cap, disk):
                with open(path) as f:
                    seen.append(f.read())
                raise RuntimeError("the build broke")

            with self.assertRaises(RuntimeError):
                budget.run_phase({"touch": "{dir}/main.rs", "run": ["x"]}, {"dir": d}, 4, 1, runner=runner)
            self.assertIn("build-budget", seen[0])
            with open(path) as f:
                self.assertEqual(f.read(), "fn main() {}\n")

    def test_the_table_has_each_phase(self):
        t = budget.table({"clean": rec(4928, 9)}, {"clean": rec(900, 5)})
        self.assertIn("| clean | 4928 s, 9.00 GiB | 900 s, 5.00 GiB |", t)
        self.assertIn("| warm | - | - |", t)


if __name__ == "__main__":
    unittest.main()
