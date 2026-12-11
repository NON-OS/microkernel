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

"""Where a build traps into the kernel: the trap instructions an assembly
source holds, by name or spelled as data, the files that hold one, and
the SVC words of an arm64 image."""

import os
import struct
import tempfile
import unittest

from nonos_go_probe import image, tiny, traps

PORT = "TEXT ·call(SB),NOSPLIT,$0\n\tMOVQ\ttrap+0(FP), AX\n\tSYSCALL\n\tRET\n"


class Sources(unittest.TestCase):
    """A Go source directory with the two trap files of the port for amd64."""

    def setUp(self):
        d = tempfile.TemporaryDirectory()
        self.addCleanup(d.cleanup)
        self.src = d.name
        self.own = self.put("runtime/sys_nonos_amd64.s", PORT)
        self.own2 = self.put("syscall/asm_nonos_amd64.s", PORT + PORT)

    def put(self, name, text, mode="w"):
        path = os.path.join(self.src, name)
        os.makedirs(os.path.dirname(path), exist_ok=True)
        with open(path, mode) as f:
            f.write(text)
        return path


class Traps(Sources):
    def test_a_trap_is_counted_by_name_and_not_in_a_comment(self):
        self.assertEqual(traps.count("\tSYSCALL\n\tSVC\n\tSYSENTER\n\tINT\t$0x80\n\tINT $128\n"), 5)
        self.assertEqual(traps.count("// SYSCALL here\n\tRET // SVC\n/* SVC\nSYSCALL */\n"), 0)
        self.assertEqual(traps.count("\tCALL\truntime·exitsyscall(SB)\n\tINT\t$3\n"), 0)
        self.assertEqual(traps.count("\tSVC\t$1\n", "arm64"), 1)

    def test_a_trap_spelled_as_data_is_counted_on_amd64(self):
        for text in ("\tBYTE $0x0f; BYTE $0x05\n", "\tBYTE $0x0f\n\tBYTE $0x05\n", "\tBYTE $15; BYTE $5\n",
                     "\tWORD $0x050f\n", "\tBYTE $0x0F // a\n\n\tBYTE $0x34\n", "\tWORD $0x80cd\n",
                     "\tLONG $0x90050f90\n", "\tBYTE $0x90; BYTE $0x0f\n\tWORD $0x9005\n"):
            self.assertEqual(traps.count(text), 1, text)
        self.assertEqual(traps.count("\tBYTE $0x0f\n\tRET\n\tBYTE $0x05\n"), 0)
        self.assertEqual(traps.count("\tWORD $0x0f05\n\tBYTE $0x90; BYTE $0xcd\n"), 0)
        self.assertEqual(traps.count("DATA x<>+0(SB)/8, $0x050f\n\tMOVQ $0x050f, AX\n"), 0)

    def test_an_svc_word_is_counted_on_arm64_whatever_its_immediate(self):
        self.assertEqual(traps.count("\tWORD $0xd4000001\n\tWORD $0xD4000021\n", "arm64"), 2)
        self.assertEqual(traps.count("\tWORD $0xd4000002\n\tWORD $0xd65f03c0\n", "arm64"), 0)
        self.assertEqual(traps.count("\tBYTE $1; BYTE $0; BYTE $0; BYTE $0xd4\n", "arm64"), 1)
        self.assertEqual(traps.count("\tDWORD $0xd400000100000000\n", "arm64"), 1)
        self.assertEqual(traps.count("\tWORD $0xd4000001\n"), 0)

    def test_the_files_of_the_port_alone_may_trap(self):
        plain = self.put("internal/cpu/cpu_x86.s", "TEXT ·cpuid(SB),NOSPLIT,$0\n\tCPUID\n\tRET\n")
        stray = self.put("vendor/x/sys/unix/asm_linux_amd64.s", PORT)
        self.assertEqual(traps.holders([self.own, self.own2, plain]), {self.own: 1, self.own2: 2})
        self.assertEqual(traps.verdict(self.src, "amd64", [self.own, self.own2, plain]), (3, 2, []))
        most, files, faults = traps.verdict(self.src, "amd64", [self.own, plain, stray])
        self.assertEqual((most, files), (1, 1))
        self.assertEqual(faults, [f"{stray}: traps into the kernel and is no file of the port",
                                  f"{self.own2}: a trap file of the port is not in the build"])

    def test_the_svc_words_of_an_image_are_those_of_its_code_at_alignment(self):
        code = struct.pack("<IIIII", 0xD4000001, 0xD65F03C0, 0xD4000021, 0x01D40000, 0xD4000002)
        load = (1, 5, 0, 0x1000, 0x1000, len(code), len(code), 0x1000)
        img = image.Image(tiny.build(machine=183))
        img.data, img.segments = code, [load]
        self.assertEqual(traps.svc_words(img), 2)
        img.data, img.segments = b"\0\0" + code, [(1, 5, 0, 0x1002) + load[4:]]
        self.assertEqual(traps.svc_words(img), 2)
        img.segments = [(1, 6) + load[2:]]
        self.assertEqual(traps.svc_words(img), 0)


if __name__ == "__main__":
    unittest.main()
