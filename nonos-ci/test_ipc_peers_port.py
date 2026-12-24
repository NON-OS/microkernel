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
"""The services a capsule reaches by a port constant are in its peer list
(ipc_peers.py): power calls acpi on 4530 before every soft-off."""

import json
import os
import sys
import tempfile
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)

import ipc_peers  # noqa: E402

ROOT = os.path.dirname(HERE)


def entry(dir_, service, instances=""):
    return {"dir": dir_, "service_endpoint": service, "reply_endpoint": "",
            "instance_endpoints": instances}


class Ported(unittest.TestCase):
    def test_a_port_constant_names_the_service_on_that_port(self):
        by_port = ipc_peers.ports([entry("a", "service:4530:acpi", "service:4446:power.off")])
        self.assertEqual(by_port, {4530: "acpi", 4446: "power.off"})
        with tempfile.TemporaryDirectory() as d:
            with open(os.path.join(d, "call.rs"), "w") as f:
                f.write("const ACPI_PORT: u64 = 4_530;\nconst WAIT_MS: u64 = 4446;\n")
            with open(os.path.join(d, "call_tests.rs"), "w") as f:
                f.write("const OFF_PORT: u64 = 4446;\n")
            self.assertEqual(ipc_peers.ported(d, by_port), {"acpi"})

    def test_power_lists_every_service_it_calls_by_port(self):
        os.chdir(ROOT)
        with open(ipc_peers.CATALOGUE, encoding="utf-8") as f:
            catalogue = json.load(f)
        power = next(e for e in catalogue if e["dir"] == "userland/capsule_power")
        found = ipc_peers.named(power, ipc_peers.names(), set(), ipc_peers.ports(catalogue))
        self.assertIn("acpi", found)
        peers = ipc_peers.declared(ipc_peers.capsule_mk(power))
        for n in found:
            self.assertTrue(any(ipc_peers.covers(p, n) for p in peers), n)

    def test_a_send_meant_to_be_refused_stays_off_the_list(self):
        # Each name kept off a list is one the capsule never sends to: the
        # attack capsule's refused wm, the stage reaper's process names read
        # with MkProcStat (spawn_proof) and libc's uncalled restart (power).
        # and the Linux box's whole set, never a send of a box-only build.
        self.assertEqual(ipc_peers.OFF_LIST, {"capsule_attack": {"wm"},
                                              "capsule_stage_reaper": {"spawn_proof", "power"},
                                              "capsule_linux_box": {
            "app.audio_player", "app.browser", "app.calculator", "app.file_manager",
            "app.image_viewer", "app.nonos_wallet", "app.simplex", "app.store",
            "app.text_editor", "app.video_player", "clipboard", "compositor", "crypto_pool",
            "desktop_shell", "input_router", "policy", "power", "wm",
        }})


if __name__ == "__main__":
    unittest.main()
