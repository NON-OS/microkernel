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

//! The links against what else changes the store: staging from the disk,
//! directories that only links hold up, a refused rename, a mkdir or create
//! onto a link, and the link limits.

use super::link_tree_tests::store;
use crate::blk::store::StoreEntry;
use crate::vfs_store::{CallerRoot::Unrooted, OpenMode, Store, StoreError};

const MAKER: u32 = 7;

fn staged(s: &mut Store, names: &[&str]) {
    let entry =
        |n: &&str| StoreEntry { name: String::from(*n), data: b"k".to_vec(), streamed: None };
    s.adopt_staged(names.iter().map(entry).collect());
}

#[test]
fn staging_puts_nothing_at_through_or_above_a_link() {
    let mut s = store();
    staged(&mut s, &["/tmp/d/l", "/tmp/d/l/x", "/tmp/d", "/tmp/kept"]);
    assert!(!s.exists("/tmp/d/l") && !s.exists("/tmp/d/l/x"));
    assert!(s.exists("/tmp/kept"));
    // A file where a directory only a link holds up stands.
    staged(&mut s, &["/tmp/q/f"]);
    s.make_link("/tmp/q/l", "/x", MAKER, &Unrooted).unwrap();
    s.unlink("/tmp/q/f").unwrap();
    staged(&mut s, &["/tmp/q"]);
    assert!(!s.exists("/tmp/q"));
    assert_eq!(s.link_at("/tmp/d/l"), Some(("/tmp/f", MAKER, None)));
}

#[test]
fn a_directory_only_links_hold_up_takes_no_rename_or_copy() {
    let mut s = store();
    staged(&mut s, &["/tmp/u/f"]);
    s.make_link("/tmp/u/l", "/x", MAKER, &Unrooted).unwrap();
    s.unlink("/tmp/u/f").unwrap();
    s.mkdir("/tmp/src", 0).unwrap();
    assert_eq!(s.rename("/tmp/src", "/tmp/u"), Err(StoreError::NotEmpty));
    assert_eq!(s.copy("/tmp/src", "/tmp/u", true, MAKER), Err(StoreError::Exists));
    assert_eq!(s.link_at("/tmp/u/l"), Some(("/x", MAKER, None)));
}

#[test]
fn a_refused_rename_keeps_the_link_it_was_aimed_at() {
    let mut s = store();
    assert_eq!(s.rename("/tmp/d", "/tmp/d/l"), Err(StoreError::Inval));
    s.mkdir("/tmp/e", 0).unwrap();
    assert_eq!(s.rename("/tmp/e", "/tmp/d/l"), Err(StoreError::NotDir));
    assert_eq!(s.rename("/tmp/none", "/tmp/d/l"), Err(StoreError::NotFound));
    assert_eq!(s.link_at("/tmp/d/l"), Some(("/tmp/f", MAKER, None)));
}

#[test]
fn a_directory_of_links_never_leaves_tmp() {
    let mut s = store();
    s.mkdir("/data", 0).unwrap();
    assert_eq!(s.rename("/tmp/d", "/data/d"), Err(StoreError::NotPermitted));
    assert_eq!(s.link_at("/tmp/d/l"), Some(("/tmp/f", MAKER, None)));
}

#[test]
fn the_store_holds_1024_links_and_one_process_128() {
    let mut s = store();
    s.unlink("/tmp/d/l").unwrap();
    for i in 0..128 {
        s.make_link(&format!("/tmp/m{i}"), "/x", MAKER, &Unrooted).unwrap();
    }
    assert_eq!(s.make_link("/tmp/one-more", "/x", MAKER, &Unrooted), Err(StoreError::Full));
    for i in 128..1024 {
        s.make_link(&format!("/tmp/m{i}"), "/x", 100 + i / 128, &Unrooted).unwrap();
    }
    assert_eq!(s.make_link("/tmp/one-more", "/x", 999, &Unrooted), Err(StoreError::Full));
}

#[test]
fn nothing_is_made_under_the_name_of_a_link() {
    let mut s = store();
    assert_eq!(s.mkdir("/tmp/d/l", 0), Err(StoreError::Exists));
    assert_eq!(s.mkdir_all("/tmp/d/l/x", 0), Err(StoreError::Exists));
    assert_eq!(s.open("/tmp/d/l", MAKER, OpenMode::CREATE).err(), Some(StoreError::Exists));
}
