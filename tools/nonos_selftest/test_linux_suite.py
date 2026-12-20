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

"""When the Linux boot may end, held to the suite it boots: every probe
that prints an attack line has finished, and those probes run before every
other one. Both are read from userland/linux_guests, so a probe added,
renamed or moved behind a long one fails here, not on a booted run."""

import os
import re
import sys
import unittest
from pathlib import Path

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))

from nonos_selftest import linux_lane  # noqa: E402

GUESTS = Path(__file__).resolve().parent.parent.parent / "userland/linux_guests/src"


def attack_guests():
    """The guests attack_line.rs maps to an attack."""
    body = (GUESTS / "attack_line.rs").read_text()
    return {g for arm in re.findall(r'^\s*((?:"\w+"\s*\|?\s*)+)=> Some\(', body, re.M)
            for g in re.findall(r'"(\w+)"', arm)}


def suite_order():
    """The probes of /bin/suite, in the order it runs them."""
    body = (GUESTS / "bin/suite.rs").read_text()
    return re.findall(r'^\s*\("(\w+)", ', body, re.M)


def ended(body):
    return all(re.search(p, body) for p in linux_lane.until())


class Order(unittest.TestCase):
    def test_the_lane_waits_for_every_attack_probe_the_suite_runs(self):
        order = suite_order()
        self.assertEqual(list(linux_lane.GUESTS), [g for g in order if g in attack_guests()])

    def test_every_attack_probe_runs_before_every_other_probe(self):
        order = suite_order()
        attacks = [i for i, g in enumerate(order) if g in linux_lane.GUESTS]
        self.assertEqual(attacks, list(range(len(attacks))), order)


class End(unittest.TestCase):
    FIRST = ("[ATTACK] linux-raw-syscall refused: native x, errno 38\n"
             "[ATTACK] linux-foreign-memory refused: bounds x, errno 14\n"
             "[ATTACK] linux-fs-escape refused: fs .. past the root, errno 2\n")

    def test_the_first_line_of_each_attack_is_not_the_end(self):
        self.assertFalse(ended(self.FIRST))

    def test_the_end_is_every_attack_probes_summary_held_or_broken(self):
        done = "".join(f"[GUEST] {g} held: 4 tried, 0 escaped\n" for g in linux_lane.GUESTS)
        self.assertTrue(ended(self.FIRST + done))
        self.assertTrue(ended(done.replace("separation held: 4 tried, 0", "separation BROKEN: 4 tried, 1")))
        self.assertFalse(ended(done.replace("[GUEST] proc held", "[GUEST] proc start")))


if __name__ == "__main__":
    unittest.main()
