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
"""The stick a USB cell boots from: a GPT the firmware reads in the block
size the stick gives, the ESP from 128 MiB, the store of the disk image left
where it was; the cell starts from it and waits for its lines."""

import os
import struct
import subprocess
import sys
import tempfile
import unittest
import uuid
import zlib
from pathlib import Path
from types import SimpleNamespace

from . import boot as boot_mod
from .cells import CELLS
from .qemu import command
from .stick import ENTRIES, ENTRY_LEN, ESP_START, ESP_TYPE, make, table_blocks, tables
from .usb import WAIT_SECS, lines

STICK = next(c for c in CELLS if c.name == "q35-usb-stick")
BIG = next(c for c in CELLS if c.name == "q35-usb-stick-4k")
UP = next(c for c in CELLS if c.name == "q35-up")


def header(raw):
    f = struct.unpack("<8sIII4xQQQQ16sQIII", raw[:92])
    zeroed = raw[:16] + b"\0" * 4 + raw[20:92]
    return dict(sig=f[0], size=f[2], crc_ok=zlib.crc32(zeroed) == f[3], mine=f[4], other=f[5], first=f[6],
                last=f[7], disk=uuid.UUID(bytes_le=f[8]), entries=f[9], count=f[10], entry_len=f[11],
                entries_crc=f[12])


class Table(unittest.TestCase):
    def test_both_headers_and_the_entry_read_back_in_each_block_size(self):
        disk, part = uuid.uuid4(), uuid.uuid4()
        for block in (512, 4096):
            total = (400 << 20) // block
            first = ESP_START // block
            primary, backup = tables(total, block, disk, part, first)
            n = table_blocks(block)
            self.assertEqual(primary[510:512], b"\x55\xaa")
            self.assertEqual(primary[446 + 4], 0xEE, "no protective MBR")
            main = header(primary[block:2 * block])
            spare = header(backup[n * block:])
            entries = primary[2 * block:2 * block + ENTRIES * ENTRY_LEN]
            for h, mine, other, at in ((main, 1, total - 1, 2), (spare, total - 1, 1, total - 1 - n)):
                self.assertEqual(h["sig"], b"EFI PART")
                self.assertTrue(h["crc_ok"], f"{block}: header CRC")
                self.assertEqual((h["mine"], h["other"], h["entries"]), (mine, other, at), block)
                self.assertEqual((h["first"], h["last"]), (2 + n, total - 2 - n), block)
                self.assertEqual(h["disk"], disk)
                self.assertEqual((h["count"], h["entry_len"]), (ENTRIES, ENTRY_LEN))
                self.assertEqual(h["entries_crc"], zlib.crc32(entries), f"{block}: entries CRC")
            self.assertEqual(backup[:ENTRIES * ENTRY_LEN], entries, "the backup entries differ")
            kind, unique = uuid.UUID(bytes_le=entries[:16]), uuid.UUID(bytes_le=entries[16:32])
            lo, hi = struct.unpack("<QQ", entries[32:48])
            self.assertEqual((kind, unique, lo, hi), (ESP_TYPE, part, first, total - 2 - n), block)
            self.assertEqual(entries[56:56 + 18].decode("utf-16-le"), "NONOS-ESP")
            self.assertLessEqual(len(primary), 256 * 512, f"{block}: the table reaches the store at LBA 256")

    def test_an_esp_outside_the_usable_blocks_is_refused(self):
        with self.assertRaises(ValueError):
            tables(1000, 512, uuid.uuid4(), uuid.uuid4(), 10)
        with self.assertRaises(ValueError):
            tables(1000, 512, uuid.uuid4(), uuid.uuid4(), 999)


