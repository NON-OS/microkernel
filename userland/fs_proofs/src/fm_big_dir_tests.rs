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

//! A large directory in Files: its children asked for a page at a time
//! (`app_skeleton` `clients/vfs/list_pages.rs`) come back whole from the
//! real store, where one whole-path listing stops at MAX_LIST_BYTES; the
//! pager refuses a page that does not move on and stops at MAX_PAGES; and
//! a refresh drops the tags only of children it was told are gone.

use alloc::string::String;
use alloc::vec::Vec;

use crate::fm_logic::list_pages::{all_pages, child_name, MAX_PAGES};
use crate::fm_logic::{build_entries, tags::TagMap, tags_reconcile::reconcile};
use crate::store::Store;
use crate::vfs_store::unit_tests::children_tests::names;

const PID: u32 = 7;
const MAX_LIST_BYTES: usize = 65536;
/// Near the most the store keeps (MAX_FILES, 8192), over four owners, as
/// one may name a quarter of them.
const FILES: usize = 8_000;

#[test]
fn a_directory_past_one_listing_comes_back_whole_a_page_at_a_time() {
    let mut s = Store::new();
    for i in 0..FILES {
        let owner = PID + (i % 4) as u32;
        s.install_chunk(&alloc::format!("/big/file{i:05}.txt"), 0, b"x", owner, true).expect("put");
    }
    let cut = names(&s.list("/big/", MAX_LIST_BYTES, PID, None));
    assert!(cut.len() < FILES, "one listing held them all: {}", cut.len());
    let mut pages = 0;
    let got = all_pages(
        "/big/",
        |after| {
            pages += 1;
            Ok::<_, ()>(names(&s.children("/big/", MAX_LIST_BYTES, PID, after, None)))
        },
        (),
    )
    .expect("listed");
    assert_eq!(got.len(), FILES);
    assert!(got.iter().enumerate().all(|(i, p)| *p == alloc::format!("/big/file{i:05}.txt")));
    assert!(pages > 2, "{pages} pages");
    let entries = build_entries("/big/", &got);
    assert_eq!(entries.len(), FILES);
}

#[test]
fn a_page_that_does_not_move_on_or_one_past_the_last_is_refused() {
    let same = |_: Option<&str>| Ok::<_, ()>(alloc::vec![String::from("/d/a")]);
    assert_eq!(all_pages("/d/", same, ()), Err(()));
    let mut n = 0u32;
    let endless = |_: Option<&str>| {
        n += 1;
        Ok::<_, ()>(alloc::vec![alloc::format!("/d/n{n:08}")])
    };
    assert_eq!(all_pages("/d/", endless, ()), Err(()));
    assert_eq!(n as usize, MAX_PAGES);
    let foreign = |_: Option<&str>| Ok::<_, ()>(alloc::vec![String::from("/elsewhere/a")]);
    assert_eq!(all_pages("/d/", foreign, ()), Err(()));
    let failed = |_: Option<&str>| Err::<Vec<String>, _>(5);
    assert_eq!(all_pages("/d/", failed, 9), Err(5));
    assert_eq!(child_name("/d/", "/d/sub/"), Some("sub"));
    assert_eq!(child_name("/", "/top"), Some("top"));
    assert_eq!(child_name("/d", "/d/x/y"), None);
}

#[test]
fn a_refresh_drops_the_tags_of_its_vanished_children_alone() {
    let mut m = TagMap::default();
    for p in ["/p/gone.txt", "/p/here.txt", "/p/sub/deep.txt", "/p/sub/", "/q/other.txt"] {
        m.add(p, "work");
    }
    let live = alloc::vec![String::from("/p/here.txt"), String::from("/p/sub/")];
    reconcile(&mut m, "/p/", &live);
    assert!(m.tags_for("/p/gone.txt").is_empty());
    for kept in ["/p/here.txt", "/p/sub/deep.txt", "/p/sub/", "/q/other.txt"] {
        assert_eq!(m.tags_for(kept), alloc::vec!["work"], "{kept}");
    }
}
