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

"""The doctor lines: each threshold on both sides, and a port another
listener holds named as taken."""

import socket
import unittest

from nonos_doctor import (BOOT_CORES, GATE_FREE_GB, cores_line, disk_line, port_free, ports_line)

GB = 1 << 30


class Lines(unittest.TestCase):
    def test_disk_is_judged_by_the_gate_floor(self):
        self.assertTrue(disk_line(GATE_FREE_GB * GB).startswith("ok"))
        low = disk_line((GATE_FREE_GB - 1) * GB)
        self.assertTrue(low.startswith("note"))
        self.assertIn(f"{GATE_FREE_GB - 1} GB free", low)

    def test_cores_are_judged_by_the_boot(self):
        self.assertTrue(cores_line(BOOT_CORES).startswith("ok"))
        self.assertTrue(cores_line(BOOT_CORES - 1).startswith("note"))

    def test_a_taken_port_is_named(self):
        self.assertTrue(ports_line([(2222, True), (8080, True)]).startswith("ok"))
        line = ports_line([(2222, True), (8080, False)])
        self.assertTrue(line.startswith("note  port 8080 in use"))

    def test_a_listening_port_is_not_free(self):
        s = socket.socket()
        s.bind(("localhost", 0))
        s.listen(1)
        try:
            self.assertFalse(port_free(s.getsockname()[1]))
        finally:
            s.close()


if __name__ == "__main__":
    unittest.main()
