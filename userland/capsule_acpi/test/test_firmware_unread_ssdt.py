#!/usr/bin/env python3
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
"""The lid-open and unread SSDTs (firmware_unread_ssdt.py): the files
checked in are what their source makes, each a table by length and
checksum, the lid's _LID says open in one and answers a string in the
other, the battery is there with its capacity given and its charge not,
and the routing table holds one entry to keep and one to refuse.

    python3 -m unittest userland/capsule_acpi/test/test_firmware_unread_ssdt.py"""

import importlib.util
import unittest
from pathlib import Path

HERE = Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location("firmware_unread_ssdt", HERE / "firmware_unread_ssdt.py")
gen = importlib.util.module_from_spec(spec)
spec.loader.exec_module(gen)


class FirmwareUnreadSsdt(unittest.TestCase):
    def tables(self):
        return {gen.LID_OPEN: gen.lid_open(), gen.UNREAD: gen.unread()}

    def test_the_files_are_what_their_source_makes(self):
        for path, made in self.tables().items():
            with self.subTest(path=path.name):
                self.assertEqual(path.read_bytes(), made)

    def test_each_is_a_table_by_length_and_checksum(self):
        for path, made in self.tables().items():
            with self.subTest(path=path.name):
                self.assertEqual(made[:4], b"SSDT")
                self.assertEqual(int.from_bytes(made[4:8], "little"), len(made))
                self.assertEqual(sum(made) & 0xFF, 0)
                self.assertEqual(made[10:16], b"NONOS ")

    def test_the_lid_says_open_in_one_and_a_string_in_the_other(self):
        hid = b"_HID" + bytes([0x0C]) + gen.LID_HID.to_bytes(4, "little")
        lid_open, unread = gen.lid_open(), gen.unread()
        self.assertIn(hid, lid_open)
        self.assertIn(b"_LID" + bytes([0x00, 0xA4, 0x0A, 0x01]), lid_open)
        self.assertIn(hid, unread)
        self.assertIn(b"_LID" + bytes([0x00, 0xA4, 0x0D]) + b"open\x00", unread)

    def test_the_battery_is_there_with_its_capacity_and_not_its_charge(self):
        unread = gen.unread()
        self.assertNotIn(b"BAT9", gen.lid_open())
        self.assertIn(b"_HID" + bytes([0x0C]) + gen.BATTERY_HID.to_bytes(4, "little"), unread)
        self.assertIn(b"_STA" + bytes([0x00, 0xA4, 0x0A, gen.BATTERY_STA]), unread)
        self.assertEqual(gen.BATTERY_STA & 0x10, 0x10, "the battery-present bit")
        self.assertIn(b"_BIF" + bytes([0x00, 0xA4, 0x12]), unread)
        self.assertIn(b"_BST" + bytes([0x00, 0xA4, 0x0D]) + b"unknown\x00", unread)
        self.assertEqual(len(gen.BIF) + len(gen.BIF_TEXT), 13, "_BIF's thirteen elements")

    def test_the_routing_table_holds_one_to_keep_and_one_to_refuse(self):
        unread = gen.unread()
        self.assertNotIn(b"PRT9", gen.lid_open())
        self.assertIn(b"PRT9", unread)
        self.assertIn(b"_PRT" + bytes([0x12]), unread)
        self.assertLessEqual(gen.PRT_KEPT[1], 3, "a pin of INTA to INTD")
        self.assertGreater(gen.PRT_REFUSED[1], 3, "a pin past INTD")
        for entry in (gen.PRT_KEPT, gen.PRT_REFUSED):
            self.assertIn(gen.prt_entry(entry), unread)
