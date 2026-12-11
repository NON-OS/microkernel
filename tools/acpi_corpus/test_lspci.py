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

"""The lspci reader: each field from its place on the first line of a function,
prog-if as 0 where lspci leaves it out, and the output of the two ways lspci
loses ids set aside by name."""

import unittest

from acpi_corpus.lspci import Refused, functions

REPORT = """00:00.0 Host bridge [0600]: Intel Corporation Device [8086:9a36] (rev 01)
\tSubsystem: Intel Corporation Device [8086:7270]
\tKernel driver in use: igen6_edac

00:14.0 USB controller [0c03]: Intel Corporation Device [8086:a0ed] (rev 20) (prog-if 30 [XHCI])
\tSubsystem: Device [1d05:1194]

01:00.0 VGA compatible controller [0300]: Advanced Micro Devices, Inc. [AMD/ATI] Topaz XT [Radeon R7 M260] [1002:6900] (rev c1)
0001:02:00.0 Non-Volatile memory controller [0108]: Samsung Electronics Co Ltd Device [144d:a80a] (prog-if 02 [NVM Express])
"""


class Read(unittest.TestCase):
    def test_fields(self):
        kept, aside = functions(REPORT)
        self.assertEqual(kept, [
            ("0000:00:00.0", 0x06, 0x00, 0x00, 0x8086, 0x9a36),
            ("0000:00:14.0", 0x0C, 0x03, 0x30, 0x8086, 0xa0ed),
            ("0000:01:00.0", 0x03, 0x00, 0x00, 0x1002, 0x6900),
            ("0001:02:00.0", 0x01, 0x08, 0x02, 0x144d, 0xa80a),
        ])
        self.assertEqual(aside, [])

    def test_lost_ids_are_set_aside_by_name(self):
        cut = "ff:13.0 System peripheral [0880]: Intel Corporation Xeon E7 v3 Registers [8086... (rev 02)\n"
        spliced = "02:00.0 Ethernet controller [0200]: Realtek RTL8111/8168pcilib: sysfs_read_vpd: read failed\n"
        odd = "03:00.0 Ethernet controller 0200: no brackets at all\n"
        kept, aside = functions(REPORT + cut + spliced + odd)
        self.assertEqual(len(kept), 4)
        self.assertEqual([name for _, name in aside],
                         ["ids-cut-by-lspci", "pcilib-message-in-line", "unreadable-function"])

    def test_a_report_with_no_function(self):
        with self.assertRaises(Refused) as cm:
            functions("lspci: Unable to load libkmod resources\n")
        self.assertEqual(cm.exception.name, "no-functions")


if __name__ == "__main__":
    unittest.main()
