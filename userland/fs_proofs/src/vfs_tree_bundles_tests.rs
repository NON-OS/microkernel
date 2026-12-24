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

//! The bundles of the vfs tool trees (ADR 0024, the table page): the list
//! `TREE_BUNDLES` is the bundle field of the kernel trees, in order, none
//! for each while no start table row needs a tree, and the seed makes the
//! home of the start trees before the trees.

use super::{quoted, KERNEL, SEED, VFS};
use crate::store::owned::{START_TREES, TOOL_TREES};

/// `None`, or the name in `Some("name")`, of each value in `list`.
fn bundles(list: &str) -> Vec<Option<&str>> {
    let values = list.split(',').map(str::trim).filter(|v| !v.is_empty());
    values.map(|v| (v != "None").then(|| v.split('"').nth(1).expect("a name"))).collect()
}

#[test]
fn the_vfs_bundles_are_the_kernel_bundles() {
    let kernel: Vec<&str> =
        KERNEL.lines().filter_map(|l| l.trim().strip_prefix("bundle: ")).collect();
    let kernel: Vec<Option<&str>> = kernel.iter().flat_map(|v| bundles(v)).collect();
    assert_eq!(
        kernel.len(),
        KERNEL.matches("    ToolTree {").count(),
        "a tree with no bundle line"
    );
    let line =
        VFS.lines().find(|l| l.starts_with("pub const TREE_BUNDLES")).expect("no TREE_BUNDLES");
    let list = &line[line.rfind('[').expect("list") + 1..line.rfind(']').expect("end")];
    assert_eq!(bundles(list), kernel, "a bundle in one list and not the other");
    assert_eq!(kernel.len(), TOOL_TREES.len());
    assert!(kernel.iter().all(Option::is_none), "a bundle with no start table row");
}

#[test]
fn the_seed_makes_the_start_trees_before_the_trees() {
    assert_eq!(START_TREES, "/tmp/tc");
    assert_eq!(quoted(VFS, "pub const START_TREES"), [START_TREES]);
    let seed = &SEED[SEED.find("pub fn seed(").expect("seed moved")..];
    let tmp = seed.find("self.mkdir_all(\"/tmp\", 0);").expect("no /tmp");
    let home =
        seed.find("self.mkdir_all(crate::store::owned::START_TREES, 0);").expect("no /tmp/tc");
    let trees = seed.find("for tree in crate::store::owned::TOOL_TREES {").expect("no trees");
    assert!(tmp < home && home < trees);
}
