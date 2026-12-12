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
"""size.py: ELF_MAX is read from bounds.rs as the kernel has it, and a
program over it is named with how far over it is."""

import tempfile
import unittest
from pathlib import Path

from nonos_llvm import size
from nonos_llvm.__main__ import main

ROOT = Path(__file__).resolve().parents[2]


class Size(unittest.TestCase):
    def test_elf_max_is_the_kernel_bound(self):
        self.assertEqual(size.elf_max(ROOT), 16 * 1024 * 1024)

    def test_a_bound_of_another_form_is_refused(self):
        with tempfile.TemporaryDirectory() as d:
            f = Path(d) / size.BOUNDS
            f.parent.mkdir(parents=True)
            f.write_text("pub(crate) const ELF_MAX: usize = SIXTEEN_MIB;\n")
            with self.assertRaises(SystemExit):
                size.elf_max(d)

    def test_lines_name_what_is_over(self):
        out, over = size.lines([("small", 10), ("big", 30), ("edge", 20)], 20)
        self.assertTrue(over)
        self.assertEqual(out, ["small 10 bytes stripped, within the 20 of ELF_MAX",
                               "big 30 bytes stripped, 10 over the 20 of ELF_MAX",
                               "edge 20 bytes stripped, within the 20 of ELF_MAX"])
        self.assertFalse(size.lines([("small", 10)], 20)[1])

    def test_the_command_exits_3_over_the_bound(self):
        with tempfile.TemporaryDirectory() as d:
            small, big = Path(d) / "small", Path(d) / "big"
            small.write_bytes(b"x")
            with open(big, "wb") as f:
                f.truncate(16 * 1024 * 1024 + 1)
            self.assertEqual(main(["size", str(ROOT), f"small={small}"]), 0)
            self.assertEqual(main(["size", str(ROOT), f"small={small}", f"big={big}"]), 3)


if __name__ == "__main__":
    unittest.main()
