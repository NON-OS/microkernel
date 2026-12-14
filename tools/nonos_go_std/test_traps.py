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
"""tools/nonos_native_check/traps.awk reads the mnemonic of an instruction
and not the symbol its operands name: a Go generic instantiation, whose
name holds words ("struct { Line int }"), is not taken for a trap, and a
syscall or int instruction still is."""

import shutil
import subprocess
import tempfile
import unittest
from pathlib import Path

AWK = Path(__file__).resolve().parents[1] / "nonos_native_check" / "traps.awk"

DIS = """
0000000000001000 <go/token.searchLineInfos>:
    1000:      \tleaq\t0x10(%rip), %rax    # 0x2000 <slices..dict.F[[]T,T,int]>
    1007:      \tcallq\t0x3000 <slices.F[go.shape.struct { Offset int; Column int },go.shape.int]>
    100c:      \tretq

0000000000003000 <slices.F[go.shape.struct { Offset int; Column int },go.shape.int]>:
    3000:      \tmovq\t%rax, %rbx
    3003:      \tretq

0000000000004000 <own.trap>:
    4000:      \tsyscall
    4002:      \tretq

0000000000005000 <own.gate>:
    5000:      \tint\t$0x80
    5002:      \tint\t$0x3
    5004:      \tretq
"""


@unittest.skipUnless(shutil.which("awk"), "no awk")
class Traps(unittest.TestCase):
    def test_only_mnemonics_are_read(self):
        r = subprocess.run(["awk", "-v", "trap=syscall|sysenter|int", "-f", str(AWK), "side=program", "-"],
                           input=DIS, capture_output=True, text=True, check=True)
        self.assertEqual(sorted(r.stdout.split("\n")[:-1]), ["own own.gate", "own own.trap"])


    def test_the_last_function_of_the_library_is_held_as_the_library(self):
        """It ends on the first line of the program, after side=program."""
        lib = "lib.a: file format elf64-x86-64\n\n0000000000000000 <probe>:\n       0:      \tsyscall\n"
        prog = "a.out: file format elf64-x86-64\n\n0000000000004000 <probe>:\n    4000:      \tsyscall\n"
        with tempfile.TemporaryDirectory() as tmp:
            (Path(tmp) / "lib.dis").write_text(lib)
            (Path(tmp) / "prog.dis").write_text(prog)
            r = subprocess.run(["awk", "-v", "trap=syscall|sysenter|int", "-f", str(AWK), "side=library",
                                str(Path(tmp) / "lib.dis"), "side=program", str(Path(tmp) / "prog.dis")],
                               capture_output=True, text=True, check=True)
        self.assertEqual(r.stdout, "same probe\n")


if __name__ == "__main__":
    unittest.main()
