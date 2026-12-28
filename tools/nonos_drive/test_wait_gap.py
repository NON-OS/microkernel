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

"""An until: step reads only what is printed once it begins (step.py). Right
behind another wait, or behind a device taken away, the line it looks for can
be printed in the moment between the two: a card that has its lease before
the walk has read that its link is up. There a walk says then:, which reads
from where the step before began, or logged:, which reads the whole boot."""

import unittest

from nonos_drive.test_steps_files import MEDIA_SCENES, ROOT, steps, steps_files

BEFORE = ("until", "then", "after", "logged", "upto", "shot", "link", "plug", "unplug",
          "wait", "pause")


def gaps(lines):
    """The until: steps that begin right behind a step of BEFORE."""
    return [b for a, b in zip(lines, lines[1:]) if b.startswith("until:") and a.partition(":")[0] in BEFORE]


class WaitGap(unittest.TestCase):
    def test_no_walk_loses_a_line_between_two_waits(self):
        files = [p for p in steps_files() if MEDIA_SCENES not in p.parents]
        files += sorted((ROOT / "benchmarks").rglob("*.steps"))
        self.assertEqual({str(p): gaps(steps(p)) for p in files if gaps(steps(p))}, {})

    def test_the_gap_is_found_and_its_two_cures_pass(self):
        self.assertEqual(gaps(["until:link up:9", "until:lease:9"]), ["until:lease:9"])
        self.assertEqual(gaps(["until:link up:9", "then:lease:9", "logged:lease:9"]), [])
        self.assertEqual(gaps(["key:ret", "until:lease:9"]), [])


if __name__ == "__main__":
    unittest.main()
