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

//! The symbolic links of the store (store/fdtable/links.rs, link_moves.rs):
//! where one may stand, who reads it, and what each tree op does with one.

use crate::blk::store::StoreEntry;
use crate::vfs_store::guarded::GUARDED;
use crate::vfs_store::owned::{OWNED, TOOL_TREES};
use crate::vfs_store::{CallerRoot::Unrooted, OpenMode, Store, StoreError};

const MAKER: u32 = 7;

fn file(s: &mut Store, path: &str) {
    let fd = s.open(path, 1, OpenMode::CREATE).unwrap();
    s.close(fd, 1).unwrap();
}

fn store() -> Store {
    let mut s = Store::new();
    for dir in ["/tmp", "/tmp/cc", "/tmp/d", "/data"] {
        s.mkdir(dir, 0).unwrap();
    }
    s
}

#[test]
fn a_link_stands_only_below_tmp_outside_the_tool_trees() {
    let mut s = store();
    for refused in ["/data/l", "/tmp", "/tmp/cc", "/tmp/cc/l", "/l"] {
        assert_eq!(
            s.make_link(refused, "/x", MAKER, &Unrooted),
            Err(StoreError::NotPermitted),
            "{refused}"
        );
    }
    assert_eq!(s.make_link("/tmp/l", "/x", MAKER, &Unrooted), Ok(()));
    assert_eq!(s.link_at("/tmp/l"), Some(("/x", MAKER, None)));
}

#[test]
fn no_protected_tree_lies_below_tmp_but_the_tool_trees() {
    let below = |p: &str| p.starts_with("/tmp/");
    assert!(OWNED.iter().all(|t| !below(t.path)));
    assert!(GUARDED.iter().all(|p| !below(p)));
    // Each tool tree a child of /tmp, so no path a link may take holds one.
    assert!(TOOL_TREES.iter().all(|p| below(p) && !p["/tmp/".len()..].contains('/')));
    assert!(!crate::is_read_only("/tmp/x") && !crate::vfs_store::toolchains::under("/tmp/x"));
}

#[test]
fn a_link_never_takes_the_name_of_an_entry() {
    let mut s = store();
    file(&mut s, "/tmp/f");
    // A directory with no entry of its own, only a name below it.
    let staged = StoreEntry { name: String::from("/tmp/e/y"), data: b"k".to_vec(), streamed: None };
    s.adopt_staged(vec![staged]);
    assert_eq!(s.make_link("/tmp/f", "/x", MAKER, &Unrooted), Err(StoreError::Exists));
    assert_eq!(s.make_link("/tmp/d", "/x", MAKER, &Unrooted), Err(StoreError::Exists));
    assert_eq!(s.make_link("/tmp/e", "/x", MAKER, &Unrooted), Err(StoreError::Exists));
    s.make_link("/tmp/l", "/x", MAKER, &Unrooted).unwrap();
    assert_eq!(s.make_link("/tmp/l", "/y", MAKER, &Unrooted), Err(StoreError::Exists));
}

#[test]
fn a_link_needs_a_directory_for_its_parent() {
    let mut s = store();
    file(&mut s, "/tmp/f");
    assert_eq!(s.make_link("/tmp/none/l", "/x", MAKER, &Unrooted), Err(StoreError::NotFound));
    assert_eq!(s.make_link("/tmp/f/l", "/x", MAKER, &Unrooted), Err(StoreError::NotDir));
    s.make_link("/tmp/l", "/x", MAKER, &Unrooted).unwrap();
    assert_eq!(s.make_link("/tmp/l/m", "/x", MAKER, &Unrooted), Err(StoreError::NotFound));
}

#[test]
fn a_target_is_one_to_255_bytes_with_no_nul() {
    let mut s = store();
    let long = "a".repeat(256);
    for bad in ["", long.as_str(), "a\0b"] {
        assert_eq!(s.make_link("/tmp/l", bad, MAKER, &Unrooted), Err(StoreError::Inval));
    }
    assert_eq!(s.make_link("/tmp/l", &"a".repeat(255), MAKER, &Unrooted), Ok(()));
}

#[test]
fn only_its_maker_reads_a_link() {
    let mut s = store();
    s.make_link("/tmp/l", "../t", MAKER, &Unrooted).unwrap();
    file(&mut s, "/tmp/f");
    assert_eq!(s.read_link("/tmp/l", MAKER, &Unrooted), Ok("../t"));
    assert_eq!(s.read_link("/tmp/l", MAKER + 1, &Unrooted), Err(StoreError::AccessDenied));
    assert_eq!(s.read_link("/tmp/f", MAKER, &Unrooted), Err(StoreError::Inval));
    assert_eq!(s.read_link("/tmp/none", MAKER, &Unrooted), Err(StoreError::NotFound));
}

#[test]
fn the_links_of_an_ended_maker_are_dropped() {
    let mut s = store();
    s.make_link("/tmp/a", "/x", MAKER, &Unrooted).unwrap();
    s.make_link("/tmp/b", "/x", MAKER + 1, &Unrooted).unwrap();
    assert_eq!(s.drop_links_of_ended(|pid| pid != MAKER), 1);
    assert_eq!(s.link_at("/tmp/a"), None);
    assert!(s.link_at("/tmp/b").is_some());
}
