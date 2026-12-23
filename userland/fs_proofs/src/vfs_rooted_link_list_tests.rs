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

//! L1 of the rooted links: a listing shows a link in a hidden tree only to
//! a walk that starts inside that tree, as it shows a file.

use super::rooted_link_store_tests::{at, store, R};

/// Every name in a listing, each `<u8 len><name>`.
fn names(listing: &[u8]) -> Vec<String> {
    let mut rest = listing;
    let mut out = Vec::new();
    while let Some((&len, tail)) = rest.split_first() {
        let (name, after) = tail.split_at(usize::from(len));
        out.push(String::from_utf8_lossy(name).into_owned());
        rest = after;
    }
    out
}

#[test]
fn a_listing_names_nothing_below_a_tool_tree_from_outside() {
    let mut s = store();
    s.make_link(&format!("{R}/l"), "x", 1, &at(R)).expect("a link in the run");
    // An unrooted pid and one rooted at /tmp: the store answers both alike.
    for viewer in [5, 6] {
        for dir in ["/tmp", "/"] {
            for marks in [false, true] {
                let listed = [
                    names(&s.list(dir, 65536, viewer, marks)),
                    names(&s.children(dir, 65536, viewer, None, marks)),
                ];
                assert!(listed.iter().all(|l| l.iter().any(|n| n.starts_with("/tmp/"))), "{dir}");
                for name in listed.iter().flatten() {
                    assert!(!name.contains("rustc"), "{dir} by {viewer}: {name}");
                }
            }
        }
    }
    let link = format!("{R}/l");
    assert!(names(&s.list(R, 65536, 1, false)).contains(&link), "the tool lists its link");
    let kids = names(&s.children(R, 65536, 1, None, false));
    assert!(kids.contains(&link), "and as a child of R: {kids:?}");
}
