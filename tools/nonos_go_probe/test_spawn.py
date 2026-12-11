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

"""The bounds a spawn is held to, as the kernel holds it."""

import struct
import tempfile
import unittest

from nonos_go_probe import fakes, spawn
from nonos_go_probe.test_calls import ask

SPAWN = 1 << 44
BLOCK = b"\x01nonos-start/1\0cwd=/\0\x01\0/go/bin/go.elf\0version"


def request(p, elf=64, cert=24, manifest=24, trailer=24, args=len(BLOCK), word=0, head=b"\x7fELF"):
    """Places a spawn request in the memory of p and answers its address."""
    p.mem.write(0x1000, head + bytes(max(elf - len(head), 0)))
    p.mem.write(0x2000, BLOCK)
    p.mem.write(0x10, struct.pack("<QQQQQQIIIIII", 0x1000, 0, 0, 0, 0, 0x2000,
                                  elf, cert, manifest, trailer, args, word))
    return 0x10


class Spawn(unittest.TestCase):
    def setUp(self):
        self.p = fakes.process(5, caps=SPAWN)
        self.t = fakes.thread(self.p)
        self.work = tempfile.TemporaryDirectory()
        self.addCleanup(self.work.cleanup)
        self.m = fakes.machine(self.p, work=self.work.name)

    def spawn(self, **fields):
        return ask(spawn.spawn, self.m, self.t, request(self.p, **fields))

    def test_the_request_is_held_to_the_kernel_bounds(self):
        self.assertEqual(self.spawn(args=4097), -22)
        self.assertEqual(self.spawn(args=0), -22)
        self.assertEqual(self.spawn(elf=0), -22)
        self.assertEqual(self.spawn(word=0x4), -22)
        self.assertEqual(self.spawn(manifest=(64 << 10) + 1), -22)
        self.assertEqual(self.spawn(trailer=0), -22)

    def test_a_program_with_no_certificate_is_refused_and_noted(self):
        self.assertEqual(self.spawn(cert=0), -13)
        self.assertIn("no certificate", self.m.notes[0])

    def test_an_image_over_the_bound_is_refused_and_named(self):
        self.assertEqual(self.spawn(elf=(16 << 20) + 1), -22)
        self.assertEqual(self.m.notes, ["spawn of /go/bin/go.elf: an image of 16777217 bytes "
                                        "is over the kernel bound of 16777216"])

    def test_a_lifted_bound_goes_on_to_the_image_itself(self):
        self.m.lift = True
        self.assertEqual(self.spawn(elf=(16 << 20) + 1), -8)
        self.assertEqual(len(self.m.notes), 2)
        self.assertIn("not a little-endian ELF64", self.m.notes[1])

    def test_a_sixty_fifth_live_child_is_refused(self):
        for pid in range(100, 164):
            self.m.procs[pid] = fakes.process(pid, parent=self.p)
        self.assertEqual(self.spawn(), -11)

    def test_a_seventeenth_generation_is_refused(self):
        for pid in range(200, 200 + spawn.MAX_DEPTH - 1):
            self.p.parent = fakes.process(pid, parent=self.p.parent)
        self.assertEqual(self.spawn(), -8)
        self.p.parent = fakes.process(300, parent=self.p.parent)
        self.assertEqual(self.spawn(), -11)

    def test_a_child_image_cut_short_is_not_started(self):
        self.assertEqual(self.spawn(elf=30, head=b"\x7fELF\x02\x01"), -8)
        self.assertIn("cut short", self.m.notes[0])


if __name__ == "__main__":
    unittest.main()
