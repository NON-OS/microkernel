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

"""The time line a boot prints as it runs (marks.py), on a fake clock, and
through watch.run with a stand-in command; nothing here boots."""

import os
import sys
import tempfile
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.dirname(HERE))

from nonos_selftest import marks, watch  # noqa: E402

watch.POLL = 0.05


class Clock:
    def __init__(self):
        self.now = 100.0

    def __call__(self):
        return self.now


class Marks(unittest.TestCase):
    def setUp(self):
        self.clock, self.said = Clock(), []
        self.mark = marks.Marks("linux", self.clock, self.said.append)

    def test_nothing_is_said_before_the_first_line(self):
        self.clock.now += 50
        self.mark("")
        self.mark("  \n")
        self.assertEqual(self.said, [])

    def test_the_first_line_and_each_attack_once_in_seconds_from_the_start(self):
        self.clock.now += 412
        self.mark("UEFI firmware\n")
        self.clock.now += 300
        self.mark("UEFI firmware\n[ATTACK] linux-fs-escape refused: errno -2\n")
        self.clock.now += 9
        self.mark("UEFI firmware\n[ATTACK] linux-fs-escape refused: errno -2\n"
                  "[ATTACK] linux-fs-escape refused: again\n[ATTACK] linux-raw-syscall ESCAPED: x\n")
        self.assertEqual(self.said, ["selftest: linux: first serial line after 412 s",
                                     "selftest: linux: linux-fs-escape after 712 s",
                                     "selftest: linux: linux-raw-syscall after 721 s"])

    def test_a_line_that_is_no_verdict_is_no_mark(self):
        self.mark("[ATTACK-START] capsule pid 4\n[ATTACK] linux-fs-esc\n")
        self.assertEqual(self.said, ["selftest: linux: first serial line after 0 s"])


class Watched(unittest.TestCase):
    def test_lines_written_just_before_the_command_exits_are_marked(self):
        with tempfile.TemporaryDirectory() as d:
            log, said = os.path.join(d, "attest.log"), []
            body = f"open({log!r},'w').write('[ATTACK] trailer-flip refused: code 7\\n')"
            how = watch.run([sys.executable, "-c", body], log, [], 0, 30,
                            mark=marks.Marks("attest", say=said.append))
        self.assertEqual(how, "exited 0")
        self.assertEqual([s.rsplit(" after ", 1)[0] for s in said],
                         ["selftest: attest: first serial line", "selftest: attest: trailer-flip"])


if __name__ == "__main__":
    unittest.main()
