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

//! L2 of the rooted links: one kernel answer a request. The gate, the walk
//! and the handlers read it from one `OneRoot`, so a source that answers
//! another root at its second ask is never heard twice, and a root the
//! kernel cannot answer is never read as unrooted.

use std::cell::{Cell, RefCell};

use super::admit::admit;
use super::caller_root::{caller_root, held_by, shut_to_rooted, OneRoot, Unanswered};
use super::links::symlink;
use super::tests::pair;
use crate::protocol::{encode_response, Request, EACCES, HDR_LEN, OP_MKDIR, OP_SYMLINK};
use crate::server::mkdir::mkdir;
use crate::store::{CallerRoot::Unrooted, Store};

const P: u32 = 7;
const RUN: &str = "/tmp/cc/00000000000000aa.2";

type Answer = Result<Option<String>, Unanswered>;

/// The status of `op` by P through a link of P, `/tmp/l` to `/tmp/d` for
/// a symlink and `/tmp/c` to `/tmp/cc` for the mkdir of a run, the kernel
/// answering the root of P with `answers` in turn; how often it was asked;
/// and the store after.
fn send(op: u16, answers: [Answer; 2]) -> (i32, usize, Store) {
    let mut s = Store::new();
    ["/tmp", "/tmp/d", "/tmp/cc"].into_iter().for_each(|d| s.mkdir(d, 0).expect(d));
    s.make_link("/tmp/l", "/tmp/d", P, &Unrooted).expect("a link to /tmp/d");
    s.make_link("/tmp/c", "/tmp/cc", P, &Unrooted).expect("a link to /tmp/cc");
    let tail = if op == OP_SYMLINK {
        [pair("/tmp/l/new"), pair("x")].concat()
    } else {
        pair("/tmp/c/00000000000000aa.2")
    };
    let payload = [&P.to_le_bytes()[..], &tail].concat();
    let req = Request { op, flags: 0, request_id: 1, payload: &payload };
    let (asks, queue) = (Cell::new(0), RefCell::new(Vec::from(answers)));
    let ask = || {
        asks.set(asks.get() + 1);
        caller_root(&payload, P, |_| queue.borrow_mut().remove(0))
    };
    let one = OneRoot::new(&ask);
    let gate = |r: &Request<'_>, met| {
        let held = held_by(r.op, r.payload, (P, met), crate::normalize, || one.get());
        (!held).then(|| encode_response(r.op, r.flags, r.request_id, EACCES, &[]))
    };
    let rx = match admit(&s, &req, gate, || Ok(P), &one) {
        Err(reply) => reply,
        Ok(led) => {
            let payload = led.expect("a link on the way");
            let req = Request { payload: &payload, ..req };
            if op == OP_SYMLINK {
                symlink(&mut s, req, P, || shut_to_rooted(one.get().clone()))
            } else {
                mkdir(&mut s, req, P, || one.get().clone())
            }
        }
    };
    let status = i32::from_le_bytes(rx[HDR_LEN..HDR_LEN + 4].try_into().expect("a status"));
    (status, asks.get(), s)
}

#[test]
fn the_gate_the_walk_and_the_handler_take_the_first_answer() {
    // A second ask would be heard as Unknown, which refuses.
    let (status, asks, s) = send(OP_SYMLINK, [Ok(None), Err(Unanswered)]);
    assert_eq!((status, asks), (0, 1), "the symlink");
    assert!(s.link_at("/tmp/d/new").is_some());
    let (status, asks, s) = send(OP_MKDIR, [Ok(None), Err(Unanswered)]);
    assert_eq!((status, asks), (0, 1), "the mkdir of a run");
    assert!(s.exists(RUN));
}

#[test]
fn a_root_the_kernel_cannot_answer_is_never_read_as_unrooted() {
    for op in [OP_SYMLINK, OP_MKDIR] {
        let (status, asks, s) = send(op, [Err(Unanswered), Ok(None)]);
        assert_eq!((status, asks), (EACCES, 1), "op {op}");
        assert!(s.link_at("/tmp/d/new").is_none() && !s.exists(RUN), "op {op}");
    }
}
