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

"""The Terminal opens by itself once a person is past the lock screen
(userland/capsule_desktop_shell/src/server/terminal_reach.rs). Its open line
can so be on serial before Ctrl+Alt+T is pressed, and a steps file that reads
only what is printed from the key on would wait for a line already said.
"""

import unittest

from nonos_drive.test_steps_files import ROOT, steps, steps_files

CHORD = "key:ctrl+alt+t"
OPEN = "[APP] Terminal: window open at"


def missed(lines):
    """The steps that wait, from the first chord on, for the open line alone."""
    if CHORD not in lines:
        return []
    after = lines[lines.index(CHORD) + 1:][:1]
    return [s for s in after if s.startswith((f"then:{OPEN}", f"until:{OPEN}", f"after:{OPEN}"))]


class LoginTerminal(unittest.TestCase):
    def test_no_walk_waits_for_an_open_line_the_login_already_said(self):
        files = steps_files() + sorted((ROOT / "benchmarks").rglob("*.steps"))
        self.assertGreater(sum(CHORD in steps(p) for p in files), 60)
        self.assertEqual({str(p): missed(steps(p)) for p in files if missed(steps(p))}, {})

    def test_the_wait_from_the_key_on_is_the_one_found(self):
        self.assertEqual(missed([CHORD, f"then:{OPEN}:120"]), [f"then:{OPEN}:120"])
        self.assertEqual(missed([CHORD, f"logged:{OPEN}:120"]), [])
        self.assertEqual(missed([CHORD, "then:[APP] Terminal: window raised:60"]), [])


if __name__ == "__main__":
    unittest.main()
