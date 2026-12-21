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


"""The stage lane (ADR 0004) is judged only when named: with no boot named
a log is judged as before the lane existed, and the lane itself is held to
its kernel lines (stage_lines.py) beside its attacks."""

import unittest
from pathlib import Path

from .judge import judge
from .rules import BOOTS, DEFAULT_BOOTS
from .sample import passing
from .sample_stage import STAGE_BROKER, STAGE_LINES

ALL = sorted(BOOTS)
ROOT = Path(__file__).resolve().parents[2]
TWO = "stage lane: the reserve check passed on refusals of the reserve for 2 of its parents ['41', '42', '43'], not 3"


def without_stage():
    """The sample as a log of a boot before the stage lane: no stage line."""
    drop = {f"[ATTACK] {l}\n" for l in STAGE_LINES.splitlines()} | {f"{l}\n" for l in STAGE_BROKER.splitlines()}
    return ["".join(l for l in log.splitlines(keepends=True) if l not in drop) for log in passing()]


def edited(f):
    attest, capsule, linux, lab = passing()
    return [attest, f(capsule), linux, lab]


class Default(unittest.TestCase):
    def test_no_boot_named_judges_every_boot_but_the_stage_lane(self):
        self.assertNotIn("stage", DEFAULT_BOOTS)
        self.assertEqual(judge(without_stage()).boots, sorted(DEFAULT_BOOTS))
        self.assertEqual(judge(without_stage()).bad, [])

    def test_a_log_with_no_stage_line_fails_the_stage_lane(self):
        bad = judge(without_stage(), ALL).bad
        self.assertIn("stage-broker-kill: never attempted", bad)
        self.assertIn("stage lane: no [STAGE] idle line: the books never said they emptied", bad)


class Lane(unittest.TestCase):
    def test_the_sample_passes_the_stage_lane(self):
        self.assertEqual(judge(passing(), ALL).bad, [])

    def test_an_orphan_that_prints_nothing_fails(self):
        bad = judge(edited(lambda t: t.replace("[STAGE] orphan pid=33\n", "")), ALL).bad
        self.assertTrue(any("no [STAGE] orphan pid=33 after the installer was killed" in b for b in bad), bad)

    def test_a_drain_that_never_empties_the_books_fails(self):
        cut = "[STAGE] idle free=249980 low=233150 entries=0 lost=0\n"
        bad = judge(edited(lambda t: t.replace(cut, "")), ALL).bad
        self.assertIn("stage lane: no [STAGE] idle line after the orphan: the drain never emptied the books", bad)

    def test_a_low_water_under_the_reserve_or_a_lost_frame_fails(self):
        low = judge(edited(lambda t: t.replace("low=233150", "low=4000")), ALL).bad
        self.assertIn("stage lane: the low water 4000 fell under the reserve 4096", low)
        lost = judge(edited(lambda t: t.replace("lost=0\n[ATTACK-NOTE]", "lost=8\n[ATTACK-NOTE]")), ALL).bad
        self.assertTrue(any(b.startswith("stage lane: a frame lost:") for b in lost), lost)

    def test_an_address_on_a_stage_line_or_a_reserve_not_said_fails(self):
        addr = judge(edited(lambda t: t.replace("orphan pid=33", "orphan pid=33 run=0x1000")), ALL).bad
        self.assertTrue(any("a physical address on a stage line" in b for b in addr), addr)
        said = judge(edited(lambda t: t.replace("[STAGE] promise refused pages=4096 parent=42\n", "")), ALL).bad
        self.assertIn(TWO, said)

    def test_an_orphan_of_another_pid_than_the_installer_fails(self):
        bad = judge(edited(lambda t: t.replace("[STAGE] orphan pid=33", "[STAGE] orphan pid=34")), ALL).bad
        self.assertIn("stage lane: no [STAGE] orphan pid=33 after the installer was killed: "
                      "its entry was never orphaned", bad)

    def test_a_reserve_refusal_before_the_loads_began_is_not_counted(self):
        def early(t):
            t = t.replace("[STAGE] promise refused pages=4096 parent=42\n", "")
            return "[STAGE] promise refused pages=4096 parent=42\n" + t
        self.assertIn(TWO, judge(edited(early), ALL).bad)

    def test_the_reserve_check_names_the_pids_the_lane_reads(self):
        check = (ROOT / "userland/capsule_spawn_proof/src/stage_reserve.rs").read_text()
        self.assertIn('println!("[ATTACK-NOTE] stage-reserve: loads begin pids={},{a},{b}", my_tid());', check)
        self.assertIn("let [a, b] = children.each_ref().map(Child::id);", check)

    def test_a_reserve_refusal_of_another_process_is_not_counted(self):
        other = judge(edited(lambda t: t.replace("parent=42", "parent=77")), ALL).bad
        self.assertIn(TWO, other)
        twice = judge(edited(lambda t: t.replace("parent=42", "parent=43")), ALL).bad
        self.assertIn(TWO, twice)

    def test_the_default_ignores_what_the_stage_lane_lacks(self):
        self.assertEqual(judge(edited(lambda t: t.replace("[STAGE] orphan pid=33\n", ""))).bad, [])


if __name__ == "__main__":
    unittest.main()
