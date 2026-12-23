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

//! L1 of the rooted links (ADR 0006, the links tests page): where a link
//! of a rooted maker stands and how its target is read, in the store. `R`
//! is a run of rustc, `C` and `D` the roots of two of its children.

use crate::store::rooted::place::{place_holds_hidden, rooted_place};
use crate::store::rooted::{hidden_trees, Stamp};
use crate::store::CallerRoot::{self, Kernel, Rooted, Unknown, Unrooted};
use crate::store::{Store, StoreError::*};

pub(super) const W: &str = "00000000000000aa";
pub(super) const R: &str = "/tmp/rustc/00000000000000aa.1";
pub(super) const C: &str = "/tmp/rustc/00000000000000aa.1/child/1";
pub(super) const D: &str = "/tmp/rustc/00000000000000aa.1/child/2";

pub(super) fn at(root: &str) -> CallerRoot {
    Rooted(root.into())
}

/// The trees, `R` with `R/a`, `C` and `D`, `/ws/r`, `/tmp/a`, `/tmp/b`.
pub(super) fn store() -> Store {
    let mut s = Store::new();
    let dirs = ["/tmp", "/tmp/rustc", "/tmp/cc", R, &format!("{R}/a"), &format!("{R}/child")];
    let more = [C, D, "/ws", "/ws/r", "/tmp/a", "/tmp/b", "/tmp/b/a"];
    dirs.into_iter().chain(more).for_each(|d| s.mkdir(d, 0).expect(d));
    s
}

#[test]
fn a_rooted_link_stands_strictly_below_its_root_below_tmp_in_no_other_tree() {
    let mut s = store();
    let (cc, sibling) = (format!("/tmp/cc/{W}.1"), format!("/tmp/rustc/{W}.2"));
    [&cc, &sibling].into_iter().for_each(|run| s.mkdir(run, 0).expect(run));
    assert_eq!(s.make_link(&format!("{R}/a/l"), "x", 1, &at(R)), Ok(()));
    let (sib, in_cc) = (format!("{sibling}/a"), format!("{cc}/l"));
    let refused = [(R, R), (R, &sib), (R, "/tmp/x"), ("/ws/r", "/ws/r/a"), ("/tmp", &in_cc)];
    for (root, path) in refused.into_iter().chain([("/", in_cc.as_str())]) {
        let stamp = Stamp::new(root).expect("a normalized root");
        // Asked alone too: the reading of the target refuses most of these
        // again, and would hide a fault here.
        assert!(!rooted_place(&stamp, path, hidden_trees()), "{root} {path}");
        assert_eq!(s.make_link(path, "x", 1, &at(root)), Err(NotPermitted), "{root} {path}");
    }
    assert!(s.link_at(&sib).is_none() && s.link_at("/ws/r/a").is_none());
}

#[test]
fn no_link_stands_above_a_hidden_tree_on_make() {
    let tc = || ["/tmp/tc/cargo"].into_iter();
    assert!(place_holds_hidden("/tmp/tc", tc()) && !place_holds_hidden("/tmp/tc/cargo", tc()));
    let mut s = store();
    s.mkdir("/tmp/tc", 0).expect("tc");
    for root in [Unrooted, at("/tmp")] {
        let made = s.make_link_among("/tmp/tc", "x", 1, &root, tc());
        assert_eq!(made, Err(NotPermitted), "{root:?}");
    }
    assert_eq!(s.make_link_among("/tmp/tc2", "x", 1, &at("/tmp"), tc()), Ok(()));
}

#[test]
fn a_rooted_target_reads_inside_the_root_at_every_step() {
    let mut s = store();
    let (sib, run) = (format!("/tmp/rustc/{W}.2/x"), format!("/tmp/cc/{W}.1/x"));
    let (inside, rx) = (format!("{R}/x"), format!("{R}/../{R}/x"));
    let made = ["x", "../x", ".", "..", &inside];
    for (i, text) in made.into_iter().enumerate() {
        let path = format!("{R}/a/l{i}");
        assert_eq!(s.make_link(&path, text, 1, &at(R)), Ok(()), "{text}");
        assert_eq!(s.read_link(&path, 2, &at(R)), Ok(text), "read under R");
        assert_eq!(s.read_link(&path, 1, &Unrooted), Err(AccessDenied), "never unrooted");
    }
    let back = format!("../../{W}.1/x");
    let doubled = format!("/{R}/x");
    for text in ["../..", "../../x", &back, "/", "/etc", &sib, &rx, &doubled] {
        let made = s.make_link(&format!("{R}/a/m"), text, 1, &at(R));
        assert_eq!(made, Err(NotPermitted), "{text}");
    }
    for text in [run.as_str(), "/tmp/cc/../b"] {
        let made = s.make_link("/tmp/a/l", text, 1, &at("/tmp"));
        assert_eq!(made, Err(NotPermitted), "root /tmp, {text}");
    }
    assert!(s.link_at(&format!("{R}/a/m")).is_none() && s.link_at("/tmp/a/l").is_none());
}

#[test]
fn an_unrooted_maker_keeps_every_place_and_target_of_today() {
    let mut s = store();
    let far = format!("/{R}/x");
    for (i, text) in ["/etc", "../../..", "/", &far, "x"].into_iter().enumerate() {
        assert_eq!(s.make_link(&format!("/tmp/l{i}"), text, 1, &Unrooted), Ok(()), "{text}");
    }
    let inside = format!("{R}/l");
    for refused in ["/tmp", "/tmp/cc", "/tmp/cc/l", "/ws/r/l", &inside] {
        assert_eq!(s.make_link(refused, "x", 1, &Unrooted), Err(NotPermitted), "{refused}");
    }
    for (i, root) in [Kernel, Unknown, at("/tmp/./b"), at("/tmp/b/")].iter().enumerate() {
        let made = s.make_link(&format!("/tmp/b/k{i}"), "x", 1, root);
        assert_eq!(made, Err(AccessDenied), "{root:?}");
    }
}
