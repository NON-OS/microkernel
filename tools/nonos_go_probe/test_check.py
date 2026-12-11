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

"""The verdict of the trap check on a build and its images."""

import contextlib
import io
import struct
import unittest

from nonos_go_probe import check, tiny
from nonos_go_probe.test_traps import PORT, Sources

SVC = struct.pack("<I", 0xD4000001)


class Check(Sources):
    def check(self, files, *images, arch="amd64"):
        listing = self.put("assembly", "\n".join(files) + "\n")
        out, err = io.StringIO(), io.StringIO()
        with contextlib.redirect_stdout(out), contextlib.redirect_stderr(err):
            code = check.main(["--arch", arch, "--src", self.src, "--assembly", listing, *images])
        return code, out.getvalue(), err.getvalue()

    def test_the_check_passes_a_static_pie_and_names_a_stray_file(self):
        img = self.put("tiny.elf", tiny.build(), "wb")
        code, out, err = self.check([self.own, self.own2], img)
        self.assertEqual((code, err), (0, ""))
        self.assertIn("traps amd64: 3 in 2 files of the port", out)
        self.assertIn("within the kernel bound of 16777216, 1 relative relocations", out)
        stray = self.put("x/asm.s", PORT)
        code, _, err = self.check([self.own, self.own2, stray], img)
        self.assertEqual(code, 1)
        self.assertIn("x/asm.s: traps into the kernel and is no file of the port", err)

    def test_the_check_fails_a_missing_port_file_and_a_wrong_image(self):
        code, _, err = self.check([self.own], self.put("other.elf", tiny.build(machine=183), "wb"))
        self.assertEqual(code, 1)
        self.assertIn("asm_nonos_amd64.s: a trap file of the port is not in the build", err)
        self.assertIn("machine 183, not 62", err)
        code, _, err = self.check([self.own, self.own2], self.put("odd.elf", tiny.build(kind=7), "wb"))
        self.assertIn("relocation 0 is of kind 7, not relative", err)
        code, _, err = self.check([self.own, self.own2], self.put("text", "not an image"))
        self.assertIn("not a little-endian ELF64 image", err)

    def test_an_image_cut_short_is_a_fault_and_no_more(self):
        whole = tiny.build()
        for n in (4, 26, 60, 100, 0x110, 0x130):
            code, _, err = self.check([self.own, self.own2], self.put("cut.elf", whole[:n], "wb"))
            self.assertEqual(code, 1, n)
            self.assertRegex(err, r"^check: .*cut\.elf: (cut short|not a little-endian|address)", n)

    def test_a_relocation_table_the_loader_does_not_apply_is_refused(self):
        for tag in (23, 17, 36):
            img = self.put("plt.elf", tiny.build(entry=(tag, 0x1100)), "wb")
            code, _, err = self.check([self.own, self.own2], img)
            self.assertEqual(code, 1)
            self.assertIn(f"a relocation table the kernel loader does not apply (tag {tag})", err)
        empty = self.put("none.elf", tiny.build(entry=(2, 0)), "wb")
        self.assertEqual(self.check([self.own, self.own2], empty)[0], 0)

    def test_an_arm64_image_holds_svc_words_and_no_more_than_the_port_wrote(self):
        port = "TEXT ·call(SB),NOSPLIT,$0\n\tSVC\n\tRET\n"
        files = [self.put("runtime/sys_nonos_arm64.s", port), self.put("syscall/asm_nonos_arm64.s", port)]
        image = bytearray(tiny.build(machine=183, kind=1027))

        def verdict(words):
            image[tiny.CODE:tiny.CODE + 12] = SVC * words + bytes(12 - 4 * words)
            return self.check(files, self.put("arm.elf", bytes(image), "wb"), arch="arm64")
        code, out, err = verdict(2)
        self.assertEqual((code, err), (0, ""))
        self.assertIn("1 relative relocations, 2 SVC words", out)
        self.assertEqual(verdict(1)[0], 0)
        code, _, err = verdict(0)
        self.assertEqual(code, 1)
        self.assertIn("arm.elf: 0 SVC words, and the files of the port hold 2", err)
        code, _, err = verdict(3)
        self.assertEqual(code, 1)
        self.assertIn("arm.elf: 3 SVC words, and the files of the port hold 2", err)


if __name__ == "__main__":
    unittest.main()
