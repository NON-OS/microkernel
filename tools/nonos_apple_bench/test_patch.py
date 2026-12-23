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
"""The patch of Apple system registers, in raw bytes and in an ELF."""

import struct
import tempfile
import unittest
from pathlib import Path

from . import build, elf, sysreg

# MRS x3, S3_0_C15_C4_0; MSR S3_1_C11_C0_2, x9; MRS xzr, S3_5_C15_C0_1.
READ, WRITE, READ_ZR = 0xD538F403, 0xD519B049, 0xD53DF03F
# MRS x0, MPIDR_EL1; MSR TTBR1_EL1, x0; S2_0_C15_C0_0, op0 2; NOP.
KEPT = (0xD53800A0, 0xD5182020, 0xD530F000, 0xD503201F)


def words(*values):
    return bytearray(struct.pack(f"<{len(values)}I", *values))


def elf_of(code, data=b"\0" * 16, base=0x4008_0000, machine=183):
    """An ELF of one code segment and one data segment after it."""
    head = 64 + 2 * 56
    out = bytearray(b"\x7fELF\x02\x01\x01" + bytes(9))
    out += struct.pack("<HHIQQQIHHHHHH", 2, machine, 1, base, 64, 0, 0, 64, 56, 2, 0, 0, 0)
    for flags, at, size in ((4, head + len(code), len(data)), (5, head, len(code))):
        address = base + (at - head)
        out += struct.pack("<IIQQQQQQ", 1, flags, at, address, address, size, size, 4)
    return bytes(out) + bytes(code) + bytes(data)


class Words(unittest.TestCase):
    def test_a_read_gives_zero_in_its_register_and_a_write_is_dropped(self):
        image = words(READ, WRITE, READ_ZR)
        done = sysreg.patch(image, [(0, 12)])
        self.assertEqual(image, words(0xD2800003, sysreg.NOP, 0xD280001F))
        self.assertEqual(done, [(0, "mrs S3_0_C15_C4_0"), (4, "msr S3_1_C11_C0_2"), (8, "mrs S3_5_C15_C0_1")])

    def test_every_other_instruction_is_kept(self):
        image = words(*KEPT, READ)
        self.assertEqual(len(sysreg.patch(image, [(0, 20)])), 1)
        self.assertEqual(image[:16], words(*KEPT))


class Range(unittest.TestCase):
    def test_the_end_is_an_offset_and_nothing_past_it_is_patched(self):
        image = words(READ, WRITE, WRITE, READ)
        self.assertEqual([at for at, _ in sysreg.patch(image, [(4, 12)])], [4, 8])
        self.assertEqual(image, words(READ, sysreg.NOP, sysreg.NOP, READ))

    def test_an_empty_or_foreign_range_is_an_error(self):
        for start, end in ((0, 0), (8, 8), (8, 4), (0, 12), (-4, 4), (2, 8)):
            with self.subTest(start=start, end=end), self.assertRaisesRegex(sysreg.PatchError, "no range"):
                sysreg.patch(words(READ, READ), [(start, end)])

    def test_a_range_with_nothing_to_patch_is_an_error(self):
        with self.assertRaisesRegex(sysreg.PatchError, "no Apple"):
            sysreg.patch(words(*KEPT), [(0, 16)])


class Elf(unittest.TestCase):
    def test_only_code_is_patched_and_the_base_is_the_lowest_address(self):
        image = bytearray(elf_of(words(READ, WRITE), data=words(READ)))
        self.assertEqual(len(elf.patch(image)), 2)
        self.assertEqual(image[-4:], words(READ))
        self.assertEqual(elf.link_base(image), 0x4008_0000)

    def test_another_file_and_an_elf_with_nothing_to_patch_are_errors(self):
        for image in (b"NONOSKRN" + bytes(200), elf_of(words(READ), machine=62)):
            with self.assertRaisesRegex(ValueError, "not an aarch64 ELF"):
                elf.loads(image)
        with self.assertRaises(sysreg.PatchError):
            elf.patch(bytearray(elf_of(words(*KEPT))))


class Stage(unittest.TestCase):
    def test_the_two_forms_of_the_stage_must_take_the_same_patches(self):
        with tempfile.TemporaryDirectory() as d:
            at = Path(d)
            (at / "s.elf").write_bytes(elf_of(words(READ, WRITE)))
            for raw, same in (((READ, WRITE), True), ((READ,), False)):
                (at / "s.bin").write_bytes(words(*raw))
                stage = [at / n for n in ("s.elf", "s.bin", "p.elf", "p.bin")]
                if same:
                    self.assertEqual(build.patch_stage(*stage), 2)
                    self.assertEqual((at / "p.bin").read_bytes(), words(0xD2800003, sysreg.NOP))
                else:
                    with self.assertRaisesRegex(sysreg.PatchError, "2 patches in the stage ELF, 1"):
                        build.patch_stage(*stage)


if __name__ == "__main__":
    unittest.main()
