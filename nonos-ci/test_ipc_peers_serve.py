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
"""A window that calls its served box lists the box's name: the wire's
prefix and the capsule of the kernel's table (ipc_peers.py served). SimpleX
looked up linux.serve.app.simplex with it off its list, and every lookup
was refused."""

import json
import os
import re
import sys
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)

import ipc_peers  # noqa: E402

ROOT = os.path.dirname(HERE)
SIMPLEX = "userland/capsule_simplex_ui"
# The list as it stood when the first image with SimpleX was booted.
BEFORE = "app.* clipboard compositor desktop_shell input_router net.dns net.sockets policy power vfs_pool wm"


def covered(peers, name):
    return any(ipc_peers.covers(p, name) for p in peers)


class Served(unittest.TestCase):
    def setUp(self):
        os.chdir(ROOT)
        with open(ipc_peers.CATALOGUE, encoding="utf-8") as f:
            self.catalogue = json.load(f)
        self.simplex = next(e for e in self.catalogue if e["dir"] == SIMPLEX)

    def found(self):
        return ipc_peers.named(self.simplex, ipc_peers.names(), set(), ipc_peers.ports(self.catalogue))

    def test_each_box_the_kernel_serves_is_a_known_name(self):
        self.assertIn("linux.serve.app.simplex", ipc_peers.served())

    def test_the_wire_and_the_kernel_build_the_name_with_one_prefix(self):
        with open("src/services/registry/serve_rule.rs", "rb") as f:
            kernel = re.search(rb'SERVE_PREFIX\s*:\s*&str\s*=\s*"([^"]+)"', f.read()).group(1)
        with open(ipc_peers.WIRE_OPS_FILE, "rb") as f:
            wire = ipc_peers.WIRE_PREFIX.search(f.read()).group(1)
        self.assertEqual(kernel, wire)

    def test_simplex_names_its_box_and_the_old_list_did_not_cover_it(self):
        found = self.found()
        self.assertIn("linux.serve.app.simplex", found)
        self.assertFalse(covered(BEFORE.split(), "linux.serve.app.simplex"))
        peers = ipc_peers.declared(ipc_peers.capsule_mk(self.simplex))
        self.assertIn("linux.serve.app.simplex", peers, "the exact name, not a pattern")
        for n in sorted(found):
            self.assertTrue(covered(peers, n), n)

    def test_a_served_box_is_always_named_one_by_one(self):
        boxes = {"linux.serve.app.a", "linux.serve.app.b", "linux.serve.app.c"}
        self.assertEqual(ipc_peers.collapse(boxes), sorted(boxes))


if __name__ == "__main__":
    unittest.main()
