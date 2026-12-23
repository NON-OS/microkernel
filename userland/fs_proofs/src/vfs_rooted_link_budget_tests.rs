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

//! L1 of the rooted links: the budgets of a run, of a root outside the
//! tool trees, of the outside roots together and of the two pools, each
//! asked before any sweep.

use super::rooted_link_store_tests::{at, store, C, D, R, W};
use crate::store::rooted::budget::{OUTSIDE_LINKS, ROOTED_LINKS, RUN_LINKS, STAMP_LINKS};
use crate::store::CallerRoot::Unrooted;
use crate::store::{Store, StoreError::Full};

/// Run `n` of rustc, made when missing.
pub(super) fn run(s: &mut Store, n: u32) -> String {
    let run = format!("/tmp/rustc/{W}.{n}");
    if !s.exists(&run) {
        s.mkdir(&run, 0).expect("a run");
    }
    run
}

/// `count` links in `root` by `maker`, from the name `l<from>` on.
pub(super) fn fill(s: &mut Store, root: &str, maker: u32, from: usize, count: usize) {
    for i in from..from + count {
        s.make_link(&format!("{root}/l{i}"), "x", maker, &at(root)).expect("room");
    }
}

/// The rooted pool full: runs 1 to 4, each by its own maker `10 + n`.
pub(super) fn full_pool(s: &mut Store) {
    for n in 1..=4 {
        let run = run(s, n);
        fill(s, &run, 10 + n, 0, RUN_LINKS);
    }
    assert_eq!(RUN_LINKS * 4, ROOTED_LINKS);
}

#[test]
fn a_run_counts_its_tool_and_children_together() {
    let mut s = store();
    for (maker, root, count) in [(1, R, 43), (2, C, 43), (3, D, 42)] {
        fill(&mut s, root, maker, 0, count);
    }
    for (maker, root) in [(1, R), (2, C), (3, D)] {
        let more = s.make_link(&format!("{root}/more"), "x", maker, &at(root));
        assert_eq!(more, Err(Full), "{root}");
    }
}

#[test]
fn the_rooted_pool_is_apart_from_the_unrooted_one() {
    let mut s = store();
    full_pool(&mut s);
    let fifth = run(&mut s, 5);
    assert_eq!(s.make_link(&format!("{fifth}/l"), "x", 15, &at(&fifth)), Err(Full));
    assert_eq!(s.make_link("/tmp/u", "x", 16, &Unrooted), Ok(()), "the unrooted pool");
}

#[test]
fn the_unrooted_pool_is_apart_from_the_rooted_one() {
    let mut s = store();
    for i in 0..1024 {
        s.make_link(&format!("/tmp/u{i}"), "x", 100 + i / 128, &Unrooted).expect("room");
    }
    assert_eq!(s.make_link("/tmp/u", "x", 99, &Unrooted), Err(Full), "1024 unrooted");
    assert_eq!(s.make_link(&format!("{R}/l"), "x", 1, &at(R)), Ok(()), "the rooted pool");
}

#[test]
fn a_root_outside_the_trees_and_the_outside_roots_have_bounds() {
    let mut s = store();
    for d in ["/tmp/o", "/tmp/o/1", "/tmp/o/1/2", "/tmp/o/3", "/tmp/o/4", "/tmp/o/5"] {
        s.mkdir(d, 0).expect(d);
    }
    // Nested in the first, filled between its halves: each counts its own.
    let half = STAMP_LINKS / 2;
    fill(&mut s, "/tmp/o/1", 1, 0, half);
    fill(&mut s, "/tmp/o/1/2", 2, 0, STAMP_LINKS);
    fill(&mut s, "/tmp/o/1", 1, half, half);
    assert_eq!(s.make_link("/tmp/o/1/more", "x", 1, &at("/tmp/o/1")), Err(Full), "the 33rd");
    fill(&mut s, "/tmp/o/3", 3, 0, STAMP_LINKS);
    fill(&mut s, "/tmp/o/4", 4, 0, STAMP_LINKS);
    assert_eq!(STAMP_LINKS * 4, OUTSIDE_LINKS);
    assert_eq!(s.make_link("/tmp/o/5/l", "x", 5, &at("/tmp/o/5")), Err(Full), "a fifth stamp");
    assert_eq!(s.make_link(&format!("{R}/l"), "x", 6, &at(R)), Ok(()), "a run still makes one");
}
