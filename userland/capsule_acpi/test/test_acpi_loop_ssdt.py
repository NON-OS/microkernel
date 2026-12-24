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
"""The acpi-loop SSDTs (acpi_loop_ssdt.py): the files checked in are what
their source makes, their lengths and checksums are a table's, the first is
one loop that never ends, and the second's two devices each loop in _INI.

    python3 -m unittest userland/capsule_acpi/test/test_acpi_loop_ssdt.py"""

import importlib.util
import unittest
from pathlib import Path

HERE = Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location("acpi_loop_ssdt", HERE / "acpi_loop_ssdt.py")
gen = importlib.util.module_from_spec(spec)
spec.loader.exec_module(gen)


class AcpiLoopSsdt(unittest.TestCase):
    def setUp(self):
        self.made = gen.made()

    def test_the_files_are_what_their_source_makes(self):
        for path, table in self.made.items():
            with self.subTest(path.name):
                self.assertEqual(path.read_bytes(), table)

    def test_each_is_a_table_its_length_and_checksum_say(self):
        for path, table in self.made.items():
            with self.subTest(path.name):
                self.assertEqual(table[:4], b"SSDT")
                self.assertEqual(int.from_bytes(table[4:8], "little"), len(table))
                self.assertEqual(sum(table) & 0xFF, 0)

    def test_the_first_is_a_loop_that_never_ends(self):
        self.assertEqual(self.made[gen.LOAD][gen.HEADER_LEN:], bytes([0xA2, 0x02, 0x01]))

    def test_the_seconds_devices_loop_in_ini_busy_and_asleep(self):
        aml = self.made[gen.INI][gen.HEADER_LEN:]
        for name, hid in (gen.BUSY, gen.ASLEEP):
            with self.subTest(name):
                self.assertIn(bytes([0x5B, 0x82]), aml)
                self.assertIn(name.encode() + b"\x08_HID\x0d" + hid.encode() + b"\x00", aml)
        self.assertEqual(aml.count(b"\x14"), 2, "two methods")
        self.assertEqual(aml.count(b"_INI"), 2)
        self.assertIn(gen.forever(b""), aml)
        self.assertIn(gen.forever(gen.sleep(gen.SLEEP_MS)), aml)


if __name__ == "__main__":
    unittest.main()
