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
"""The NONOS walk against a fake guest on a virtual clock: an app is timed
from its Return to the first frame line it says after it, never one an
earlier open left nor one later than OPEN_S; it is ended by its service
name and seen closed before the next; an app that never says its first
frame, or a window that never closes, stops the walk there; and every app
the walk opens is one the launcher lists, under the label its close line
carries. The app-open row of the test image is the shared walk to the
console and then the same opens and closes.

    python3 -m unittest benchmarks/app-start/test_nonos.py"""

import os
import sys
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

import nonos  # noqa: E402

HERE = os.path.dirname(os.path.abspath(__file__))
TABLE = os.path.join(HERE, "..", "..", "userland", "capsule_desktop_shell", "src", "state", "apps", "table.rs")


class Guest:
    """A console: a Return after `type:NAME` says the first frame of NAME
    `lag` seconds later, and after `/app.SERVICE` found in
    Processes its close line once `kk` is typed; Escape closes Processes."""

    def __init__(self, lag=0.5, deaf=(), stuck=()):
        self.t, self.log, self.typed, self.sent = 0.0, "", "", []
        self.lag, self.deaf, self.stuck, self.due = lag, deaf, stuck, []
        self.front, self.found = False, None

    def clock(self):
        return self.t

    def sleep(self, s):
        self.t += s
        for at, line in [d for d in self.due if d[0] <= self.t]:
            self.log += line
            self.due.remove((at, line))

    def serial(self):
        return self.log

    def step(self, s):
        self.sent.append(s)
        kind, _, arg = s.partition(":")
        if s == "type:kk" and self.front and self.found:
            self.close(self.found[1])
        elif kind == "type":
            self.typed = arg
        elif s == "key:ret":
            app = next((a for a in nonos.APPS if self.typed == a[1]), None)
            if app and app[1] not in self.deaf:
                self.due.append((self.t + self.lag, f"[APP] {app[2]}: first frame at 800x600\n"))
                self.front = self.front or app[4] == nonos.PROCESSES
            if self.front and self.typed.startswith("/app."):
                self.found = next(a for a in nonos.APPS if a[4] == self.typed[len("/app."):])
        elif s == "key:ctrl+alt+esc":
            self.front = True
        elif s == "key:esc" and self.front:
            self.close("processes")
            self.front, self.found = False, None
        elif s == "key:ctrl+alt+t":
            self.front = False

    def close(self, name):
        if name not in self.stuck:
            shown = next(a[3] for a in nonos.APPS if a[1] == name)
            self.due.append((self.t + 0.2, f"[WIN-CLOSE] {shown} closed: pid 9 window 2\n"))


def walk(g, apps=nonos.APPS):
    return nonos.walk(g.step, g.serial, apps, g.clock, g.sleep)


class Walk(unittest.TestCase):
    def test_every_app_is_timed_from_its_return(self):
        g = Guest(lag=0.5)
        g.log = "".join(f"[APP] {a[2]}: first frame at 1x1\n" for a in nonos.APPS)
        figures, stopped = walk(g)
        self.assertIsNone(stopped)
        self.assertEqual([l for l, _ in figures], [a[0] for a in nonos.APPS])
        for _, s in figures:
            self.assertAlmostEqual(s, 0.5, delta=2 * nonos.POLL_S)

    def test_each_app_is_ended_by_its_service_before_the_next(self):
        g = Guest()
        walk(g, nonos.APPS[:2])
        sent = [s for s in g.sent if not s.startswith("wait:")]
        self.assertEqual(sent[:9], ["type:files", "key:ret", "key:ctrl+alt+esc", "type:/app.file_manager",
                                    "key:ret", "type:kk", "key:esc", "key:ctrl+alt+t", "type:editor"])

    def test_processes_is_closed_from_its_own_window(self):
        g = Guest()
        walk(g, [a for a in nonos.APPS if a[4] == nonos.PROCESSES])
        sent = [s for s in g.sent if not s.startswith("wait:")]
        self.assertEqual(sent, ["type:processes", "key:ret", "key:esc", "key:ctrl+alt+t"])

    def test_an_app_that_never_draws_stops_the_walk(self):
        figures, stopped = walk(Guest(deaf=("settings",)))
        self.assertEqual((len(figures), stopped), (3, "Settings"))

    def test_a_first_frame_after_the_limit_is_too_late(self):
        self.assertEqual(walk(Guest(lag=nonos.OPEN_S + 1)), ([], "Files"))

    def test_a_window_that_never_closes_stops_the_walk(self):
        self.assertEqual(walk(Guest(stuck=("files",)))[1], "Files, its close")

    def test_the_row_is_the_shared_walk_then_the_same_opens(self):
        def steps(name):
            with open(os.path.join(HERE, name)) as f:
                return [l.strip() for l in f if l.strip() and not l.strip().startswith("#")]

        setup = steps(os.path.join("..", "soak", "setup.steps"))
        self.assertEqual(steps("app-open.steps"), setup + nonos.row_body())
        self.assertNotIn("type:image-viewer", nonos.row_body())

    def test_every_app_is_one_the_launcher_lists(self):
        with open(TABLE) as f:
            table = f.read()
        for label, name, title, shown, service in nonos.APPS:
            self.assertIn(f'b"{shown}", b"app.{service}"', table, label)


if __name__ == "__main__":
    unittest.main()
