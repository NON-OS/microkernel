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
"""A name counts as a peer when it reaches a lookup or a call, and only
then (ipc_peers_reach.py): a process-table name is none, a name looked up,
handed back or handed to a closure is one."""

import json
import os
import sys
import tempfile
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
os.chdir(os.path.dirname(HERE))

import ipc_peers  # noqa: E402
from ipc_peers_reach import Crates, rs_files  # noqa: E402

LIBC = b"""
const N_LOOKUP: i64 = tag4(b"MSVL");
pub fn service_lookup(name: &[u8]) -> i64 { call_raw(N_LOOKUP, name) }
pub fn power_restart() { service_lookup(b"power"); }
pub fn proc_stat(buf: &mut [u8]) -> i64 { call_raw(tag4(b"MPST"), buf) }
"""

REAPER = b"""
const OTHERS: [&[u8]; 1] = [b"spawn_proof"];
fn any_running(names: &[&[u8]]) -> bool {
    let mut b = [0u8; 8];
    proc_stat(&mut b) > 0 && names.iter().any(|n| n.len() == 3)
}
fn others_done() -> bool { any_running(&OTHERS) }
fn main() { if others_done() { service_lookup(b"installer"); } }
"""

FLOWS = b"""
struct Hosts { names: &'static [&'static str] }
const HOSTS: &[&str] = &["driver.xhci0"];
fn hosts() -> Hosts { Hosts { names: HOSTS } }
enum Driver { Nvme }
impl Driver {
    fn service(self) -> Option<&'static [u8]> { Some(b"driver.nvme0") }
}
fn admits(owner_of: impl Fn(&[u8]) -> Option<u32>) -> bool {
    [&b"payment"[..]].iter().any(|n| owner_of(n).is_some())
}
fn is_store(name: &[u8]) -> bool { name == b"app.store" }
fn main() {
    for h in hosts().names { service_lookup(h.as_bytes()); }
    let d = Driver::Nvme;
    service_lookup(d.service().unwrap_or(b""));
    admits(|n| Some(service_lookup(n) as u32));
    is_store(b"x");
}
"""


class Reach(unittest.TestCase):
    def counted(self, own, libc=LIBC):
        with tempfile.TemporaryDirectory() as d:
            paths = []
            for name, text in (("libc.rs", libc), ("own.rs", own)):
                paths.append(os.path.join(d, name))
                with open(paths[-1], "wb") as f:
                    f.write(text)
            Crates.parsed.clear()
            crates = Crates(ipc_peers.LITERAL, ipc_peers.COMMENT, ipc_peers.MOUNT)
            crates.add(paths[0], False)
            crates.add(paths[1], True)
            return crates.counted()

    def test_a_process_table_name_is_no_peer(self):
        found = self.counted(REAPER)
        self.assertNotIn("spawn_proof", found)
        self.assertIn("installer", found)

    def test_a_dependency_function_the_capsule_never_names_adds_no_peer(self):
        self.assertNotIn("power", self.counted(REAPER))
        self.assertIn("power", self.counted(REAPER + b"fn reboot() { power_restart(); }\n"))

    def test_the_same_name_looked_up_is_a_peer(self):
        found = self.counted(REAPER.replace(b"any_running(&OTHERS)",
                                            b"service_lookup(OTHERS[0]) == 0"))
        self.assertIn("spawn_proof", found)

    def test_a_name_handed_back_or_to_a_closure_is_a_peer(self):
        found = self.counted(FLOWS)
        for name in ("driver.xhci0", "driver.nvme0", "payment"):
            self.assertIn(name, found)
        self.assertNotIn("app.store", found)


class StageReaper(unittest.TestCase):
    """The stage reaper as it is: the other stage tests it waits for by the
    process table are no peers, the installer it looks up is one, and one more
    lookup of a name its list lacks is caught."""

    def reaper(self, extra=None):
        with open(ipc_peers.CATALOGUE, encoding="utf-8") as f:
            entry = next(e for e in json.load(f) if e["slug"] == "stage-reaper")
        crates, own = set(), os.path.normpath(entry["dir"])
        ipc_peers.path_deps(entry["dir"], crates)
        reach = Crates(ipc_peers.LITERAL, ipc_peers.COMMENT, ipc_peers.MOUNT)
        for c in sorted(crates):
            for path in rs_files(os.path.join(c, "src")):
                reach.add(path, c == own)
        if extra:
            reach.add(extra, True)
        return reach.counted() & ipc_peers.names()

    def test_its_wait_for_the_other_tests_names_no_peer(self):
        with open(ipc_peers.CATALOGUE, encoding="utf-8") as f:
            catalogue = json.load(f)
        entry = next(e for e in catalogue if e["slug"] == "stage-reaper")
        known = ipc_peers.names()
        std = ipc_peers.literals(ipc_peers.STD_DIR) & known
        found = ipc_peers.named(entry, known, std, ipc_peers.ports(catalogue))
        self.assertEqual(found, {"installer"})
        self.assertEqual(self.reaper(), {"installer"})
        peers = ipc_peers.declared(os.path.join("userland/capsule_stage_reaper", "Capsule.mk"))
        self.assertEqual(peers, ["installer"])

    def test_a_lookup_its_list_lacks_is_caught(self):
        with tempfile.TemporaryDirectory() as d:
            path = os.path.join(d, "ask.rs")
            with open(path, "wb") as f:
                f.write(b"pub fn ask() -> Option<(u32, u32)> {\n"
                        b"    nonos_libc::slice::service::service_lookup(b\"spawn_proof\").ok()\n"
                        b"}\n")
            self.assertIn("spawn_proof", self.reaper(path))


if __name__ == "__main__":
    unittest.main()
