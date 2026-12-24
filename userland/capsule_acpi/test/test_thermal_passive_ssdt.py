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
"""The thermal-passive SSDT (thermal_passive_ssdt.py): the file checked in is
what its source makes, its length and checksum are a table's, and its zone
is past passive and below hot and critical, so no shutdown follows.

    python3 -m unittest userland/capsule_acpi/test/test_thermal_passive_ssdt.py"""

import importlib.util
import unittest
from pathlib import Path

HERE = Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location("thermal_passive_ssdt", HERE / "thermal_passive_ssdt.py")
gen = importlib.util.module_from_spec(spec)
spec.loader.exec_module(gen)


class ThermalPassiveSsdt(unittest.TestCase):
    def setUp(self):
        self.made = gen.ssdt()
        self.kept = gen.OUT.read_bytes()

    def test_the_file_is_what_its_source_makes(self):
        self.assertEqual(self.kept, self.made)

    def test_its_length_and_checksum_are_a_tables(self):
        self.assertEqual(self.kept[:4], b"SSDT")
        self.assertEqual(int.from_bytes(self.kept[4:8], "little"), len(self.kept))
        self.assertEqual(len(self.kept), 94)
        self.assertEqual(sum(self.kept) & 0xFF, 0)
        self.assertEqual(self.kept[10:16], b"NONOS ")
        self.assertEqual(self.kept[16:24], b"TZPASSIV")

    def test_one_change_breaks_the_checksum(self):
        for at in range(len(self.kept)):
            with self.subTest(at=at):
                bad = bytearray(self.kept)
                bad[at] ^= 0x01
                self.assertNotEqual(sum(bad) & 0xFF, 0)

    def test_the_zone_is_past_passive_and_below_hot_and_critical(self):
        t = dict(gen.TRIPS)
        self.assertGreaterEqual(t["_TMP"], t["_PSV"])
        self.assertLess(t["_TMP"], t["_HOT"])
        self.assertLess(t["_TMP"], t["_CRT"])
        self.assertLess(t["_HOT"], t["_CRT"])
        # The range the ACPI service believes (nonos_aml thermal/temp.rs).
        self.assertTrue(all(2232 <= v <= 4732 for v in t.values()))

    def test_the_zone_is_one_thermal_zone_in_the_tz_scope(self):
        body = self.kept[gen.HEADER_LEN:]
        self.assertEqual(body[0], 0x10)
        self.assertIn(b"\\_TZ_", body[:8])
        self.assertEqual(body.count(bytes([0x5B, 0x85])), 1)
        for name, value in gen.TRIPS:
            self.assertIn(name.encode() + bytes([0x00, 0xA4, 0x0B]) + value.to_bytes(2, "little"), body)

    def test_a_long_body_takes_a_two_byte_length(self):
        self.assertEqual(gen.pkg_length(b"\0" * 62)[:1], bytes([63]))
        self.assertEqual(gen.pkg_length(b"\0" * 63)[:2], bytes([0x40 | 1, 4]))
        with self.assertRaises(ValueError):
            gen.pkg_length(b"\0" * 4095)


if __name__ == "__main__":
    unittest.main()
