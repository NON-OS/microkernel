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

//! The order of what the link pass tells: where a link led is gated before
//! any answer about it, and one request passes 40 links in all.

use super::link_walk::walk;
use super::tests::{led, linked, pair, refused};
use crate::files_fixture::PID;
use crate::protocol::{
    Request, ELOOP, ENOENT, OP_MKDIR, OP_OPEN, OP_STAT, O_CREATE, O_EXCL, REQ_NOFOLLOW,
};
use crate::store::{CallerRoot::Unrooted, OneRoot};

#[test]
fn where_a_link_led_is_gated_before_anything_is_told_of_it() {
    let mut s = linked();
    s.make_link("/tmp/d/own", "/tmp/e", PID, &Unrooted).unwrap();
    let hidden = |p: &str| (p == "/tmp/d/own").then_some(ENOENT);
    let run = |op: u16, flags: u16, tail: &[u8]| {
        let payload = [&PID.to_le_bytes()[..], &pair("/tmp/l/own"), tail].concat();
        let req = Request { op, flags, request_id: 1, payload: &payload };
        walk(&s, &req, || Ok(PID), &OneRoot::new(&|| Unrooted), hidden)
    };
    assert_eq!(run(OP_MKDIR, 0, &[]), Err(ENOENT));
    assert_eq!(run(OP_OPEN, REQ_NOFOLLOW, &[0; 4]), Err(ENOENT));
    assert_eq!(run(OP_OPEN, 0, &(O_CREATE | O_EXCL).to_le_bytes()), Err(ENOENT));
    let target = |p: &str| (p == "/tmp/e").then_some(ENOENT);
    let payload = [&PID.to_le_bytes()[..], &pair("/tmp/l/own")].concat();
    let req = Request { op: OP_STAT, flags: 0, request_id: 1, payload: &payload };
    assert_eq!(walk(&s, &req, || Ok(PID), &OneRoot::new(&|| Unrooted), target), Err(ENOENT));
}

#[test]
fn the_parents_and_the_last_component_share_40_links() {
    let mut s = linked();
    for i in 0..30 {
        let next = if i == 29 { String::from("/tmp/d") } else { format!("/tmp/p{}", i + 1) };
        s.make_link(&format!("/tmp/p{i}"), &next, PID, &Unrooted).unwrap();
    }
    for i in 0..11 {
        s.make_link(&format!("/tmp/d/q{i}"), &format!("q{}", i + 1), PID, &Unrooted).unwrap();
    }
    assert_eq!(led(&s, OP_STAT, 0, &["/tmp/p0/q1"]), ["/tmp/d/q11"]);
    assert_eq!(refused(&s, OP_STAT, 0, &["/tmp/p0/q0"]), Some(ELOOP));
}
