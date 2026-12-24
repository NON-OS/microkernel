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

"""keep: what makes each mode pass, read from the logs and the disk count;
the steps of both modes are steps the runner knows, set the marker only in
the file, walk setup as the zero-state walk does, and differ in the mode
alone; the second boot prints the words the check reads."""

import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))

from nonos_zero_state import keep  # noqa: E402

KNOWN = ("wait", "shot", "key", "type", "until")


def steps(name):
    text = (keep.STEPS / name).read_text()
    return [s.strip() for s in text.splitlines() if s.strip() and not s.startswith("#")]


class Verdicts(unittest.TestCase):
    def result(self, kept, serial1, hits, serial2):
        return {what: bool(got) == want for what, got, want in
                keep.verdicts(kept, serial1, hits, serial2, "zqabc")}

    def test_an_amnesic_boot_passes_on_refusal_no_copy_and_no_file(self):
        r = self.result(False, keep.REFUSED + " (pid 9)", 0, "[KEEP-CHECK] absent")
        self.assertTrue(all(r.values()), r)

    def test_a_boot_that_keeps_passes_on_a_copy_read_back(self):
        r = self.result(True, "[VFSD] packages staged", 1, "[KEEP-CHECK] zqabc")
        self.assertTrue(all(r.values()), r)

    def test_each_thing_that_can_go_wrong_fails(self):
        self.assertFalse(all(self.result(False, "", 0, "[KEEP-CHECK] absent").values()),
                         "an amnesic keep not refused")
        self.assertFalse(all(self.result(False, keep.REFUSED, 2, "[KEEP-CHECK] absent").values()),
                         "an amnesic boot that left the file on the disk")
        self.assertFalse(all(self.result(False, keep.REFUSED, 0, "[KEEP-CHECK] zqabc").values()),
                         "an amnesic boot whose next boot reads the file")
        self.assertFalse(all(self.result(True, keep.REFUSED, 1, "[KEEP-CHECK] zqabc").values()),
                         "a keeping boot that refused the keep")
        self.assertFalse(all(self.result(True, "", 0, "[KEEP-CHECK] zqabc").values()),
                         "a keeping boot that left no copy")
        self.assertFalse(all(self.result(True, "", 1, "Traceback").values()),
                         "a next boot that could not read the file")


class Steps(unittest.TestCase):
    def test_every_step_is_one_the_runner_knows(self):
        for a, b, _ in keep.MODES.values():
            for name in (a, b, "off.steps"):
                for s in steps(name):
                    self.assertIn(s.partition(":")[0], KNOWN, f"{name}: {s}")

    def test_the_marker_is_set_only_in_the_file(self):
        for a, b, _ in keep.MODES.values():
            marked = [s for s in steps(a) if "{secret}" in s]
            self.assertEqual(marked, ["type:echo {secret} > /docs/keep-check"], a)
            self.assertFalse([s for s in steps(b) if "{secret}" in s], b)
            self.assertIn("type:nox keep /docs/keep-check", steps(a))

    def test_the_modes_differ_in_the_mode_alone(self):
        amnesic, kept = steps("keep-amnesic-a.steps"), steps("keep-kept-a.steps")
        self.assertEqual([s for s in kept if s not in ("key:end", "wait:10")], amnesic)
        self.assertLess(kept.index("key:end"), kept.index("shot:mode"))

    def test_setup_is_walked_with_the_enters_of_the_zero_state_walk(self):
        zs = [s for s in steps("setup.steps") if s == "key:ret"]
        for name in ("keep-amnesic-a.steps", "keep-kept-a.steps", "keep-amnesic-b.steps"):
            walk = steps(name)
            before_desktop = walk[:walk.index("until:name=desktop_shell:1800")]
            self.assertEqual(len([s for s in before_desktop if s == "key:ret"]), len(zs) - 1, name)

    def test_the_next_boot_prints_the_words_the_check_reads(self):
        for _, b, _ in keep.MODES.values():
            read = [s for s in steps(b) if s.startswith("type:cpython")]
            self.assertEqual(len(read), 1, b)
            self.assertIn("print('[KEEP-CHECK]'", read[0])
            self.assertIn("'absent'", read[0])
        self.assertEqual(keep.READ, "[KEEP-CHECK] ")


if __name__ == "__main__":
    unittest.main()
