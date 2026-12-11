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

"""The calls the probe hands to the host, held first to what the kernel
takes."""

import unittest

from nonos_go_probe import fakes, host_calls


class Host(unittest.TestCase):
    def setUp(self):
        self.p = fakes.process(5)
        self.t = fakes.thread(self.p)
        self.m = fakes.machine(self.p)

    def mmap(self, addr, length, prot=3):
        return host_calls.mmap(self.m, self.t, (addr, length, prot, 0, 0, 0))

    def test_a_mapping_of_no_length_too_long_or_off_a_page_is_refused(self):
        self.assertEqual(self.mmap(0, 0), ("value", -22))
        self.assertEqual(self.mmap(0, host_calls.MAX_MMAP + 1), ("value", -22))
        self.assertEqual(self.mmap(0x7000_0001, 4096), ("value", -22))

    def test_a_mapping_goes_to_the_host_anonymous_and_never_over_another(self):
        kind, nr, args, post = self.mmap(0, host_calls.MAX_MMAP)
        self.assertEqual((kind, nr, args[:4]), ("linux", 9, (0, host_calls.MAX_MMAP, 3, 0x22)))
        kind, nr, args, post = self.mmap(0x7000_0000, 4096, prot=7)
        self.assertEqual(args[:4], (0x7000_0000, 4096, 7, 0x22 | 0x100000))
        self.assertEqual((post(-17), post(0x7000_0000)), (-22, 0x7000_0000))


if __name__ == "__main__":
    unittest.main()
