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
"""The ELF reader of the initramfs writer on files it was never meant for:
a real program header table, then the same bytes cut short and changed
at random, seeded so a failure repeats. Each one gives a loader path,
None, or ValueError, and never another exception, so a bad build fails
the run with a reason.

    python3 -m unittest benchmarks/kernel-latency/test_elf_inputs.py"""

import os
import random
import sys
import tempfile
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

import initramfs  # noqa: E402
from test_initramfs import STORE_LOADER, elf  # noqa: E402


class ElfInputs(unittest.TestCase):
    def test_cut_or_changed_headers_give_a_path_none_or_value_error(self):
        rng = random.Random(0)
        with tempfile.TemporaryDirectory() as d:
            good = os.path.join(d, "good")
            elf(good, STORE_LOADER)
            with open(good, "rb") as f:
                base = f.read()
            path = os.path.join(d, "case")
            for _ in range(3000):
                data = bytearray(base[:rng.randrange(len(base) + 1)])
                for _ in range(rng.randrange(4)):
                    if data:
                        data[rng.randrange(len(data))] = rng.randrange(256)
                with open(path, "wb") as f:
                    f.write(data)
                try:
                    got = initramfs.interpreter(path)
                except ValueError:
                    continue
                self.assertTrue(got is None or isinstance(got, str))

    def test_a_zero_header_size_is_refused(self):
        with tempfile.TemporaryDirectory() as d:
            p = os.path.join(d, "p")
            elf(p, STORE_LOADER)
            with open(p, "r+b") as f:
                f.seek(54)
                f.write(b"\x00\x00")
            with self.assertRaisesRegex(ValueError, "program headers of 0 bytes"):
                initramfs.interpreter(p)


if __name__ == "__main__":
    unittest.main()
