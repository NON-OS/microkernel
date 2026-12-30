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
"""ipc_bands.py: a High program that names a Normal one with no row fails,
as does a row with no pair, a bound that is gone, zero or unused, and a
name that computes long in the High band; the High band is read from the
kernel's band arrays and registry tables, comments left out."""

import os
import sys
import tempfile
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)

import ipc_bands  # noqa: E402

ENTRY = {"dir": "nowhere"}


def row(caller, callee, verdict="never-waits", why="looked up", **more):
    return dict(caller=caller, callee=callee, verdict=verdict, why=why, **more)


class Judge(unittest.TestCase):
    def test_a_new_pair_with_no_row_fails_by_name(self):
        bad = ipc_bands.judge({("driver.a0", "vfs_pool"): ENTRY}, {"pair": []}, {"driver.a0"})
        self.assertEqual(len(bad), 1)
        self.assertIn("driver.a0 -> vfs_pool: a High program names a Normal one with no row", bad[0])

    def test_a_pair_with_its_row_passes(self):
        self.assertEqual(ipc_bands.judge({("a", "b"): ENTRY}, {"pair": [row("a", "b")]}, {"a"}), [])

    def test_a_row_with_no_pair_or_no_why_fails(self):
        self.assertIn("a row for a pair the code no longer has",
                      ipc_bands.judge({}, {"pair": [row("a", "b")]}, {"a"})[0])
        self.assertIn("a why", ipc_bands.judge({("a", "b"): ENTRY}, {"pair": [row("a", "b", why=" ")]}, {"a"})[0])

    def test_a_name_that_computes_long_may_not_be_high(self):
        table = {"pair": [], "never_high": {"names": ["app.*", "crypto_pool"]}}
        bad = ipc_bands.judge({}, table, {"app.prove", "crypto_pool", "compositor"})
        self.assertEqual(len(bad), 2)
        self.assertTrue(all("may never be" in b for b in bad))
        self.assertEqual(ipc_bands.judge({}, table, {"compositor"}), [])


class Bound(unittest.TestCase):
    def crate(self, text, use):
        d = tempfile.mkdtemp()
        os.makedirs(os.path.join(d, "src"))
        with open(os.path.join(d, "src", "wait.rs"), "w") as f:
            f.write(text)
        with open(os.path.join(d, "src", "main.rs"), "w") as f:
            f.write(use)
        return os.path.join(d, "src", "wait.rs")

    def test_a_bound_above_zero_that_a_call_uses_holds(self):
        path = self.crate("pub const WAIT_MS: u64 = 1_500;\n", "fn f() { call(WAIT_MS); }\n")
        self.assertIsNone(ipc_bands.bound_problem(ENTRY, path + ":WAIT_MS"))

    def test_a_zero_unused_or_missing_bound_fails(self):
        zero = self.crate("pub const WAIT_MS: u64 = 0;\n", "fn f() { call(WAIT_MS); }\n")
        self.assertIn("above zero", ipc_bands.bound_problem(ENTRY, zero + ":WAIT_MS"))
        unused = self.crate("pub const WAIT_MS: u64 = 5;\n", "// WAIT_MS\nfn f() {}\n")
        self.assertIn("bounds no call", ipc_bands.bound_problem(ENTRY, unused + ":WAIT_MS"))
        self.assertIn("no such", ipc_bands.bound_problem(ENTRY, "/nonexistent.rs:WAIT_MS"))


class High(unittest.TestCase):
    def test_the_band_arrays_and_registry_drivers_are_high_comments_left_out(self):
        root = tempfile.mkdtemp()
        files = {
            ipc_bands.BAND_FILES[0]: '// "commented" \nconst A: [&str; 2] = ["compositor", "driver.x0"];\n'
                                     'fn f() { let s = "not.banded"; }\n',
            ipc_bands.BAND_FILES[1]: 'pub(super) const B: [&str; 1] = ["driver.vm0"];\n',
            ipc_bands.REGISTRY[0]: 'pub const D: &[&str] = &["driver.gpu0"];\n',
            ipc_bands.REGISTRY[1]: 'pub const N: &[(&str, u16)] = &[("driver.nic0", 1)];\n',
            ipc_bands.REGISTRY[2]: 'pub const U: &[&str] = &["driver.xhci0"];\n',
        }
        for rel, text in files.items():
            os.makedirs(os.path.dirname(os.path.join(root, rel)), exist_ok=True)
            with open(os.path.join(root, rel), "w") as f:
                f.write(text)
        self.assertEqual(ipc_bands.high(root),
                         {"compositor", "driver.x0", "driver.vm0", "driver.gpu0", "driver.nic0", "driver.xhci0"})

    def test_the_tree_holds_the_stall_pair_high(self):
        band = ipc_bands.high()
        self.assertTrue({"driver.usb_msc0", "driver.xhci0", "net.core"} <= band)
        self.assertNotIn("vfs_pool", band)


if __name__ == "__main__":
    unittest.main()
