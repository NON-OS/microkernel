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

//! Where the sealed list lives: in the tree the shell alone owns, among
//! the records the boot load walks first, under a name the store takes and
//! replaces in place.

use nonos_disk_map::valid_name;

use super::model::path;
use super::place::DIRS;
use crate::store::owned::tree_of;
use crate::vfs_disk::blk::error::BlkError;
use crate::vfs_disk::blk::load::early::is_early;
use crate::vfs_disk::blk::store_rules::permitted;

#[test]
fn the_file_is_in_the_tree_the_shell_alone_owns() {
    assert_eq!(path(), "/nonos/lock/release-roots.sealed");
    let tree = tree_of(path()).expect("the path is in no owned tree");
    assert_eq!(tree.path, "/nonos/lock");
    let owners: Vec<_> = tree.owners.iter().map(|o| (o.name, o.port)).collect();
    assert_eq!(owners, [(&b"desktop_shell"[..], 4410)], "another capsule reaches the list");
    // The lock record sits in the same tree, so no grant was added for it.
    assert_eq!(tree_of("/nonos/lock/record").map(|t| t.path), Some("/nonos/lock"));
}

#[test]
fn the_directories_made_are_the_parents_of_the_file() {
    let dirs: Vec<_> = DIRS.iter().map(|d| core::str::from_utf8(d).unwrap()).collect();
    assert_eq!(dirs, ["/nonos", "/nonos/lock"]);
    assert_eq!(path().rsplit_once('/').map(|(dir, _)| dir), dirs.last().copied());
}

#[test]
fn the_boot_load_walks_the_file_among_the_first_records() {
    assert!(is_early(path()), "the list waits on the whole store");
}

#[test]
fn the_store_takes_the_name_and_replaces_it_at_any_length() {
    assert!(valid_name(path()));
    assert_eq!(permitted(path(), 1021), Ok(()));
    assert_eq!(permitted(path(), 1020), Ok(()));
    assert_eq!(permitted(path(), 0), Err(BlkError::Exists));
}
