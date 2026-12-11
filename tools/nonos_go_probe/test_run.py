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
"""A program run under the probe from first instruction to exit: the tiny
image of tiny.py, on x86_64 Linux where a process may be traced."""

import io
import os
import sys
import tempfile
import unittest
from unittest import mock

from nonos_go_probe import __main__ as probe
from nonos_go_probe import image, loop, program, ptrace, report, spawn, tiny
from nonos_go_probe.machine import Machine

CAPS = 0x1 | 0x8 | 0x10 | 0x40
HERE = sys.platform == "linux" and os.uname().machine == "x86_64" and ptrace.usable()


def run(caps=CAPS, data=None):
    with tempfile.TemporaryDirectory() as d:
        path = os.path.join(d, "tiny.elf")
        with open(path, "wb") as f:
            f.write(tiny.build() if data is None else data)
        os.chmod(path, 0o755)
        out = io.BytesIO()
        m = Machine(d, d, caps, out=out)
        code = loop.run(m, path, "/tiny", "/", ["K=V"], ["one"])
        return m, code, out.getvalue()


@unittest.skipUnless(HERE, "the probe traces x86_64 Linux processes, where the host allows it")
class Run(unittest.TestCase):
    def test_the_image_runs_relocated_and_its_code_is_read(self):
        m, code, out = run()
        self.assertEqual((code, out), (7, tiny.MESSAGE))
        self.assertEqual(m.census, {"MSOW": 1, "ZZZZ": 1, "MEXG": 1})

    def test_a_call_the_table_does_not_hold_is_unanswered(self):
        m, code, _ = run()
        self.assertEqual(m.unanswered, {"ZZZZ": 1})
        self.assertIn("unanswered ZZZZ 1", report.lines(m, code))
        self.assertIn("capabilities IPC", report.lines(m, code))

    def test_the_probe_fails_a_run_that_ended_well_and_left_a_call_unanswered(self):
        with tempfile.TemporaryDirectory() as d, mock.patch("sys.stdout", io.TextIOWrapper(io.BytesIO())):
            with open(os.path.join(d, "tiny.elf"), "wb") as f:
                f.write(tiny.build(exit_code=0))
            os.chmod(f.name, 0o755)
            self.assertEqual(probe.main(["--root", d, "--report", d + "/report", "/tiny"]), 1)
            with open(d + "/report") as f:
                lines = f.read().splitlines()
        self.assertEqual(lines[0], "exit 0")
        self.assertIn("unanswered ZZZZ 1", lines)
        self.assertIn("store names 1 of 8192", lines)

    def test_a_call_outside_the_capabilities_ends_the_program(self):
        m, code, out = run(caps=0x1)
        self.assertEqual((code, out), (255, b""))
        self.assertTrue(any("MSOW needs IPC" in n for n in m.notes), m.notes)

    def test_a_first_program_over_the_kernel_bound_runs_and_is_noted(self):
        with mock.patch.object(spawn, "ELF_MAX", 64):
            m, code, _ = run()
        self.assertEqual(code, 7)
        self.assertTrue(any("/tiny: an image of" in n and "over the kernel bound of 64" in n
                            for n in m.notes), m.notes)

    def test_a_relocation_that_is_not_relative_is_refused(self):
        with self.assertRaises(image.Refused):
            run(data=tiny.build(kind=1))

    def test_an_image_for_another_machine_is_refused(self):
        with self.assertRaises(image.Refused):
            run(data=tiny.build(machine=183))


class Block(unittest.TestCase):
    def test_the_start_block_carries_directory_environment_and_arguments(self):
        block = program.start_block("/w", ["A=1", "B=2"], ["go", "version"])
        self.assertEqual(block, b"\x01nonos-start/1\0cwd=/w\0env=A=1\0env=B=2\0\x01\0go\0version")


if __name__ == "__main__":
    unittest.main()
