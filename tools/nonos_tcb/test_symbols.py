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
"""Symbols from `nm -S -C`: only sized code counts, the crate is read off
the demangled path through `<impl ..>` and references, and a function is
placed in the file of the row at its first byte, not in a file whose code
was inlined further in."""

import unittest

from . import symbols

NM = """ffffffff80000000 0000000000000010 T nonos_kernel::memory::map
ffffffff80000010 0000000000000020 t <alloc::vec::Vec<T> as core::ops::Drop>::drop
ffffffff80000030 0000000000000008 t <&mut nonos_kernel::ipc::Port as core::fmt::Debug>::fmt
ffffffff80000040 0000000000000004 T PQCLEAN_MLDSA65_CLEAN_caddq
ffffffff80000050 0000000000000000 T empty
ffffffff80000060 0000000000000040 D nonos_kernel::DATA
ffffffff80000070 W weak_without_size
"""


class Symbols(unittest.TestCase):
    def test_sized_code_only(self):
        got = symbols.functions(NM)
        self.assertEqual([f[2] for f in got], [
            "nonos_kernel::memory::map", "<alloc::vec::Vec<T> as core::ops::Drop>::drop",
            "<&mut nonos_kernel::ipc::Port as core::fmt::Debug>::fmt",
            "PQCLEAN_MLDSA65_CLEAN_caddq"])

    def test_crate_of(self):
        by = symbols.bytes_by(symbols.functions(NM), lambda f: symbols.crate_of(f[2]))
        self.assertEqual(by, {"nonos_kernel": 0x18, "alloc": 0x20, symbols.NO_CRATE: 4})

    def test_placed_by_first_row(self):
        rows = [(0x100, "/k/src/a.rs", 1), (0x104, "/k/src/inlined.rs", 5),
                (0x200, "/k/src/b.rs", 2)]
        placer = symbols.Placer(rows)
        self.assertEqual(placer.file_of(0x100, 0x10), "/k/src/a.rs")
        self.assertEqual(placer.file_of(0x1f0, 0x10), None)
        self.assertEqual(placer.file_of(0x1f8, 0x10), "/k/src/b.rs")


if __name__ == "__main__":
    unittest.main()
