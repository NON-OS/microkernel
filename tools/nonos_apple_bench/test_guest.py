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
"""The guest: the machine it is given, and one run against a stand-in for
QEMU that answers on the monitor socket."""

import struct
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path
from unittest import mock

from . import guest, machine, symbol, tick
from .__main__ import main
from .test_patch import READ, elf_of, words

FAKE = '''import re, socket, sys, time
args = " ".join(sys.argv[1:])
ram = re.search("mem-path=([^,]+)", args)[1]
with open(ram, "r+b") as f:
    f.seek(PANEL)
    f.write(b"lit!")
if ENDS:
    sys.exit(0)
s = socket.socket(socket.AF_UNIX)
s.bind(re.search("unix:([^,]+)", args)[1])
s.listen()
while True:
    c, _ = s.accept()
    c.sendall(b"QEMU monitor\\r\\n(qemu) ")
    ask = c.recv(100).decode().strip()
    c.sendall(("%s\\r\\nCPU#0\\r\\n PC=ffff800109480040 X00=0\\r\\n"
               "PSTATE=80400005 N--- EL1h  BTYPE=0\\r\\n(qemu) " % ask).encode())
'''


class Machine(unittest.TestCase):
    def test_nothing_the_guest_is_given_overlaps(self):
        end = machine.RAM + machine.RAM_SIZE
        spans = [(machine.LOAD, 200 << 20), (machine.ADT, len(machine.adt())), (machine.ARGS, 736),
                 (machine.PANEL, machine.STRIDE * machine.LOG_HEIGHT), (machine.AIC, machine.AIC_LEN),
                 (machine.PMGR, 1 << 20), (machine.UART, 0x4000), *[(d, machine.DART_LEN) for d in machine.DARTS],
                 *[(i, 0x9010) for i in machine.IMPL]]
        spans.sort()
        for (a, n), (b, _) in zip(spans, spans[1:]):
            self.assertLessEqual(a + n, b, f"{a:#x} and {b:#x}")
        self.assertLessEqual(end, machine.VIRT_RAM + (machine.GUEST_GIB << 30))
        self.assertLess(end, 1 << 40, "past what a guest can address under Hypervisor.framework")

    def test_the_arguments_name_the_tree_and_the_panel(self):
        args = machine.boot_args(0x1234)
        self.assertEqual(struct.unpack_from("<QQQQQQ", args, 40), (machine.PANEL, 0, 10240, 2560, 1664, 30))
        self.assertEqual(struct.unpack_from("<Q", args, 96)[0] - machine.VIRT_BASE + machine.RAM, machine.ADT)
        self.assertEqual(struct.unpack_from("<I", args, 104)[0], 0x1234)

    def test_a_run_judged_by_its_log_has_a_panel_twice_as_tall(self):
        self.assertEqual((machine.height(True), machine.height(False)), (1664, 3328))
        with tempfile.TemporaryDirectory() as d:
            guest.lay_out(Path(d), machine.height(False))
            args = (Path(d) / "args.bin").read_bytes()
        self.assertEqual(struct.unpack_from("<QQQ", args, 56), (10240, 2560, 3328))

    def test_emulated_timers_are_fiqs_and_a_mac_keeps_its_own(self):
        code = tick.code()
        words = struct.unpack(f"<{len(code) // 4}I", code)
        self.assertEqual(words.count(tick.STR_W6_X5), len(tick.WRITES))
        self.assertEqual(tick.WRITES[2][1] & tick.TIMERS, 0, "a timer in Group 1 is an IRQ")
        self.assertEqual(machine.stub(True), code + machine.stub())
        for accel in ("tcg", "hvf"):
            with mock.patch.object(guest, "lay_out", side_effect=InterruptedError) as laid, \
                    self.assertRaises(InterruptedError):
                guest.run("qemu", accel, Path("/t"), Path("/t/bench.bin"), 1)
            self.assertEqual(laid.call_args[1], {"timer_fiq": accel == "tcg"})

    def test_every_seeded_register_lies_in_a_window_of_the_tree(self):
        windows = [(machine.AIC, machine.AIC_LEN)] + [(d, machine.DART_LEN) for d in machine.DARTS]
        for at, value in machine.seeds():
            self.assertTrue(any(b <= at and at + len(value) <= b + n for b, n in windows), hex(at))
        self.assertEqual(len(machine.seeds()), 4)


