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

//! L1 of the rooted links: a move checked again from where each link
//! lands, every moved link name held to 255 bytes, and a removed directory
//! that takes every link below it.

use super::rooted_link_store_tests::{at, store, C, D, R, W};
use crate::store::CallerRoot::Unrooted;
use crate::store::StoreError::{NameTooLong, NotPermitted};

#[test]
fn a_move_is_read_again_from_where_the_link_lands() {
    let mut s = store();
    ["b", "a/b", "z"].into_iter().for_each(|d| s.mkdir(&format!("{R}/{d}"), 0).expect(d));
    s.make_link(&format!("{R}/a/l"), "x", 1, &at(R)).expect("a link");
    s.make_link(&format!("{R}/a/b/l"), "../../x", 1, &at(R)).expect("a deep link");
    assert_eq!(s.rename(&format!("{R}/a/l"), &format!("{R}/b/l")), Ok(()), "inside R");
    assert!(s.link_at(&format!("{R}/b/l")).is_some());
    let deep = format!("{R}/a/b/l");
    assert_eq!(s.rename(&deep, &format!("{R}/l")), Err(NotPermitted), "reads above R");
    assert_eq!(s.rename(&format!("{R}/a/b"), &format!("{R}/c")), Err(NotPermitted), "its dir");
    assert!(s.link_at(&deep).is_some() && !s.exists(&format!("{R}/c")), "nothing moved");
    assert_eq!(s.rename(&format!("{R}/a"), &format!("{R}/z/a")), Ok(()), "reads R/z/x");
    assert!(s.link_at(&format!("{R}/z/a/b/l")).is_some());
    s.make_link("/tmp/b/a/l", "../x", 2, &at("/tmp/b")).expect("a link of /tmp/b");
    assert_eq!(s.rename("/tmp/b/a/l", "/tmp/b/l"), Err(NotPermitted), "escapes /tmp/b");
    s.make_link("/tmp/u", "../../..", 3, &Unrooted).expect("an unrooted link");
    assert_eq!(s.rename("/tmp/u", "/tmp/a/u"), Ok(()), "unrooted, as today");
}

#[test]
fn no_move_names_a_link_past_255_bytes() {
    let mut s = store();
    // Each name fits 255 bytes as made, and passes it as moved.
    let (long, short) = ("n".repeat(240), "n".repeat(220));
    s.mkdir("/tmp/d", 0).expect("d");
    s.make_link(&format!("/tmp/d/{long}"), "x", 1, &Unrooted).expect("unrooted");
    s.make_link(&format!("{R}/a/{short}"), "x", 2, &at(R)).expect("rooted");
    let far = format!("/tmp/{}", "d".repeat(20));
    assert_eq!(s.rename("/tmp/d", &far), Err(NameTooLong), "unrooted");
    assert_eq!(s.rename(&format!("{R}/a"), &format!("{R}/aaaaaaa")), Err(NameTooLong), "rooted");
    assert!(s.link_at(&format!("/tmp/d/{long}")).is_some() && s.exists("/tmp/d"));
    assert!(s.link_at(&format!("{R}/a/{short}")).is_some() && s.exists(&format!("{R}/a")));
}

#[test]
fn no_link_moves_above_a_hidden_tree() {
    let mut s = store();
    let tc = || ["/tmp/tc/cargo"].into_iter();
    s.make_link("/tmp/x", "y", 1, &Unrooted).expect("unrooted");
    s.make_link("/tmp/a/y", "y", 2, &at("/tmp")).expect("rooted at /tmp");
    for from in ["/tmp/x", "/tmp/a/y"] {
        assert_eq!(s.rename_among(from, "/tmp/tc", tc()), Err(NotPermitted), "{from}");
        assert!(s.link_at(from).is_some(), "{from} kept");
    }
}

#[test]
fn a_removed_run_takes_every_link_below_it() {
    let mut s = store();
    for (maker, root) in [(1, R), (2, C), (3, D)] {
        s.make_link(&format!("{root}/l"), "x", maker, &at(root)).expect(root);
    }
    let other = format!("/tmp/rustc/{W}.2");
    s.mkdir(&other, 0).expect("run 2");
    s.make_link(&format!("{other}/l"), "x", 4, &at(&other)).expect("run 2 link");
    assert_eq!(s.rmdir(R, true), Ok(()));
    assert_eq!(s.rmdir_run(&other), Ok(()));
    for gone in [R, C, D, &other] {
        assert!(s.link_at(&format!("{gone}/l")).is_none(), "{gone}");
    }
    assert!(!s.links_at_or_below("/tmp/rustc"), "no link left in the tree");
}
