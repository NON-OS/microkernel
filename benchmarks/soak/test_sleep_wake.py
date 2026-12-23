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
"""The sleep and wake loop without a guest: every line a step the soak
takes, every until with its seconds, and every line it waits for one the
shell prints: the sleep notice, the lock coming up and going, and the
[LOG] copy only a focused Terminal that took the keys can give."""

import os
import re
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.normpath(os.path.join(HERE, "..", ".."))
SHELL = os.path.join(ROOT, "userland", "capsule_desktop_shell", "src")
KINDS = {"key", "type", "wait", "until", "shot"}


def steps():
    with open(os.path.join(HERE, "sleep-wake.steps")) as f:
        return [l.strip() for l in f if l.strip() and not l.startswith("#")]


def said(path):
    with open(os.path.join(SHELL, path)) as f:
        return re.findall(r'b"(\[SHELL\][^"\\]*)\\n"', f.read())


class SleepWake(unittest.TestCase):
    def test_every_line_is_a_step_and_every_until_has_its_seconds(self):
        for s in steps():
            kind, _, arg = s.partition(":")
            self.assertIn(kind, KINDS, s)
            if kind == "until":
                self.assertRegex(arg, r".+:\d+$", s)

    def test_each_cycle_sleeps_locks_wakes_and_types(self):
        kinds = [s.partition(":")[0] + ":" + s.partition(":")[2] for s in steps()]
        order = ["key:sleep", "key:meta_l+l", "type:libctest1", "type:log unlocked"]
        at = [kinds.index(k) for k in order]
        self.assertEqual(at, sorted(at))

    def test_it_waits_only_for_lines_the_shell_prints(self):
        printed = said("state/system_key.rs") + said("state/lock/words.rs")
        for s in steps():
            kind, _, arg = s.partition(":")
            if kind != "until":
                continue
            text = arg.rsplit(":", 1)[0]
            base = text.removeprefix("[LOG] ")
            self.assertIn(base, printed, s)


if __name__ == "__main__":
    unittest.main()
