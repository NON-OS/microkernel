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

//! What removal, rename, copy and persist do with a link
//! (store/fdtable/link_moves.rs and the tree ops that ask it).

use crate::store::unit_tests::children_tests::names;
use crate::vfs_store::{CallerRoot::Unrooted, OpenMode, Store, StoreError};

const MAKER: u32 = 7;

/// /tmp with /tmp/d holding the link /tmp/d/l, a file /tmp/f and /tmp/cc.
pub(super) fn store() -> Store {
    let mut s = Store::new();
    for dir in ["/tmp", "/tmp/cc", "/tmp/d"] {
        s.mkdir(dir, 0).unwrap();
    }
    let fd = s.open("/tmp/f", MAKER, OpenMode::CREATE).unwrap();
    s.close(fd, MAKER).unwrap();
    s.make_link("/tmp/d/l", "/tmp/f", MAKER, &Unrooted).unwrap();
    s
}

#[test]
fn both_listings_show_a_link_as_a_name() {
    let s = store();
    assert!(names(&s.list("/tmp", 4096, MAKER, None)).contains(&String::from("/tmp/d/l")));
    assert_eq!(names(&s.children("/tmp/d", 4096, MAKER, None, None)), ["/tmp/d/l"]);
}

#[test]
fn unlink_takes_the_link_and_a_directory_of_links_is_not_empty() {
    let mut s = store();
    assert_eq!(s.unlink("/tmp/d"), Err(StoreError::NotEmpty));
    assert_eq!(s.unlink("/tmp/d/l"), Ok(()));
    assert_eq!(s.link_at("/tmp/d/l"), None);
    assert!(s.exists("/tmp/f"), "the target stays");
    assert_eq!(s.unlink("/tmp/d"), Ok(()));
}

#[test]
fn rmdir_counts_links_and_takes_them_with_the_tree() {
    let mut s = store();
    assert_eq!(s.rmdir("/tmp/d/l", false), Err(StoreError::NotDir));
    assert_eq!(s.rmdir("/tmp/d", false), Err(StoreError::NotEmpty));
    assert_eq!(s.rmdir("/tmp/d", true), Ok(()));
    assert_eq!(s.link_at("/tmp/d/l"), None);
}

#[test]
fn a_renamed_link_stays_where_links_may_stand() {
    let mut s = store();
    s.mkdir("/data", 0).unwrap();
    assert_eq!(s.rename("/tmp/d/l", "/data/l"), Err(StoreError::NotPermitted));
    assert_eq!(s.rename("/tmp/d/l", "/tmp/cc/l"), Err(StoreError::NotPermitted));
    assert_eq!(s.rename("/tmp/d/l", "/tmp/d"), Err(StoreError::IsDir));
    assert_eq!(s.rename("/tmp/d/l", "/tmp/m"), Ok(()));
    assert_eq!(s.link_at("/tmp/m"), Some(("/tmp/f", MAKER, None)));
    assert_eq!(s.link_at("/tmp/d/l"), None);
}

#[test]
fn a_link_renamed_onto_a_file_takes_its_place() {
    let mut s = store();
    assert_eq!(s.rename("/tmp/d/l", "/tmp/f"), Ok(()));
    assert!(!s.exists("/tmp/f"));
    assert_eq!(s.link_at("/tmp/f"), Some(("/tmp/f", MAKER, None)));
}

#[test]
fn a_file_renamed_onto_a_link_replaces_it() {
    let mut s = store();
    assert_eq!(s.rename("/tmp/f", "/tmp/d/l"), Ok(()));
    assert_eq!(s.link_at("/tmp/d/l"), None);
    assert!(s.exists("/tmp/d/l"));
}

#[test]
fn a_directory_carries_its_links_but_never_into_a_tool_tree() {
    let mut s = store();
    assert_eq!(s.rename("/tmp/d", "/tmp/cc/d"), Err(StoreError::NotPermitted));
    assert_eq!(s.link_at("/tmp/d/l"), Some(("/tmp/f", MAKER, None)));
    assert_eq!(s.rename("/tmp/d", "/tmp/e"), Ok(()));
    assert_eq!(s.link_at("/tmp/e/l"), Some(("/tmp/f", MAKER, None)));
    assert_eq!(s.link_at("/tmp/d/l"), None);
}

#[test]
fn a_directory_of_links_is_not_empty_to_a_rename_onto_it() {
    let mut s = store();
    s.mkdir("/tmp/x", 0).unwrap();
    assert_eq!(s.rename("/tmp/x", "/tmp/d"), Err(StoreError::NotEmpty));
    assert_eq!(s.link_at("/tmp/d/l"), Some(("/tmp/f", MAKER, None)));
}

#[test]
fn no_copy_takes_a_link() {
    let mut s = store();
    assert_eq!(s.copy("/tmp/d/l", "/tmp/c", false, MAKER + 1), Err(StoreError::NotPermitted));
    assert_eq!(s.copy("/tmp/d", "/tmp/c", true, MAKER + 1), Err(StoreError::NotPermitted));
    assert_eq!(s.copy("/tmp/f", "/tmp/d/l", false, MAKER), Err(StoreError::Exists));
    assert_eq!(s.link_at("/tmp/c"), None);
}

#[test]
fn a_link_is_never_persisted() {
    let s = store();
    assert_eq!(s.persistable("/tmp/d/l", MAKER), Err(StoreError::NotPermitted));
}
