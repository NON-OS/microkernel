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
"""The line table over two units that both name `src/lib.rs`: one is the
kernel's, one a registry crate's, and only the kernel's lines count. A row
at line 0, the end of a sequence, a table with no unit and a row the linker
moved to address 0 when it dropped the function give nothing."""

import unittest

from . import dwarf

UNITS = """
0x0000000b: DW_TAG_compile_unit
              DW_AT_name	("src/lib.rs/@/x")
              DW_AT_stmt_list	(0x00000000)
              DW_AT_comp_dir	("/k")
0x00000100: DW_TAG_compile_unit
              DW_AT_name	("src/lib.rs/@/y")
              DW_AT_stmt_list	(0x00000080)
              DW_AT_comp_dir	("/registry/blake3")
"""

TABLE = """debug_line[{off}]
include_directories[  1] = "src"
include_directories[  2] = "src/mem"
file_names[  1]:
           name: "lib.rs"
      dir_index: 1
file_names[  2]:
           name: "page.rs"
      dir_index: 2
Address            Line   Column File   ISA Discriminator OpIndex Flags
0x{a}0    10      0      1   0             0       0  is_stmt
0x{a}4    0      0      1   0             0       0
0x{a}8    7      0      2   0             0       0  is_stmt
0x{a}c    9      0      2   0             0       0  is_stmt end_sequence
0x0000000000000010    30      0      1   0             0       0  is_stmt
"""

SECTIONS = """  [Nr] Name              Type            Address          Off    Size   ES Flg Lk Inf Al
  [ 0]                   NULL            0000000000000000 000000 000000 00      0   0  0
  [ 1] .text             PROGBITS        000000000ffff000 001000 004000 00  AX  0   0 64
  [ 2] .rodata           PROGBITS        0000000010003000 341000 06aa31 00 AMS  0   0 64
"""
RANGES = [(0xffff000, 0x10003000)]

LINES = (TABLE.format(off="0x00000000", a="ffff10") + TABLE.format(off="0x00000080", a="ffff20")
         + TABLE.format(off="0x00000999", a="ffff30"))


class Dwarf(unittest.TestCase):
    def test_units_map_their_table(self):
        self.assertEqual(dwarf.unit_dirs(UNITS), {0: "/k", 0x80: "/registry/blake3"})

    def test_code_ranges_are_the_executable_sections(self):
        self.assertEqual(dwarf.code_ranges(SECTIONS), RANGES)

    def test_rows_resolve_against_their_own_unit(self):
        got = list(dwarf.rows(LINES, dwarf.unit_dirs(UNITS), RANGES))
        self.assertEqual(got, [
            (0xffff100, "/k/src/lib.rs", 10), (0xffff108, "/k/src/mem/page.rs", 7),
            (0xffff200, "/registry/blake3/src/lib.rs", 10),
            (0xffff208, "/registry/blake3/src/mem/page.rs", 7)])

    def test_only_kernel_lines_are_live(self):
        live = dwarf.live_lines(dwarf.rows(LINES, dwarf.unit_dirs(UNITS), RANGES), "/k/src")
        self.assertEqual(live, {"/k/src/lib.rs": {10}, "/k/src/mem/page.rs": {7}})


if __name__ == "__main__":
    unittest.main()
