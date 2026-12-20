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
"""span.py: a tool is held to the loader span and the kernel file, both
read from the kernel source, and its pages are summed as map_image.rs
sums them."""

import struct
import tempfile
import unittest
from pathlib import Path

from nonos_llvm import span
from nonos_llvm.__main__ import main

ROOT = Path(__file__).resolve().parents[2]
PAGE = 4096


def elf(path, *loads):
    """An ELF64 header and a PT_LOAD per (vaddr, memsz); one PT_NOTE too."""
    heads = [(span.PT_LOAD, v, m) for v, m in loads] + [(4, 0, 1 << 40)]
    head = b"\x7fELF\x02\x01" + bytes(26) + struct.pack("<Q", 64) + bytes(14)
    head += struct.pack("<HH", 56, len(heads)) + bytes(6)
    table = b"".join(struct.pack("<II5QQ", k, 0, 0, v, v, 0, m, PAGE) for k, v, m in heads)
    Path(path).write_bytes(head + table)


class Span(unittest.TestCase):
    def test_the_bounds_are_those_of_the_kernel(self):
        self.assertEqual(span.pages_max(ROOT), 65_536)
        self.assertEqual(span.file_max(ROOT), 256 * 1024 * 1024)

    def test_each_load_counts_from_its_first_page_to_its_last(self):
        with tempfile.TemporaryDirectory() as d:
            elf(f"{d}/t", (0, 1), (PAGE * 3 - 1, 2), (PAGE * 10, 0))
            self.assertEqual(span.load_pages(f"{d}/t"), 1 + 2)

    def test_a_tool_over_the_span_is_named_over_and_one_at_it_is_not(self):
        with tempfile.TemporaryDirectory() as d:
            elf(f"{d}/at", (0, 65_536 * PAGE))
            elf(f"{d}/big", (0, 65_536 * PAGE + 1))
            out, over = span.lines([("at", f"{d}/at")], ROOT)
            self.assertFalse(over)
            self.assertIn("at 65536 pages of PT_LOAD", out[0])
            self.assertIn("within the 65536 of IMAGE_PAGES_MAX", out[0])
            self.assertTrue(span.lines([("big", f"{d}/big")], ROOT)[1])
            self.assertEqual(main(["size", str(ROOT), "--tool", f"at={d}/at"]), 0)
            self.assertEqual(main(["size", str(ROOT), "--tool", f"big={d}/big"]), 3)

    def test_a_tool_larger_than_a_kernel_file_is_over(self):
        with tempfile.TemporaryDirectory() as d:
            elf(f"{d}/t", (0, PAGE))
            with open(f"{d}/t", "r+b") as f:
                f.truncate(256 * 1024 * 1024 + 1)
            self.assertTrue(span.lines([("t", f"{d}/t")], ROOT)[1])

    def test_a_file_that_is_not_an_elf_is_refused(self):
        with tempfile.TemporaryDirectory() as d:
            Path(f"{d}/t").write_bytes(b"#!/bin/sh\n" + bytes(64))
            with self.assertRaises(SystemExit):
                span.load_pages(f"{d}/t")
            elf(f"{d}/cut", (0, PAGE))
            Path(f"{d}/cut").write_bytes(Path(f"{d}/cut").read_bytes()[:100])
            with self.assertRaises(SystemExit):
                span.load_pages(f"{d}/cut")

    def test_programs_alone_need_no_span_bound_in_the_source(self):
        # The source of the cc-test build: bounds.rs, and no file of the span.
        bounds = "src/syscall/microkernel/capsule_load/bounds.rs"
        with tempfile.TemporaryDirectory() as d:
            (Path(d) / bounds).parent.mkdir(parents=True)
            (Path(d) / bounds).write_bytes((ROOT / bounds).read_bytes())
            elf(f"{d}/cc-test", (0, PAGE))
            self.assertEqual(span.lines([], d), ([], False))
            self.assertEqual(main(["size", d, f"cc-test={d}/cc-test"]), 0)


if __name__ == "__main__":
    unittest.main()
