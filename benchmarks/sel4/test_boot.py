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
"""One seL4 boot against stand-in QEMU programs that write a serial line
and wait: a kernel that stops is reported at once with its line, never
waited on for the whole timeout, and a finished run is reported done.

    python3 -m unittest benchmarks/sel4/test_boot.py"""

import os
import sys
import tempfile
import time
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

import image  # noqa: E402
import run  # noqa: E402


def qemu(d, line):
    """A stand-in QEMU that writes `line` to its serial file and sleeps."""
    path = os.path.join(d, "qemu")
    with open(path, "w") as f:
        f.write(f"#!{sys.executable}\nimport sys, time\n"
                "out = [a for a in sys.argv if a.startswith('file:')][0][5:]\n"
                f"open(out, 'w').write({line!r})\ntime.sleep(60)\n")
    os.chmod(path, 0o755)
    return path


class Boot(unittest.TestCase):
    def test_a_stopped_kernel_ends_the_boot_at_once(self):
        with tempfile.TemporaryDirectory() as d:
            t0 = time.monotonic()
            why = run.boot(qemu(d, "PCIDs not supported by the processor\r\n"), "k", "a", os.path.join(d, "s"))
            self.assertEqual(why, "stopped: PCIDs not supported by the processor")
            self.assertLess(time.monotonic() - t0, 30)

    def test_a_finished_run_is_done(self):
        with tempfile.TemporaryDirectory() as d:
            why = run.boot(qemu(d, "All is well in the universe.\r\n"), "k", "a", os.path.join(d, "s"))
            self.assertEqual(why, "done")

    def test_pcid_follows_the_processor_flags(self):
        self.assertTrue(image.pcid_flag("processor\t: 0\nflags\t\t: fpu pcid invpcid\n"))
        self.assertFalse(image.pcid_flag("flags\t\t: fpu invpcid pdpe1gb\n"))
        self.assertFalse(image.pcid_flag(""))


if __name__ == "__main__":
    unittest.main()
