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

//! What the link pass does with a link on the way of a request: follows it
//! for its maker and rebuilds the request over where it leads, or answers
//! the errno a link at the last component earns.

use super::link_walk::walk;
use super::tests::{led, linked, pair, refused, walk_as};
use crate::files_fixture::PID;
use crate::protocol::{
    Request, EEXIST, ELOOP, ENOENT, OP_CHMOD, OP_COPY, OP_DIRSTAT, OP_JOURNAL_TOUCH, OP_LIST,
    OP_MKDIR, OP_OPEN, OP_READLINK, OP_RENAME, OP_SETTIMES, OP_STAT, OP_SYMLINK, OP_TRUNCATE,
    OP_UNLINK, O_CREATE, O_EXCL, REQ_NOFOLLOW,
};
use crate::store::{CallerRoot::Unrooted, OneRoot};

#[test]
fn a_request_follows_a_link_for_its_maker() {
    let s = linked();
    for op in [OP_OPEN, OP_LIST, OP_STAT] {
        assert_eq!(led(&s, op, 0, &["/tmp/l"]), ["/tmp/d"], "op {op}");
    }
    assert_eq!(led(&s, OP_UNLINK, 0, &["/tmp/l/x"]), ["/tmp/d/x"]);
    assert_eq!(led(&s, OP_MKDIR, 0, &["/tmp/l/a/b"]), ["/tmp/d/a/b"]);
    assert_eq!(led(&s, OP_RENAME, 0, &["/tmp/d/x", "/tmp/l/y"]), ["/tmp/d/x", "/tmp/d/y"]);
}

#[test]
fn what_a_link_at_the_last_component_meets() {
    let s = linked();
    assert_eq!(refused(&s, OP_OPEN, REQ_NOFOLLOW, &["/tmp/l"]), Some(ELOOP));
    assert_eq!(refused(&s, OP_MKDIR, 0, &["/tmp/l"]), Some(EEXIST));
    assert_eq!(refused(&s, OP_JOURNAL_TOUCH, 0, &["/tmp/l"]), Some(ELOOP));
    for op in [OP_UNLINK, OP_READLINK, OP_SYMLINK] {
        assert_eq!(walk_as(&s, Ok(PID), op, 0, &["/tmp/l"]), Ok(None), "op {op}");
    }
    assert_eq!(walk_as(&s, Ok(PID), OP_COPY, 0, &["/tmp/l", "/tmp/c"]), Ok(None));
    assert_eq!(walk_as(&s, Ok(PID), OP_RENAME, 0, &["/tmp/l", "/tmp/m"]), Ok(None));
    assert_eq!(walk_as(&s, Ok(PID), OP_STAT, REQ_NOFOLLOW, &["/tmp/l"]), Ok(None));
    assert_eq!(walk_as(&s, Ok(PID), OP_SETTIMES, REQ_NOFOLLOW, &["/tmp/l"]), Ok(None));
    assert_eq!(walk_as(&s, Ok(PID), OP_OPEN, 0, &["/tmp/d"]), Ok(None));
}

#[test]
fn a_new_file_alone_is_never_made_through_a_link() {
    let s = linked();
    let rest = [&pair("/tmp/l")[..], &(O_CREATE | O_EXCL).to_le_bytes()].concat();
    let payload = [&PID.to_le_bytes()[..], &rest].concat();
    let req = Request { op: OP_OPEN, flags: 0, request_id: 1, payload: &payload };
    assert_eq!(walk(&s, &req, || Ok(PID), &OneRoot::new(&|| Unrooted), |_| None), Err(EEXIST));
}

#[test]
fn a_link_is_passed_only_where_the_gate_lets_its_caller_look() {
    let s = linked();
    let payload = [&PID.to_le_bytes()[..], &pair("/tmp/l/x")].concat();
    let req = Request { op: OP_OPEN, flags: 0, request_id: 1, payload: &payload };
    let gate = |p: &str| (p == "/tmp/l").then_some(ENOENT);
    assert_eq!(walk(&s, &req, || Ok(PID), &OneRoot::new(&|| Unrooted), gate), Err(ENOENT));
}

#[test]
fn a_link_reached_through_a_parent_link_keeps_its_rules() {
    let mut s = linked();
    s.make_link("/tmp/d/own", "/tmp/e", PID, &Unrooted).unwrap();
    s.make_link("/tmp/d/theirs", "/tmp/e", PID + 1, &Unrooted).unwrap();
    for name in ["/tmp/l/own", "/tmp/l/theirs"] {
        assert_eq!(refused(&s, OP_MKDIR, 0, &[name]), Some(EEXIST), "{name}");
        assert_eq!(refused(&s, OP_OPEN, REQ_NOFOLLOW, &[name]), Some(ELOOP), "{name}");
    }
    let rest = [&pair("/tmp/l/own")[..], &(O_CREATE | O_EXCL).to_le_bytes()].concat();
    let payload = [&PID.to_le_bytes()[..], &rest].concat();
    let req = Request { op: OP_OPEN, flags: 0, request_id: 1, payload: &payload };
    assert_eq!(walk(&s, &req, || Ok(PID), &OneRoot::new(&|| Unrooted), |_| None), Err(EEXIST));
}

#[test]
fn no_op_asked_not_to_follow_goes_through_a_last_link() {
    let s = linked();
    for op in [OP_CHMOD, OP_TRUNCATE, OP_LIST, OP_DIRSTAT] {
        assert_eq!(refused(&s, op, REQ_NOFOLLOW, &["/tmp/l"]), Some(ELOOP), "op {op}");
        assert_eq!(led(&s, op, 0, &["/tmp/l"]), ["/tmp/d"], "op {op}");
    }
    // SETTIMES asked not to follow sets the link itself (link_times_tests).
    assert_eq!(led(&s, OP_SETTIMES, 0, &["/tmp/l"]), ["/tmp/d"]);
}
