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
"""The net names a capsule needs a peer for: only with Network in its
ceiling (ipc_peers_net.py)."""

import os
import sys
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

from ipc_peers_net import NETWORK, reachable  # noqa: E402

FOUND = {"net.dns", "net.sockets", "vfs_pool", "network.ui"}


class Reachable(unittest.TestCase):
    def test_no_network_drops_only_the_net_root(self):
        self.assertEqual(reachable({"caps_ceiling": "0x159"}, FOUND), {"vfs_pool", "network.ui"})

    def test_network_in_the_ceiling_keeps_every_name(self):
        self.assertEqual(reachable({"caps_ceiling": hex(0x159 | NETWORK)}, FOUND), FOUND)

    def test_network_is_bit_two(self):
        self.assertEqual(NETWORK, 0x4)


if __name__ == "__main__":
    unittest.main()
