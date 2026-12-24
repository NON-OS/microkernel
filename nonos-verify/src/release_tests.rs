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

//! The roots a release carries are files the tree holds. A root named
//! before its file exists would make every release report it missing, so
//! the start table joins `ROOTS` only with the commit that adds it.

use std::path::Path;

use super::release::ROOTS;

#[test]
fn every_release_root_is_a_file_of_the_tree() {
    // Tests run in nonos-verify/; the roots are named from the tree root.
    let tree = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    for root in ROOTS {
        assert!(tree.join(root).is_file(), "{root} is named but not in the tree");
    }
}

#[test]
fn the_start_table_is_a_root_only_once_the_tree_holds_it() {
    let table = "nonos-data/trust/policy/toolchain_starts.bin";
    let held = Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join(table).is_file();
    assert_eq!(ROOTS.contains(&table), held);
}
