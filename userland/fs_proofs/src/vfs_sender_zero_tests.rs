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

//! Sender 0, the client of the kernel, held on every request to the root
//! of the pid it names (ADR 0006, the sender 0 record), through the four
//! gates as vfs ships them: each request gets the status that pid gets
//! sending it itself, and a refused one never reaches the walk.

use super::four_gates_tests::{ask, rooted_rows, OTHER, ROOTED, UNKNOWN, UNROOTED};
use crate::protocol::{EACCES, ENOENT, OP_STAT, OP_UNLINK};
use crate::store::{CallerRoot::Unrooted, Store};

#[test]
fn sender_0_for_a_rooted_pid_gets_the_answer_of_that_pid_on_every_request() {
    let s = Store::new();
    for (op, paths, want) in rooted_rows() {
        let paths: Vec<&str> = paths.iter().map(String::as_str).collect();
        let (status, walked) = ask(&s, 0, ROOTED, op, &paths);
        assert_eq!(status, want, "op {op} on {paths:?}");
        assert!(want == 0 || !walked, "op {op} on {paths:?} walked before the gate");
    }
}

#[test]
fn sender_0_is_refused_outside_the_root_before_any_link_is_looked_up() {
    let mut s = Store::new();
    ["/tmp", "/tmp/v"].iter().for_each(|d| s.mkdir(d, 0).expect(d));
    s.make_link("/tmp/u", "/tmp/v", 5, &Unrooted).expect("/tmp/u");
    assert_eq!(ask(&s, 0, ROOTED, OP_STAT, &["/tmp/u/f"]), (EACCES, false));
    assert_eq!(ask(&s, 0, ROOTED, OP_UNLINK, &["/tmp/u"]), (EACCES, false));
}

#[test]
fn sender_0_for_an_unknown_root_is_refused_and_for_an_unrooted_pid_served() {
    let s = Store::new();
    assert_eq!(ask(&s, 0, UNKNOWN, OP_UNLINK, &["/tmp/x"]), (EACCES, false));
    assert_eq!(ask(&s, 0, UNKNOWN, OP_STAT, &["/tmp/x"]), (EACCES, false));
    assert_eq!(ask(&s, 0, UNROOTED, OP_STAT, &["/tmp/x"]).0, 0);
    assert_eq!(ask(&s, 0, UNROOTED, OP_STAT, &[OTHER]).0, ENOENT, "the tool gate");
}
