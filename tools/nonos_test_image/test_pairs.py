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
"""The pair rows (pairs.py): the table is read and held to its keys, every
row of it names a walk and a bound, and a walk that fails, passes its
bound or has no steps yet fails by that name, with what each machine said
last."""

import re
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent.parent))

from nonos_test_image import pairs  # noqa: E402

ROOT = Path(__file__).resolve().parent.parent.parent

ROW = '[[pair]]\nid = "p"\nsteps = "x/p.steps"\nseconds = 60\n'


class Clock:
    def __init__(self):
        self.now = 100.0

    def time(self):
        return self.now


class Load(unittest.TestCase):
    def test_the_table_of_the_tree_reads(self):
        rows = pairs.load((ROOT / pairs.REGISTRY).read_text())
        self.assertIn("simplex-pair", [r.id for r in rows])
        kept = [r for r in rows if r.id == "simplex-kept-chat"]
        self.assertEqual(kept[0].kept, ("b",))
        for r in rows:
            self.assertTrue(r.steps.endswith(".steps"), r.id)

    def test_a_row_is_held_to_its_keys(self):
        for text, says in [
            (ROW + 'color = "red"\n', "no such key 'color'"),
            (ROW.replace('id = "p"', 'id = ""'), "an id of its own"),
            (ROW + ROW, "an id of its own"),
            (ROW.replace("p.steps", "p.txt"), "a .steps file"),
            (ROW.replace("60", "0"), "seconds is its bound"),
            (ROW.replace("60", "true"), "seconds is its bound"),
            (ROW + 'machine = "--stick"\n', "machine is a list"),
            (ROW + 'kept = ["c"]\n', "kept names sides"),
            (ROW + 'kept = ["b", "b"]\n', "kept names sides"),
            ("[[pair]\n", "pairs.toml"),
        ]:
            with self.assertRaises(ValueError) as e:
                pairs.load(text)
            self.assertIn(says, str(e.exception), text)

    def test_the_command_names_the_walk_its_machine_and_its_kept_sides(self):
        p = pairs.Pair("p", "x/p.steps", 60, ("--stick", "--fresh"), ("b",))
        self.assertEqual(pairs.command(p, "img", "out/p"), [
            "python3", "tools/nonos-drive-pair", "--image", "img", "--out", "out/p", "--steps", "x/p.steps",
            "--qemu-arg=--stick", "--qemu-arg=--fresh", "--kept", "b"])

    def test_nonos_drive_pair_reads_the_command_of_every_pair_of_the_registry(self):
        root = Path(__file__).resolve().parents[2]
        for p in pairs.load((root / "tools/nonos_test_image/pairs.toml").read_text()):
            # --help ends the program once every argument before it is read.
            argv = [sys.executable, *pairs.command(p, "img", "out")[1:], "--help"]
            done = subprocess.run(argv, cwd=root, capture_output=True, text=True, timeout=120)
            self.assertEqual((done.returncode, done.stderr), (0, ""), p.id)