class Run(unittest.TestCase):
    def go(self, how, seconds, height=machine.HEIGHT):
        with tempfile.TemporaryDirectory(prefix="nab-") as d:
            folder = Path(d)
            fake = folder / "qemu"
            known = f"#!{sys.executable}\nPANEL, ENDS = {machine.PANEL - machine.VIRT_RAM}, {how == 'ends'}\n"
            fake.write_text(known + FAKE)
            fake.chmod(0o755)
            out = guest.run(str(fake), "tcg", folder, folder / "bench.bin", seconds, height, samples=2)
            self.assertFalse((folder / "ram.img").exists(), "the RAM of the guest is left behind")
            return out

    def test_a_live_guest_gives_its_panel_registers_and_samples(self):
        raw, registers, samples, alive = self.go("lives", 2)
        self.assertEqual((raw[:4], len(raw)), (b"lit!", machine.STRIDE * machine.HEIGHT))
        self.assertIn("info registers -a", registers)
        self.assertEqual((samples, alive), ([(0xFFFF800109480040, 1)] * 2, True))

    def test_the_whole_of_a_taller_panel_is_read(self):
        raw = self.go("ends", 30, machine.LOG_HEIGHT)[0]
        self.assertEqual(len(raw), machine.STRIDE * machine.LOG_HEIGHT)

    def test_a_guest_that_ends_early_is_told_apart_and_its_panel_kept(self):
        raw, _, samples, alive = self.go("ends", 30)
        self.assertEqual((raw[:4], samples, alive), (b"lit!", [], False))

    def test_the_seeds_are_in_the_ram_the_guest_starts_with(self):
        with tempfile.TemporaryDirectory() as d:
            guest.lay_out(Path(d))
            with open(Path(d) / "ram.img", "rb") as ram:
                for at, value in machine.seeds():
                    ram.seek(at - machine.VIRT_RAM)
                    self.assertEqual(ram.read(len(value)), value)

    def test_apple_cores_are_the_cores_of_the_host_at_el2(self):
        line = " ".join(guest.command("qemu", "hvf", Path("/t"), Path("/t/bench.bin")))
        self.assertIn("-accel hvf -cpu host", line)
        self.assertIn("virtualization=on", line)
        self.assertIn(f"loader,file=/t/bench.bin,addr={machine.LOAD:#x}", line)


class Command(unittest.TestCase):
    def test_a_machine_without_apple_cores_is_refused_before_anything_is_built(self):
        tools = [f"--{t}=x" for t in ("enroll", "sign", "embed", "object", "capsule-sign", "objcopy")]
        for system, cpu in (("Linux", "aarch64"), ("Darwin", "x86_64")):
            with mock.patch("platform.system", return_value=system), \
                    mock.patch("platform.machine", return_value=cpu), \
                    mock.patch.object(subprocess, "run", side_effect=AssertionError("built")), \
                    self.assertRaisesRegex(SystemExit, "need macOS on Apple silicon"):
                main(["run", *tools])

    def test_a_counter_maps_to_the_elf_and_one_below_the_kernel_is_refused(self):
        self.assertEqual(symbol.address(0xFFFF8001094A20E4, 0x109480000, 0x40080000), 0x400A20E4)
        with self.assertRaisesRegex(ValueError, "below the kernel"):
            symbol.address(0xFFFF800109000000, 0x109480000, 0x40080000)

    def test_the_function_is_asked_for_at_the_address_in_the_elf(self):
        with tempfile.TemporaryDirectory() as d:
            path = Path(d) / "kernel.elf"
            path.write_bytes(elf_of(words(READ)))
            said = subprocess.CompletedProcess([], 0, "nonos::idle\n??:0\n")
            with mock.patch.object(symbol.subprocess, "run", return_value=said) as ran:
                self.assertEqual(symbol.find(path, 0xFFFF800109480004, 0x109480000), (0x40080004, "nonos::idle"))
            self.assertEqual(ran.call_args[0][0][-1], "0x40080004")


if __name__ == "__main__":
    unittest.main()
