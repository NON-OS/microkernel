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

"""The calls the probe answers itself, against the bounds and the answers
of the kernel handlers."""

import struct
import unittest

from nonos_go_probe import answers, fakes

IPC = 0x8


def ask(call, m, t, *a):
    kind, v = call(m, t, a + (0,) * (6 - len(a)))
    assert kind == "value"
    return v


class Answers(unittest.TestCase):
    def setUp(self):
        self.p = fakes.process(5, caps=IPC, args=b"\x01nonos-start/1\0cwd=/\0\x01\0prog")
        self.t = fakes.thread(self.p)
        self.m = fakes.machine(self.p)

    def test_standard_output_takes_256_bytes_a_call_and_no_more(self):
        self.p.mem.write(0x100, b"x" * 300)
        self.assertEqual(ask(answers.stdout_write, self.m, self.t, 0x100, 256), 256)
        self.assertEqual(self.m.written, [(5, b"x" * 256)])
        self.assertEqual(ask(answers.stdout_write, self.m, self.t, 0x100, 257), -22)
        self.assertEqual(ask(answers.stdout_write, self.m, self.t, 0, 4), -22)

    def test_standard_input_is_empty_then_ended(self):
        self.assertEqual(ask(answers.stdin_read, self.m, self.t, 0x100, 8), 0)
        self.p.stdin += b"line\n"
        self.assertEqual(ask(answers.stdin_read, self.m, self.t, 0x100, 3), 3)
        self.assertEqual((self.p.mem.at[0x100], bytes(self.p.stdin)), (b"lin", b"e\n"))
        self.p.stdin.clear()
        self.p.stdin_closed = True
        self.assertEqual(ask(answers.stdin_read, self.m, self.t, 0x100, 8), -2)

    def test_the_arguments_are_sized_first_and_copied_when_they_fit(self):
        n = len(self.p.args)
        self.assertEqual(ask(answers.args, self.m, self.t, 0, 0), n)
        self.assertEqual(ask(answers.args, self.m, self.t, 0x200, n - 1), n)
        self.assertNotIn(0x200, self.p.mem.at)
        self.assertEqual(ask(answers.args, self.m, self.t, 0x200, n), n)
        self.assertEqual(self.p.mem.at[0x200], self.p.args)

    def test_random_bytes_are_bounded_to_4096_a_call(self):
        self.assertEqual(ask(answers.random, self.m, self.t, 0x300, 4096), 4096)
        self.assertEqual(len(self.p.mem.at[0x300]), 4096)
        self.assertEqual(ask(answers.random, self.m, self.t, 0x300, 4097), -22)

    def test_the_process_table_counts_the_live_and_names_each(self):
        child = fakes.process(9, parent=self.p, name="compile")
        gone = fakes.process(10, parent=self.p)
        gone.code = 0
        self.m.procs.update({9: child, 10: gone})
        self.assertEqual(ask(answers.proc_stat, self.m, self.t, 0, 0), 2)
        self.assertEqual(ask(answers.proc_stat, self.m, self.t, 0x400, 8), 2)
        table = self.p.mem.at[0x400]
        self.assertEqual(len(table), answers.HEADER + 2 * answers.ENTRY)
        self.assertEqual(struct.unpack_from("<II", table, 8), (2, answers.VERSION))
        second = table[answers.HEADER + answers.ENTRY:]
        self.assertEqual(struct.unpack_from("<I", second, 0)[0], 9)
        self.assertEqual(second[40:47], b"compile")
        self.assertEqual(struct.unpack_from("<I", second, 64)[0], 5)

    def test_the_clocks_move_and_no_clock_page_is_mapped(self):
        self.assertGreater(ask(answers.monotonic_ms, self.m, self.t), 0)
        self.assertGreater(ask(answers.time_ms, self.m, self.t), 1_700_000_000_000)
        self.assertEqual(ask(answers.clock_page, self.m, self.t), -38)


if __name__ == "__main__":
    unittest.main()
