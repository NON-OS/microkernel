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

//! L2 of the rooted links, the walk (ADR 0006, the links tests page): a
//! stamped link read under its stamp and never out of it, the chain of a
//! child through a link of the run, one hop count a request, the length
//! held at each hop, and an unstamped link met by a rooted caller. `R` is
//! a run, `C` and `D` the roots of two of its children.

use super::link_walk::walk;
use super::tests::pair;
use crate::protocol::{Request, EACCES, ELOOP, ENAMETOOLONG, OP_OPEN, OP_RENAME, OP_STAT};
use crate::protocol::{O_TRUNC, O_WRITE};
use crate::store::unit_tests::retarget;
use crate::store::{CallerRoot, CallerRoot::Unrooted, OneRoot, Store};
use crate::tests::rooted_link_store_tests::{at, store, C, R};

/// The paths `op` with `flags` (and `word` after them) by `pid` under
/// `root` reaches over `paths` once its links are followed, the gates
/// admitting all, or the errno of the walk.
pub(super) fn walked(
    s: &Store,
    (op, flags, word): (u16, u16, u32),
    (pid, root): (u32, CallerRoot),
    paths: &[&str],
) -> Result<Vec<String>, i32> {
    let rest: Vec<u8> = paths.iter().flat_map(|p| pair(p)).collect();
    let payload = [&pid.to_le_bytes()[..], &rest, &word.to_le_bytes()].concat();
    let req = Request { op, flags, request_id: 1, payload: &payload };
    let ask = || root.clone();
    let Some(led) = walk(s, &req, || Ok(pid), &OneRoot::new(&ask), |_| None)? else {
        return Ok(paths.iter().map(|p| p.to_string()).collect());
    };
    let (mut out, mut at) = (Vec::new(), &led[4..]);
    for _ in paths {
        let len = usize::from(at[0]);
        out.push(String::from_utf8(at[1..=len].to_vec()).expect("a path"));
        at = &at[1 + len..];
    }
    Ok(out)
}

pub(super) const FOLLOW: (u16, u16, u32) = (OP_STAT, 0, 0);

#[test]
fn a_stamped_link_whose_target_is_moved_out_of_its_stamp_is_refused() {
    let mut s = store();
    let link = format!("{C}/l");
    s.make_link(&link, "x", 8, &at(C)).expect("stamped C");
    let y = format!("{link}/y");
    assert_eq!(walked(&s, FOLLOW, (8, at(C)), &[&y]), Ok(vec![format!("{C}/x/y")]));
    // From C, `../../x` reads `R/x`: above the stamp, so never read.
    retarget(&mut s, &link, "../../x");
    assert_eq!(walked(&s, FOLLOW, (8, at(C)), &[&y]), Err(EACCES));
}

#[test]
fn the_tool_never_reaches_its_pack_through_a_link_of_its_child() {
    let mut s = store();
    let (src, lib) = (format!("{R}/tool/src"), format!("{R}/tool/src/lib.rs"));
    [format!("{R}/tool"), src.clone()].iter().for_each(|d| s.mkdir(d, 0).expect(d));
    s.install_chunk(&lib, 0, b"pack", 0, true).expect("the pack");
    s.make_link(&format!("{C}/src"), "../../tool/src", 9, &at(R)).expect("stamped R");
    s.make_link(&format!("{C}/out"), "src", 8, &at(C)).expect("stamped C");
    let open = (OP_OPEN, 0, O_WRITE | O_TRUNC);
    let led = walked(&s, open, (9, at(R)), &[&format!("{C}/out/lib.rs")]);
    // What the open handler would do with a path let through.
    if let Ok(paths) = &led {
        let _ = s.truncate(&paths[0], 0);
    }
    assert_eq!(led, Err(EACCES));
    assert_eq!(s.stat(&lib).map(|(size, ..)| size), Ok(4), "the pack is as it was");
}

#[test]
fn one_request_passes_40_links_in_all_and_255_bytes_at_each_hop() {
    let mut s = store();
    for (p, end) in [("p", "/tmp/a"), ("q", "/tmp/b")] {
        for i in 0..30 {
            let next = if i == 29 { String::from(end) } else { format!("/tmp/{p}{}", i + 1) };
            s.make_link(&format!("/tmp/{p}{i}"), &next, 5, &Unrooted).expect("a chain");
        }
    }
    let rename = (OP_RENAME, 0, 0);
    assert_eq!(walked(&s, rename, (5, Unrooted), &["/tmp/p0/x", "/tmp/q29/y"]).map(|_| ()), Ok(()));
    assert_eq!(walked(&s, rename, (5, Unrooted), &["/tmp/p0/x", "/tmp/q0/y"]), Err(ELOOP));
    let long = format!("/tmp/{}", "L".repeat(245));
    s.make_link("/tmp/h", &long, 5, &Unrooted).expect("a long target");
    s.make_link(&long, "/tmp/a", 5, &Unrooted).expect("a link that brings it back");
    assert_eq!(walked(&s, FOLLOW, (5, Unrooted), &["/tmp/h/bbbbbbbbbb"]), Err(ENAMETOOLONG));
}

#[test]
fn an_unstamped_link_is_used_by_no_rooted_caller_its_maker_included() {
    let mut s = store();
    s.make_link("/tmp/a/l", "/tmp/b", 5, &Unrooted).expect("unstamped");
    assert_eq!(walked(&s, FOLLOW, (5, Unrooted), &["/tmp/a/l"]), Ok(vec!["/tmp/b".into()]));
    for root in [at(R), at("/tmp"), at("/")] {
        assert_eq!(walked(&s, FOLLOW, (5, root.clone()), &["/tmp/a/l"]), Err(EACCES), "{root:?}");
    }
}

#[test]
fn root_slash_reads_an_absolute_target_from_slash() {
    let mut s = store();
    assert_eq!(s.make_link("/tmp/a/l", "/tmp/x", 3, &at("/")), Ok(()));
    assert_eq!(walked(&s, FOLLOW, (3, at("/")), &["/tmp/a/l"]), Ok(vec!["/tmp/x".into()]));
}
