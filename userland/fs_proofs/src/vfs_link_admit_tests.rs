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

//! What a request is let through as (admit.rs): the gates asked of it as
//! sent, of a stat of each link it passes and of it rebuilt over where its
//! links lead, with what each was asked watched.

use std::cell::RefCell;

use super::admit::admit;
use super::tests::{linked, pair};
use crate::files_fixture::PID;
use crate::protocol::{encode_response, Request, ENOENT, HDR_LEN, OP_OPEN, OP_STAT};
use crate::store::CallerRoot::Unrooted;

fn status(reply: &[u8]) -> i32 {
    i32::from_le_bytes(reply[HDR_LEN..HDR_LEN + 4].try_into().expect("a status"))
}

/// What `admit` makes of an OPEN of `path`, with gates that refuse with
/// ENOENT every request of `op` naming the path `refuse`, and every request
/// they were asked.
fn run(
    path: &str,
    op: u16,
    refuse: &str,
) -> (Result<Option<Vec<u8>>, Vec<u8>>, Vec<(u16, Vec<u8>)>) {
    let s = linked();
    let asked = RefCell::new(Vec::new());
    let payload = [&PID.to_le_bytes()[..], &pair(path), &[0, 0, 0, 0][..]].concat();
    let req = Request { op: OP_OPEN, flags: 0, request_id: 1, payload: &payload };
    let gates = |r: &Request<'_>, _met: bool| {
        asked.borrow_mut().push((r.op, r.payload.to_vec()));
        let len = usize::from(r.payload[4]);
        let named = r.op == op && &r.payload[5..5 + len] == refuse.as_bytes();
        named.then(|| encode_response(r.op, r.flags, r.request_id, ENOENT, &[]))
    };
    let out = admit(&s, &req, gates, || Ok(PID), &crate::store::OneRoot::new(&|| Unrooted));
    (out, asked.into_inner())
}

#[test]
fn the_request_rebuilt_over_its_link_is_what_the_gates_are_asked() {
    let (out, asked) = run("/tmp/l/x", OP_OPEN, "/tmp/d/x");
    assert_eq!(out.map_err(|r| status(&r)), Err(ENOENT));
    let last = asked.last().expect("asked");
    assert_eq!(last.1, [&PID.to_le_bytes()[..], &pair("/tmp/d/x"), &[0; 4][..]].concat());
}

#[test]
fn each_link_passed_is_asked_as_a_stat_of_it_by_the_same_pid() {
    let (out, asked) = run("/tmp/l/x", OP_OPEN, "/none");
    assert!(matches!(out, Ok(Some(_))));
    let stat = (OP_STAT, [&PID.to_le_bytes()[..], &pair("/tmp/l")].concat());
    assert!(asked.contains(&stat), "{asked:?}");
}

#[test]
fn the_errno_the_gates_give_a_link_is_the_answer() {
    let (out, _) = run("/tmp/l/x", OP_STAT, "/tmp/l");
    assert_eq!(out.map_err(|r| status(&r)), Err(ENOENT));
}

#[test]
fn a_request_refused_as_sent_never_reaches_its_links() {
    let (out, asked) = run("/tmp/l/x", OP_OPEN, "/tmp/l/x");
    assert_eq!(out.map_err(|r| status(&r)), Err(ENOENT));
    assert_eq!(asked.len(), 1);
}
