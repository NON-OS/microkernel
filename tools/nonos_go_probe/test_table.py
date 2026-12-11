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
"""The call table of the kernel as the probe reads it, and the images it loads."""

import struct
import unittest

from nonos_go_probe import abi, answers, children, host_calls, image, services, tiny


class Table(unittest.TestCase):
    def setUp(self):
        self.table = abi.Table()

    def test_every_call_the_probe_answers_is_in_the_table(self):
        named = {**host_calls.CALLS, **answers.CALLS, **services.CALLS, **children.CALLS}
        self.assertEqual(len(named), 27)
        for name in named:
            self.assertTrue(self.table.known(abi.number(name)), name)

    def test_every_capability_a_gate_names_has_a_bit(self):
        for d in self.table.calls.values():
            self.assertGreaterEqual(self.table.mask(d.get("caps", []) + d.get("caps_any", [])), 0)

    def test_a_gate_asks_for_all_or_for_any(self):
        spawn = abi.number("MSPN")
        self.assertEqual(self.table.missing(spawn, 0x1 | 0x8 | 0x10), ["ProcessSpawn"])
        self.assertEqual(self.table.missing(spawn, 0x1 | 0x8 | 0x10 | 1 << 44), [])
        any_of = next(nr for nr, d in self.table.calls.items() if len(d.get("caps_any", [])) > 1)
        names = self.table.calls[any_of]["caps_any"]
        self.assertEqual(self.table.missing(any_of, 0), names)
        self.assertEqual(self.table.missing(any_of, self.table.mask(names[:1])), [])

    def test_a_number_reads_as_its_four_letters(self):
        self.assertEqual(abi.tag(0x4E50534D), "MSPN")
        self.assertEqual(abi.tag(60), "0x3c")


class Images(unittest.TestCase):
    def test_the_tiny_image_is_a_static_pie_with_one_relative_relocation(self):
        img = image.Image(tiny.build())
        self.assertEqual(img.faults(), [])
        at = tiny.BASE + tiny.CODE + tiny.code(7)[1]
        self.assertEqual(img.relocations(), [(at, at + 8)])

    def test_what_is_not_a_nonos_program_is_named(self):
        self.assertEqual(image.Image(tiny.build(machine=183, kind=1027)).faults(), ["machine 183, not 62"])
        self.assertEqual(image.Image(tiny.build(machine=183, kind=1027)).faults(image.EM_AARCH64), [])
        self.assertEqual(image.Image(tiny.build(machine=183)).faults(image.EM_AARCH64),
                         ["relocation 0 is of kind 8, not relative"])
        data = bytearray(tiny.build())
        struct.pack_into("<H", data, 16, 2)
        self.assertEqual(image.Image(bytes(data)).faults(), ["not position independent (ET_DYN)"])
        struct.pack_into("<Q", data, 0x120, 1)
        self.assertIn("needs a shared library", image.Image(bytes(data)).faults())
        with self.assertRaises(image.Refused):
            image.Image(b"#!/bin/sh\n" + bytes(64))

    def test_relocations_are_applied_at_the_load_address(self):
        class Memory(dict):
            def read(self, addr, n):
                return bytes(n)

            def write(self, addr, data):
                self[addr] = data

        memory, base = Memory(), 0x7000_0000_0000
        img = image.Image(tiny.build())
        image.relocate(img, memory, base)
        (off, addend), = img.relocations()
        self.assertEqual(memory, {base + off: struct.pack("<Q", base + addend)})


if __name__ == "__main__":
    unittest.main()
