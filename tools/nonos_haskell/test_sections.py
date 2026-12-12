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
"""userland/nonos_haskell/sections.sh: an object whose section symbol names
its section passes; the same object with the section symbol put on SHN_UNDEF,
what ld.lld 21 -r writes, is refused, as is a file that is no object. The
object is written here byte by byte, so no compiler is needed, and the script
runs with every readelf on PATH: GNU readelf of binutils and llvm-readelf."""

import os
import shutil
import struct
import subprocess
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
SCRIPT = ROOT / "userland/nonos_haskell/sections.sh"
READELFS = [t for t in ("readelf", "llvm-readelf") if shutil.which(t)]


def section(name, typ, off, size, link=0, info=0, entsize=0):
    return struct.pack("<IIQQQQIIQQ", name, typ, 0, 0, off, size, link, info, 1, entsize)


def elf_object(shndx):
    """An x86_64 relocatable object with .text and one STT_SECTION symbol
    whose st_shndx is SHNDX (1 is .text, 0 is SHN_UNDEF)."""
    text = b"\xc3"
    syms = bytes(24) + struct.pack("<IBBHQQ", 0, 3, 0, shndx, 0, 0)
    shstr = b"\0.text\0.symtab\0.strtab\0.shstrtab\0"
    body = [text, syms, b"\0", shstr]
    offs, at = [], 64
    for part in body:
        offs.append(at)
        at += len(part)
    shoff = (at + 7) & ~7
    head = b"\x7fELF" + bytes([2, 1, 1]) + bytes(9)
    head += struct.pack("<HHIQQQIHHHHHH", 1, 62, 1, 0, 0, shoff, 0, 64, 0, 0, 64, 5, 4)
    shdrs = bytes(64) + section(1, 1, offs[0], 1) + section(7, 2, offs[1], 48, 3, 2, 24)
    shdrs += section(15, 3, offs[2], 1) + section(23, 3, offs[3], len(shstr))
    data = head + b"".join(body)
    return data + bytes(shoff - len(data)) + shdrs


@unittest.skipUnless(READELFS, "no readelf on PATH")
class Sections(unittest.TestCase):
    def run_on(self, tool, path):
        env = dict(os.environ, NONOS_READELF=tool)
        return subprocess.run(["bash", str(SCRIPT), path], capture_output=True, text=True, env=env)

    def test_whole_object_passes_and_one_on_no_section_is_refused(self):
        with tempfile.TemporaryDirectory() as d:
            good, bad = os.path.join(d, "good.o"), os.path.join(d, "bad.o")
            Path(good).write_bytes(elf_object(1))
            Path(bad).write_bytes(elf_object(0))
            for tool in READELFS:
                with self.subTest(tool=tool):
                    ran = self.run_on(tool, good)
                    self.assertEqual(ran.returncode, 0, ran.stderr)
                    ran = self.run_on(tool, bad)
                    self.assertEqual(ran.returncode, 1)
                    self.assertIn("1 section symbols on no section", ran.stderr)

    def test_a_file_that_is_no_object_is_refused(self):
        with tempfile.TemporaryDirectory() as d:
            path = os.path.join(d, "x.o")
            Path(path).write_text("no object\n")
            for tool in READELFS:
                with self.subTest(tool=tool):
                    ran = self.run_on(tool, path)
                    self.assertEqual(ran.returncode, 1)
                    self.assertIn("cannot read", ran.stderr)


if __name__ == "__main__":
    unittest.main()
