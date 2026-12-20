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

"""A Linux boot that ended before its suite printed every escape: each
attack it never showed fails the run by name, and its matrix row is not
proven. The recorded S2 run reached its bound with none of the three
printed; a run that printed one or two is held the same way."""

import os
import tempfile
import unittest

from .judge import judge
from .rules import BOOTS, ROWS
from .test_cli import run

LINUX = BOOTS["linux"]


def printed(names):
    return "".join(f"[ATTACK] {a} refused: errno -38\n" for a in names)


class Unattempted(unittest.TestCase):
    def test_each_missing_escape_fails_by_name(self):
        for missing in LINUX:
            r = judge([printed(a for a in LINUX if a != missing)], ["linux"])
            self.assertEqual([b for b in r.bad if "never attempted" in b], [f"{missing}: never attempted"])
            self.assertEqual([row for row, gap in r.rows if gap], [row for row, name, _ in ROWS if name == missing])

    def test_a_boot_that_printed_none_names_all_three(self):
        bad = judge(["Booting NONOS serial console in QEMU...\n"], ["linux"]).bad
        self.assertEqual([b for b in bad if "never attempted" in b], [f"{a}: never attempted" for a in LINUX])


class Command(unittest.TestCase):
    def test_the_command_exits_1_and_names_the_row(self):
        with tempfile.TemporaryDirectory() as d:
            log = os.path.join(d, "linux.log")
            with open(log, "w") as f:
                f.write(printed(LINUX[:2]))
            rc, out = run("--log", log, "--boot", "linux")
        self.assertEqual(rc, 1, out)
        self.assertIn(f"FAIL {LINUX[2]}: never attempted", out)
        self.assertIn("row personality escape: raw syscall: NOT proven", out)


if __name__ == "__main__":
    unittest.main()
