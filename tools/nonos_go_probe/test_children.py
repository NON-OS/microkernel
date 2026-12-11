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

"""A parent and a child it started: the output, input, wait and kill."""

import signal
import unittest
from unittest import mock

from nonos_go_probe import children, fakes
from nonos_go_probe.test_calls import ask


class Children(unittest.TestCase):
    def setUp(self):
        self.p = fakes.process(5)
        self.child = fakes.process(9, parent=self.p)
        self.other = fakes.process(12)
        self.t = fakes.thread(self.p)
        self.m = fakes.machine(self.p, self.child, self.other)

    def test_output_is_drained_in_order_by_the_parent_alone(self):
        self.child.output += b"compile: ok\n"
        self.assertEqual(ask(children.output, self.m, self.t, 9, 0x100, 8), 8)
        self.assertEqual(ask(children.output, self.m, self.t, 9, 0x200, 8), 4)
        self.assertEqual(self.p.mem.at[0x100] + self.p.mem.at[0x200], b"compile: ok\n")
        self.assertEqual(ask(children.output, self.m, self.t, 12, 0x100, 8), -1)
        self.assertEqual(ask(children.output, self.m, self.t, 9, 0, 8), -22)

    def test_input_is_fed_and_then_closed_by_an_empty_feed(self):
        self.p.mem.write(0x100, b"abc")
        self.assertEqual(ask(children.feed, self.m, self.t, 9, 0x100, 3), 3)
        self.assertEqual((bytes(self.child.stdin), self.child.stdin_closed), (b"abc", False))
        self.assertEqual(ask(children.feed, self.m, self.t, 9, 0, 0), 0)
        self.assertTrue(self.child.stdin_closed)
        self.child.code = 0
        self.assertEqual(ask(children.feed, self.m, self.t, 9, 0x100, 3), -2)

    def test_a_wait_reads_the_code_once_and_times_out_on_a_live_child(self):
        self.assertEqual(children.wait(self.m, self.t, (9, 0)), ("value", -110))
        self.assertEqual(children.wait(self.m, self.t, (9, 60_000)), ("retry", children.WAIT_SLICE_MS))
        self.child.code = 3
        self.assertEqual(children.wait(self.m, self.t, (9, 60_000)), ("value", 3))
        self.assertEqual(children.wait(self.m, self.t, (9, 0)), ("value", -10))
        self.assertEqual(children.wait(self.m, self.t, (12, 0)), ("value", -10))

    def test_a_kill_ends_a_child_with_the_signal_in_its_code(self):
        with mock.patch("os.kill") as host_kill:
            self.assertEqual(ask(children.kill, self.m, self.t, 9, signal.SIGTERM), 0)
            self.assertEqual(ask(children.kill, self.m, self.t, 12, signal.SIGTERM), -1)
            self.assertEqual(ask(children.kill, self.m, self.t, 9, signal.SIGUSR1), -22)
        host_kill.assert_called_once_with(9, signal.SIGKILL)
        self.assertEqual(self.child.code, 128 + signal.SIGTERM)
        self.assertEqual(ask(children.alive, self.m, self.t, 9), 0)
        self.assertEqual(ask(children.alive, self.m, self.t, 5), 1)


if __name__ == "__main__":
    unittest.main()
