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

"""stuck.txt read against a kernel's symbols: each CPU's RIP named, its
interrupt flag, halt and spin said, and a register that holds a lock's
address named by that static."""

import unittest

from nonos_drive import stuck_read

STUCK = """== info status
VM status: running
== info registers -a

CPU#0
RAX=0000000000000001 RBX=ffffffff80401010 RCX=0000000000000000 RDX=0000000000000000
RSI=0000000000000000 RDI=ffffffff80400008 RBP=0000000000000000 RSP=ffffff8000123f00
R8 =0000000000000000 R9 =0000000000000000 R10=0000000000000000 R11=0000000000000000
R12=0000000000000000 R13=0000000000000000 R14=0000000000000000 R15=0000000000000000
RIP=ffffffff80101234 RFL=00000046 [---Z-P-] CPL=0 II=0 A20=1 SMM=0 HLT=0
CR0=80050033 CR2=0000000000000000 CR3=0000000001000000 CR4=00370ef0

CPU#1
RAX=0000000000000000 RBX=0000000000000000 RCX=0000000000000000 RDX=0000000000000000
RSI=0000000000000000 RDI=0000000000000000 RBP=0000000000000000 RSP=ffffff8000223f00
RIP=ffffffff80105000 RFL=00000246 [---Z-P-] CPL=0 II=0 A20=1 SMM=0 HLT=1

CPU#2
RAX=0000000000000000 RIP=0000000000401000 RFL=00000202 [-------] CPL=3 II=0 A20=1 SMM=0 HLT=0
== cpu 0: x/16i $pc
0xffffffff80101234:  f3 90                    pause
0xffffffff80101236:  8b 07                    movl (%rdi), %eax
== cpu 1: x/16i $pc
0xffffffff80105000:  c3                       retq
== cpu 2: x/16i $pc
0x00401000:  f3 90                    pause
"""

NM = """ffffffff80100000 T _start
ffffffff80101200 T spin::mutex::Mutex<T>::lock
ffffffff80101230 r anon.lock.const
ffffffff80105000 t nonos_kernel::arch::idle_cpu
ffffffff80400000 D nonos_kernel::sys::serial::core::SERIAL_LOCK
ffffffff80401000 B nonos_kernel::process::scheduler::dispatch::run_queue::PID_RUN_QUEUE
not a symbol line
"""


class Read(unittest.TestCase):
    def setUp(self):
        self.lines = stuck_read.report(STUCK, stuck_read.Symbols(NM), lambda a: f"src/x.rs:{a & 0xff}")

    def test_every_cpu_has_a_line(self):
        self.assertEqual([l.split(":")[0] for l in self.lines], ["cpu 0", "cpu 1", "cpu 2"])

    def test_a_spin_names_its_function_and_lock(self):
        cpu0 = self.lines[0]
        self.assertIn("spin::mutex::Mutex<T>::lock+0x34", cpu0)
        self.assertIn("(src/x.rs:52)", cpu0)
        self.assertIn("interrupts OFF", cpu0)
        self.assertIn("spinning on pause", cpu0)
        self.assertIn("RDI=nonos_kernel::sys::serial::core::SERIAL_LOCK+0x8", cpu0)
        self.assertIn("RBX=nonos_kernel::process::scheduler::dispatch::run_queue::PID_RUN_QUEUE+0x10", cpu0)

    def test_a_halted_cpu_and_user_code_are_said_as_such(self):
        self.assertIn("nonos_kernel::arch::idle_cpu+0x0", self.lines[1])
        self.assertIn("interrupts on", self.lines[1])
        self.assertIn("halted", self.lines[1])
        self.assertNotIn("spinning", self.lines[1])
        self.assertIn("outside the kernel", self.lines[2])
        self.assertIn("CPL 3", self.lines[2])
        self.assertIn("spinning on pause", self.lines[2], "each CPU reads its own code")

    def test_a_rip_is_named_by_the_function_not_a_constant_beside_it(self):
        self.assertNotIn("anon.lock.const", self.lines[0])

    def test_a_register_far_past_a_static_names_none(self):
        regs = {"RDI": 0xFFFFFFFF80409000}
        self.assertEqual(stuck_read.statics(regs, stuck_read.Symbols(NM)), [])

    def test_a_cpu_with_no_registers_is_said(self):
        self.assertEqual(stuck_read.report("CPU#7\n", stuck_read.Symbols(NM)), ["cpu 7: no registers"])

    def test_the_dump_it_reads_is_the_one_written(self):
        with open(stuck_read.__file__.replace("stuck_read.py", "dump.py"), encoding="utf-8") as f:
            dump = f.read()
        self.assertIn('"== info registers -a", monitor(q, "info registers -a")', dump)
        self.assertIn('parts += [f"== cpu {cpu}: x/16i $pc", monitor(q, "x/16i $pc", cpu)]', dump)


def elf_head(e_type, entry):
    head = bytearray(64)
    head[:5] = b"\x7fELF\x02"
    head[16:18] = e_type.to_bytes(2, "little")
    head[24:32] = entry.to_bytes(8, "little")
    return bytes(head)


CAPSULE_NM = """0000000000001000 T _start
0000000000002000 T settings::ipc::call::call
0000000000003000 T settings::paint::paint
"""


class CapsuleRip(unittest.TestCase):
    def test_a_moved_capsule_rip_names_its_function(self):
        head = elf_head(stuck_read.ET_DYN, 0x1000)
        lines = stuck_read.rip_lines(head, stuck_read.Symbols(CAPSULE_NM), 0x39E3F000, [0x39E40010],
                                     lambda a: f"call.rs:{a & 0xff}")
        self.assertEqual(lines, ["0x39e40010: settings::ipc::call::call+0x10 (call.rs:16)"])

    def test_a_fixed_capsule_is_read_where_it_stands(self):
        head = elf_head(2, 0x1000)
        lines = stuck_read.rip_lines(head, stuck_read.Symbols(CAPSULE_NM), 0x9000, [0x3008])
        self.assertEqual(lines, ["0x3008: settings::paint::paint+0x8"])

    def test_a_rip_below_the_capsule_is_outside_it(self):
        head = elf_head(stuck_read.ET_DYN, 0x1000)
        lines = stuck_read.rip_lines(head, stuck_read.Symbols(CAPSULE_NM), 0x5000, [0x10])
        self.assertEqual(lines, ["0x10: outside the capsule"])

    def test_a_file_that_is_no_elf_is_refused(self):
        with self.assertRaises(ValueError):
            stuck_read.elf_entry(bytes(64))


if __name__ == "__main__":
    unittest.main()