class Walk(unittest.TestCase):
    def setUp(self):
        self.root = Path(tempfile.mkdtemp())
        (self.root / "x").mkdir()
        (self.root / "x/p.steps").write_text("a:key:ret\n")
        self.out = Path(tempfile.mkdtemp())
        self.pair = pairs.Pair("p", "x/p.steps", 60, (), ("b",))
        self.clock = Clock()

    def logs(self, folder):
        for side, text in (("a", "boot\n[SIMPLEX] sent hello\n"), ("b", "first\n")):
            (folder / side).mkdir(parents=True, exist_ok=True)
            (folder / side / "serial.log").write_text(text)
        (folder / "b" / "serial-2.log").write_text("again\n[SIMPLEX] read \x1b[1mhello\n")

    def call(self, status, said):
        def run(argv, cwd, secs):
            self.assertEqual(secs, 60)
            self.logs(Path(argv[argv.index("--out") + 1]))
            self.clock.now += 42.5
            return status, said
        return run

    def test_a_walk_that_passes_records_its_seconds_and_what_each_machine_said_last(self):
        rec = pairs.walk_one(self.pair, self.root, "img", self.out, self.call(0, "nonos-drive-pair: every step happened\n"), self.clock)
        self.assertEqual((rec["status"], rec["seconds"], rec["reason"]), ("pass", 42.5, ""))
        self.assertEqual(rec["sides"]["a"]["serial"][-1], "[SIMPLEX] sent hello")
        self.assertEqual(rec["sides"]["b"]["serial"][-1], "[SIMPLEX] read [1mhello", "the last boot, control bytes out")
        self.assertEqual(rec["sides"]["b"]["logs"], ["serial-2.log", "serial.log"])
        self.assertTrue((self.out / "p" / "walk.log").is_file())

    def test_the_seconds_of_the_rig_over_tor_are_recorded(self):
        said = ("nonos-drive-pair: the rig over Tor: bootstrap 21.4 s, descriptor 48.0 s, first connection 9.1 s\n"
                "nonos-drive-pair: every step happened\n")
        rec = pairs.walk_one(self.pair, self.root, "img", self.out, self.call(0, said), self.clock)
        self.assertEqual(rec["rig"], {"bootstrap": 21.4, "descriptor": 48.0, "first": 9.1})

    def test_tor_out_of_reach_ends_the_walk_by_that_name_and_no_rig_seconds(self):
        said = ("nonos-drive-pair: Tor cannot be reached from this machine: its bootstrap stopped at 14% "
                "(Handshaking with a relay) in 300 s\n")
        rec = pairs.walk_one(self.pair, self.root, "img", self.out, self.call(1, said), self.clock)
        self.assertEqual(rec["status"], "fail")
        self.assertTrue(rec["reason"].startswith("Tor cannot be reached from this machine"), rec["reason"])
        self.assertIsNone(rec["rig"])

    def test_a_walk_that_fails_says_why_by_the_name_the_walk_gave(self):
        said = "  a: grab LINK: NOT SEEN\nnonos-drive-pair: a: step 3: grab LINK: no line matched in 600 s\n"
        rec = pairs.walk_one(self.pair, self.root, "img", self.out, self.call(1, said), self.clock)
        self.assertEqual((rec["status"], rec["reason"]), ("fail", "a: step 3: grab LINK: no line matched in 600 s"))

    def test_a_walk_that_says_nothing_of_its_end_is_said_so(self):
        rec = pairs.walk_one(self.pair, self.root, "img", self.out, self.call(1, "Traceback\n"), self.clock)
        self.assertEqual(rec["reason"], "nonos-drive-pair said nothing of how it ended")

    def test_a_walk_past_its_bound_is_ended_and_fails_by_that_name(self):
        def run(argv, cwd, secs):
            self.clock.now += secs
            raise TimeoutError("== part of the walk")
        rec = pairs.walk_one(self.pair, self.root, "img", self.out, run, self.clock)
        self.assertEqual((rec["status"], rec["reason"]), ("fail", "it passed its bound of 60 s and was ended"))
        self.assertEqual(rec["seconds"], 60.0)

    def test_a_row_whose_steps_are_not_written_yet_fails_by_that_name_and_boots_nothing(self):
        p = pairs.Pair("q", "x/none.steps", 60, (), ())
        rec = pairs.walk_one(p, self.root, "img", self.out, lambda *a: self.fail("booted"), self.clock)
        self.assertEqual(rec["status"], "fail")
        self.assertIn("its steps file x/none.steps is not there", rec["reason"])

    def test_the_table_has_a_row_a_pair(self):
        rec = pairs.walk_one(self.pair, self.root, "img", self.out, self.call(0, ""), self.clock)
        self.assertIn("| p | pass | 42.5 | 60 |", pairs.table([rec]))


class Workflow(unittest.TestCase):
    """The pairs job of ci-test-rows walks every pair of the table, each to
    within a step that outlasts its bound, in a job that outlasts the step."""

    def job(self):
        text = (ROOT / ".github/workflows/ci-test-rows.yml").read_text()
        start = text.index("\n  pairs:\n")
        end = text.index("\n\n  ", start + 1)
        return text[start:end]

    def test_the_job_walks_each_pair_of_the_table_once(self):
        ids = re.search(r"\n {8}pair: \[([^\]]*)\]", self.job()).group(1).split(",")
        rows = pairs.load((ROOT / pairs.REGISTRY).read_text())
        self.assertEqual([i.strip() for i in ids], [r.id for r in rows])

    def test_the_walk_outlasts_every_bound_and_the_job_outlasts_the_walk(self):
        job = self.job()
        whole = int(re.search(r"\n {4}timeout-minutes: (\d+)", job).group(1))
        walk = int(re.search(r"- name: Walk .*\n {8}timeout-minutes: (\d+)", job).group(1))
        rows = pairs.load((ROOT / pairs.REGISTRY).read_text())
        for r in rows:
            self.assertGreater(walk * 60, r.seconds, r.id)
        self.assertGreater(whole, walk)


if __name__ == "__main__":
    unittest.main()
