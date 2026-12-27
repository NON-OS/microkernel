// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU Affero General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.
//
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
// GNU Affero General Public License for more details.
//
// You should have received a copy of the GNU Affero General Public License
// along with this program. If not, see <https://www.gnu.org/licenses/>.

//! A shipped package names the run that made it: its hash is the one the
//! `shipped` event carries, and its manifest names the head of the log before
//! the ship, which is the `prev` of that event.

use std::fs;

use agent_graph::event::Event;
use agent_graph::hash::hex;

use crate::project::{config, log, run, script, GOOD};

fn h(hash: &[u8; 32]) -> String {
    String::from_utf8_lossy(&hex(hash)).into_owned()
}

#[cfg(target_os = "linux")] // runs in the forge's box: Linux namespaces (unshare, mount)
#[test]
fn the_package_names_its_log() {
    let mut engine = script(&[GOOD]);
    let (outcome, dir) = run(&mut engine, &config(false));
    assert!(outcome.unwrap_or_else(|e| panic!("{e}")).shipped);
    let records = log(dir.path());
    let last = records.last().unwrap_or_else(|| panic!("an empty log"));
    let Event::Shipped { tree, package } = last.event else {
        panic!("the log does not end in a ship")
    };
    let manifest =
        fs::read_to_string(dir.path().join("run/package/MANIFEST.json")).unwrap_or_default();
    for (field, value) in
        [("package", h(&package)), ("tree", h(&tree)), ("log_head", h(&last.prev))]
    {
        assert!(manifest.contains(&format!("\"{field}\":\"{value}\"")), "{field} in {manifest}");
    }
    assert!(manifest.contains(&format!("\"log_records\":{}", last.seq)), "{manifest}");
}