class Make(unittest.TestCase):
    def setUp(self):
        d = tempfile.TemporaryDirectory()
        self.addCleanup(d.cleanup)
        self.dir = Path(d.name)
        self.esp = self.dir / "esp"
        (self.esp / "EFI" / "BOOT").mkdir(parents=True)
        (self.esp / "EFI" / "BOOT" / "BOOTX64.EFI").write_bytes(b"MZ" * 100)
        (self.esp / "startup.nsh").write_text("fs0:\n")
        self.disk = self.dir / "disk.img"
        with open(self.disk, "wb") as f:
            f.truncate(128 << 20)
            f.seek(256 * 512)
            f.write(b"STORE...")
        self.ran = []

    def run_tool(self, cmd, env):
        self.ran.append((cmd, env))
        return SimpleNamespace(returncode=0)

    def test_the_store_stays_and_the_esp_is_filled_at_128_mib(self):
        for block in (512, 4096):
            self.ran.clear()
            out = make(str(self.disk), str(self.esp), str(self.dir / f"stick{block}.img"), block, run=self.run_tool)
            data = Path(out).read_bytes()
            self.assertEqual(data[256 * 512:256 * 512 + 8], b"STORE...", "the store moved")
            self.assertEqual(data[block:block + 8], b"EFI PART", block)
            self.assertEqual(data[-block:-block + 8], b"EFI PART", f"{block}: no backup header")
            tools = [cmd[1] if cmd[0] == sys.executable else cmd[0] for cmd, _ in self.ran]
            self.assertEqual([os.path.basename(t) for t in tools], ["mformat", "nonos-fat-fill", "mcopy"])
            volume = f"{out}@@{ESP_START}"
            for cmd, env in self.ran:
                self.assertIn(volume, cmd, cmd)
                self.assertEqual(env["SOURCE_DATE_EPOCH"], "1767225600")
            mformat = self.ran[0][0]
            self.assertEqual("-S" in mformat, block != 512, mformat)
            if block != 512:
                code = int(mformat[mformat.index("-S") + 1])
                self.assertEqual(2 ** (code + 7), block, "mformat sector size code")

    def test_a_disk_past_the_esp_or_with_data_at_the_table_is_refused(self):
        with open(self.disk, "r+b") as f:
            f.truncate((128 << 20) + 512)
        with self.assertRaises(ValueError):
            make(str(self.disk), str(self.esp), str(self.dir / "s.img"), 512, run=self.run_tool)
        with open(self.disk, "r+b") as f:
            f.truncate(128 << 20)
            f.seek(600)
            f.write(b"x")
        with self.assertRaises(ValueError):
            make(str(self.disk), str(self.esp), str(self.dir / "s.img"), 512, run=self.run_tool)

    def test_a_failing_tool_fails_the_stick(self):
        with self.assertRaises(RuntimeError):
            make(str(self.disk), str(self.esp), str(self.dir / "s.img"), 512,
                 run=lambda cmd, env: SimpleNamespace(returncode=1))


class Machine(unittest.TestCase):
    PATHS = SimpleNamespace(qemu="qemu", esp={"usb": "/esp-usb", "up": "/esp-up"}, ovmf="code.fd", extra="")

    def test_a_usb_cell_starts_from_its_stick_and_no_other_cell_does(self):
        argv = command(STICK, self.PATHS, "kvm", "serial.log", "stick.img", "vars.fd")
        self.assertFalse([a for a in argv if "fat:rw" in a], "a USB cell kept the ESP folder")
        stick = [a for a in argv if a.startswith("usb-storage,")]
        self.assertEqual(len(stick), 1)
        self.assertIn("bootindex=0", stick[0])
        self.assertIn("file=stick.img,if=none,id=usbstick,format=raw", argv)
        up = command(UP, self.PATHS, "kvm", "serial.log", "blk.img", "vars.fd")
        self.assertIn("format=raw,file=fat:rw:/esp-up", up)
        self.assertFalse([a for a in up if "usb-storage" in a])

    def test_a_usb_cell_waits_for_the_lines_of_its_stick(self):
        self.assertEqual(lines(STICK), ["[DISK-PROBE] "])
        self.assertEqual(lines(BIG), ["[DISK-PROBE] "])
        self.assertEqual(lines(UP), [])
        self.assertGreaterEqual(WAIT_SECS, 90, "less than the probe minute and the stick half minute")


class Wait(unittest.TestCase):
    READY = "Handoff OK\nCapsules spawned\n[VFS] serving, store status 00\n[CENSUS] summary up=1\n"

    def boot_writing(self, text, secs=2):
        with tempfile.TemporaryDirectory() as d:
            log = Path(d) / "serial.log"
            script = f"printf '%s' {subprocess.list2cmdline([text])} > {log}; exec sleep 30"
            old = boot_mod.POLL
            boot_mod.POLL = 0.05
            try:
                return boot_mod.boot(["sh", "-c", script], log, 20, then=["[DISK-PROBE] "], then_secs=secs)
            finally:
                boot_mod.POLL = old

    def test_a_stick_line_after_ready_ends_the_wait(self):
        _, reached, ending = self.boot_writing(self.READY + "[DISK-PROBE] a store sector ...\n")
        self.assertEqual((reached, ending), (True, "ready"))

    def test_a_line_still_being_written_does_not_end_the_wait(self):
        text, _, ending = self.boot_writing(self.READY + "[DISK-PROBE] a store sector", secs=1)
        self.assertEqual(ending, "ready; not said in 1 s: [DISK-PROBE] ")
        self.assertTrue(text.endswith("a store sector"))

    def test_no_stick_line_is_said_in_the_ending_and_the_wait_has_its_own_limit(self):
        _, reached, ending = self.boot_writing(self.READY, secs=1)
        self.assertTrue(reached)
        self.assertEqual(ending, "ready; not said in 1 s: [DISK-PROBE] ")


if __name__ == "__main__":
    sys.exit(unittest.main())
