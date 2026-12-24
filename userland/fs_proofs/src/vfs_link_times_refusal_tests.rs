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

//! The refusals of SETTIMES asked not to follow at a link: another pid,
//! the kernel for itself, a pid the kernel cannot answer, another root and
//! a root that only holds the stamp, by the walk and again by the store.

use super::rooted_link_follow_tests::walked;
use super::settimes::settimes;
use super::tests::pair;
use super::times_tests::{linked, send, times, HELD, LOST, MAKER, OTHER, RUNNER, SET, T};
use crate::protocol::{Request, EACCES, HDR_LEN, OP_SETTIMES, OP_STAT, REQ_NOFOLLOW};
use crate::store::{CallerRoot, CallerRoot::Unrooted};
use crate::tests::rooted_link_store_tests::{at, C, R};

#[test]
fn another_pid_or_root_is_refused_and_sender_0_acts_for_the_pid_it_names() {
    let mut s = linked();
    let (l, cl) = ("/tmp/l", format!("{C}/l"));
    let (mine, stamped, kernel) = (times(&s, l), times(&s, &cl), times(&s, "/tmp/k"));
    let refused =
        [(OTHER, OTHER, l), (0, OTHER, l), (0, 0, "/tmp/k"), (LOST, LOST, l), (0, LOST, l)];
    let rooted = [(RUNNER, RUNNER, &cl[..]), (0, RUNNER, &cl), (MAKER, MAKER, &cl)];
    for (sender, pid, path) in refused.into_iter().chain(rooted) {
        let status = send(&mut s, SET, (sender, pid), path, T).0;
        assert_eq!(status, EACCES, "{path} by {sender} for {pid}");
    }
    assert_eq!((times(&s, l), times(&s, &cl), times(&s, "/tmp/k")), (mine, stamped, kernel));
    // The runner holds the stamp: it looks, and does not set.
    assert_eq!(send(&mut s, (OP_STAT, REQ_NOFOLLOW), (RUNNER, RUNNER), &cl, T).0, 0);
    assert_eq!(send(&mut s, SET, (0, MAKER), l, T), (0, 1), "sender 0 for the maker");
    assert_eq!(times(&s, l).modified, 2_000);
    assert_eq!(send(&mut s, SET, (HELD, HELD), &cl, T).0, 0, "a pid held to the stamp");
    assert_eq!(times(&s, &cl).modified, 2_000);
}

#[test]
fn the_walk_refuses_before_the_handler() {
    let s = linked();
    let cl = format!("{C}/l");
    let set = (OP_SETTIMES, REQ_NOFOLLOW, 0);
    assert_eq!(walked(&s, set, (OTHER, Unrooted), &["/tmp/l"]), Err(EACCES));
    assert_eq!(walked(&s, set, (RUNNER, at(R)), &[&cl]), Err(EACCES));
    assert_eq!(walked(&s, set, (HELD, at(C)), &[&cl]), Ok(vec![cl.clone()]));
}

#[test]
fn the_store_checks_the_answer_again_past_the_walk() {
    let mut s = linked();
    let cl = format!("{C}/l");
    let before = (times(&s, "/tmp/l"), times(&s, &cl));
    let asked = [
        ("/tmp/l", OTHER, Unrooted),
        ("/tmp/l", MAKER, CallerRoot::Kernel),
        ("/tmp/l", MAKER, CallerRoot::Unknown),
        ("/tmp/l", MAKER, at(C)),
        (&cl[..], RUNNER, at(R)),
    ];
    for (path, caller, root) in asked {
        let words = [1u64.to_le_bytes(), 2u64.to_le_bytes()].concat();
        let payload = [&caller.to_le_bytes()[..], &pair(path), &words].concat();
        let req =
            Request { op: OP_SETTIMES, flags: REQ_NOFOLLOW, request_id: 1, payload: &payload };
        let rx = settimes(&mut s, req, caller, || root.clone());
        let status = i32::from_le_bytes(rx[HDR_LEN..HDR_LEN + 4].try_into().expect("a status"));
        assert_eq!(status, EACCES, "{path} by {caller} at {root:?}");
    }
    assert_eq!((times(&s, "/tmp/l"), times(&s, &cl)), before);
}
