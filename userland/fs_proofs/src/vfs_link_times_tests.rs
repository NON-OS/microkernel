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

//! utimensat with AT_SYMLINK_NOFOLLOW at a link: SETTIMES asked not to
//! follow sets the times of the link itself, for any caller the rule of
//! use admits (its unrooted maker, or any pid held exactly to its stamp),
//! checked in the walk and again in the store under the one answer of the
//! request; a root that only holds the stamp looks and never sets. The
//! NOFOLLOW stat shows them; no read moves them.

use std::cell::Cell;

use super::admit::admit;
use super::caller_root::{caller_root, held_by, kernel_root, OneRoot};
use super::links::readlink;
use super::settimes::settimes;
use super::tests::pair;
use crate::protocol::{
    encode_response, Request, EACCES, HDR_LEN, OP_READLINK, OP_SETTIMES, REQ_NOFOLLOW, TIME_OMIT,
};
use crate::server::stat::stat;
use crate::store::{CallerRoot::Unrooted, Store, Times};
use crate::tests::rooted_link_store_tests::{at, store, C, R};
use nonos_libc::set_file_root;

pub(super) const MAKER: u32 = 141;
pub(super) const OTHER: u32 = 142;
pub(super) const HELD: u32 = 143;
pub(super) const RUNNER: u32 = 144;
pub(super) const LOST: u32 = 145;

fn roots() {
    let _ = [(HELD, Ok(C.as_bytes())), (RUNNER, Ok(R.as_bytes())), (LOST, Err(-3))]
        .map(|(pid, answer)| set_file_root(pid, answer));
}

/// `/tmp/l` to `/tmp/f` by MAKER, and `C/l` to `C/f` stamped C.
pub(super) fn linked() -> Store {
    roots();
    let mut s = store();
    s.install_chunk("/tmp/f", 0, b"f", 0, true).expect("/tmp/f");
    s.install_chunk(&format!("{C}/f"), 0, b"f", 0, true).expect("C/f");
    s.make_link("/tmp/l", "/tmp/f", MAKER, &Unrooted).expect("/tmp/l");
    s.make_link(&format!("{C}/l"), "f", HELD, &at(C)).expect("C/l");
    s.make_link("/tmp/k", "/tmp/f", 0, &Unrooted).expect("/tmp/k by pid 0");
    s
}

/// The status of `op` by `sender` for `pid` at `path`, gated, walked and
/// handled as dispatch does, the kernel asked through the shim; and how
/// often it was asked.
pub(super) fn send(
    s: &mut Store,
    (op, flags): (u16, u16),
    (sender, pid): (u32, u32),
    path: &str,
    t: [u64; 2],
) -> (i32, usize) {
    let words = if op == OP_SETTIMES {
        [t[0].to_le_bytes(), t[1].to_le_bytes()].concat()
    } else {
        Vec::new()
    };
    let payload = [&pid.to_le_bytes()[..], &pair(path), &words].concat();
    let req = Request { op, flags, request_id: 1, payload: &payload };
    let asks = Cell::new(0);
    let ask = || {
        asks.set(asks.get() + 1);
        caller_root(&payload, sender, kernel_root)
    };
    let one = OneRoot::new(&ask);
    let gate = |r: &Request<'_>| {
        let held = held_by(r.op, r.payload, sender, crate::normalize, || one.get());
        (!held).then(|| encode_response(r.op, r.flags, r.request_id, EACCES, &[]))
    };
    let rx = match admit(s, &req, gate, || Ok(pid), &one) {
        Err(reply) => reply,
        Ok(led) => {
            let payload = led.unwrap_or_else(|| payload.clone());
            let req = Request { payload: &payload, ..req };
            match op {
                OP_SETTIMES => settimes(s, req, sender, || one.get().clone()),
                OP_READLINK => readlink(s, req, sender, || one.get().clone()),
                _ => stat(s, req, sender),
            }
        }
    };
    (i32::from_le_bytes(rx[HDR_LEN..HDR_LEN + 4].try_into().expect("a status")), asks.get())
}

pub(super) const SET: (u16, u16) = (OP_SETTIMES, REQ_NOFOLLOW);
pub(super) const T: [u64; 2] = [1_000, 2_000];

pub(super) fn times(s: &Store, path: &str) -> Times {
    let [modified, accessed, born] = s.link_stat(path).expect("a link").1;
    Times { accessed, modified, born }
}

#[test]
fn the_maker_sets_the_times_of_its_link_and_the_named_file_keeps_its_own() {
    let mut s = linked();
    let (file, born) = (s.times("/tmp/f").expect("/tmp/f"), times(&s, "/tmp/l").born);
    assert_eq!(send(&mut s, SET, (MAKER, MAKER), "/tmp/l", T), (0, 1));
    assert_eq!(times(&s, "/tmp/l"), Times { accessed: 1_000, modified: 2_000, born });
    assert_eq!(s.times("/tmp/f"), Ok(file), "the named file");
    assert_eq!(send(&mut s, SET, (MAKER, MAKER), "/tmp/l", [TIME_OMIT, 3_000]).0, 0);
    assert_eq!(times(&s, "/tmp/l"), Times { accessed: 1_000, modified: 3_000, born });
    assert_eq!(send(&mut s, SET, (MAKER, MAKER), "/tmp/l", [4_000, TIME_OMIT]).0, 0);
    assert_eq!(times(&s, "/tmp/l"), Times { accessed: 4_000, modified: 3_000, born });
}
