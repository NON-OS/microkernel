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

"""The battery SSDT for a QEMU guest; nothing here starts QEMU. The fixtures
the AML proofs load (nonos_aml_proofs, power/qemu_battery) are held equal to
what the tool writes."""

import io
import os
import sys
import tempfile
import unittest
from contextlib import redirect_stdout

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.dirname(HERE))

from nonos_qemu import battery  # noqa: E402

FIXTURES = os.path.join(HERE, "..", "..", "userland", "nonos_aml_proofs", "src", "tests",
                        "power", "qemu_battery")
CASES = {"low": (5, False, None), "charging": (40, True, None), "full": (100, False, True),
         "held": (80, False, True)}


class Table(unittest.TestCase):
    def test_every_byte_sums_to_zero_and_the_length_is_the_tables(self):
        for args in CASES.values():
            t = battery.ssdt(*args)
            self.assertEqual(t[:4], b"SSDT")
            self.assertEqual(int.from_bytes(t[4:8], "little"), len(t))
            self.assertEqual(sum(t) % 256, 0)

    def test_the_proofs_load_what_the_tool_writes(self):
        for n, args in CASES.items():
            with open(os.path.join(FIXTURES, f"{n}.hex")) as f:
                self.assertEqual(f.read().strip(), battery.ssdt(*args).hex(), n)

    def test_the_battery_and_adapter_ids_are_the_ones_the_capsule_looks_for(self):
        self.assertEqual(battery.eisa("PNP0C0A"), 0x0A0C_D041)
        t = battery.ssdt(50)
        self.assertIn(b"\x0c" + (0x0A0C_D041).to_bytes(4, "little"), t)
        self.assertIn(b"\x0dACPI0003\x00", t)

    def test_five_percent_is_low_but_above_the_power_off_line(self):
        left = battery.FULL_MWH * 5 // 100
        self.assertGreater(left, battery.FULL_MWH * battery.LOW_PCT // 100)
        self.assertLessEqual(left, battery.FULL_MWH * battery.WARNING_PCT // 100)


class State(unittest.TestCase):
    def test_charging_discharging_or_held(self):
        self.assertEqual(battery.state_bits(True, True), 2)
        self.assertEqual(battery.state_bits(False, False), 1)
        self.assertEqual(battery.state_bits(False, True), 0)

    def test_a_charge_past_the_ends_or_charging_off_the_charger_is_refused(self):
        for bad in ((-1,), (101,), (50, True, False)):
            with self.assertRaises(ValueError):
                battery.ssdt(*bad)


class Encoding(unittest.TestCase):
    def test_a_pkglength_counts_itself(self):
        self.assertEqual(battery.pkglen(10), bytes([11]))
        self.assertEqual(battery.pkglen(62), bytes([63]))
        long = battery.pkglen(100)
        self.assertEqual(long[0] >> 6, 1)
        self.assertEqual((long[0] & 0xF) | long[1] << 4, 102)

    def test_integers_take_the_shortest_form(self):
        self.assertEqual(battery.integer(0), b"\x00")
        self.assertEqual(battery.integer(1), b"\x01")
        self.assertEqual(battery.integer(0x1F), b"\x0a\x1f")
        self.assertEqual(battery.integer(50_000), b"\x0b\x50\xc3")


class Command(unittest.TestCase):
    def test_it_writes_the_table_and_says_how_to_pass_it(self):
        with tempfile.TemporaryDirectory() as d:
            out = os.path.join(d, "bat.aml")
            said = io.StringIO()
            with redirect_stdout(said):
                self.assertEqual(battery.main(["--percent", "5", "--out", out]), 0)
            with open(out, "rb") as f:
                self.assertEqual(f.read(), battery.ssdt(5))
            self.assertEqual(said.getvalue().strip(), f'NONOS_QEMU_EXTRA="-acpitable file={out}"')


if __name__ == "__main__":
    unittest.main()
