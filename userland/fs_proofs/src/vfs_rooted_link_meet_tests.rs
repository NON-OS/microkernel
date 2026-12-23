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

//! L2 of the rooted links, a request that meets a link (ADR 0006, the
//! place page): sender 0 acting for a rooted pid is held to `within` of
//! that root, as sent and as landed, once its request meets a link on the
//! way, at the last component or below a removal or a rename.

use std::cell::Cell;

use super::admit::admit;
use super::caller_root::{caller_root, held_by, OneRoot, Unanswered};
use super::tests::pair;
use crate::protocol::{encode_response, Request, EACCES, ENOENT, HDR_LEN};
use crate::protocol::{OP_OPEN, OP_RENAME, OP_RMDIR, OP_UNLINK};
use crate::server::tool_tree::tool_served;
use crate::store::unit_tests::retarget;
use crate::store::{CallerRoot, CallerRoot::Unrooted, Store};
use crate::tests::rooted_link_store_tests::{at, store, R};

pub(super) const ROOTED: u32 = 41;
pub(super) const UNKNOWN: u32 = 42;

/// The status of `op` by sender 0 for `pid` over `paths`, through the
/// rooted and tool gates, the walk and the store, with the kernel root of
/// the test; and whether the walk asked for the caller at all.
pub(super) fn send(s: &mut Store, pid: u32, op: u16, paths: &[&str]) -> (i32, bool) {
    let tail: Vec<u8> = paths.iter().flat_map(|p| pair(p)).collect();
    let payload = [&pid.to_le_bytes()[..], &tail, &[1, 0, 0, 0][..]].concat();
    let req = Request { op, flags: 0, request_id: 1, payload: &payload };
    let ask = || {
        caller_root(&payload, 0, |pid| match pid {
            ROOTED => Ok(Some(R.into())),
            UNKNOWN => Err(Unanswered),
            _ => Ok(None),
        })
    };
    let one = OneRoot::new(&ask);
    let rooted = || match one.get() {
        CallerRoot::Rooted(r) => Some(r.clone()),
        CallerRoot::Unrooted | CallerRoot::Kernel | CallerRoot::Unknown => None,
    };
    let gate = |r: &Request<'_>, met| {
        let reply = |errno| Some(encode_response(r.op, r.flags, r.request_id, errno, &[]));
        if !held_by(r.op, r.payload, (0, met), crate::normalize, || one.get()) {
            return reply(EACCES);
        }
        let tool = tool_served(r.op, r.payload, 0, crate::normalize, |_| rooted());
        if tool {
            None
        } else {
            reply(ENOENT)
        }
    };
    let walked = Cell::new(false);
    let caller = || {
        walked.set(true);
        Ok(pid)
    };
    let to = match admit(s, &req, gate, caller, &one) {
        Err(rx) => {
            return (i32::from_le_bytes(rx[HDR_LEN..HDR_LEN + 4].try_into().unwrap()), walked.get())
        }
        Ok(led) => led.map_or_else(
            || paths.iter().map(|p| p.to_string()).collect(),
            |p| read(&p, paths.len()),
        ),
    };
    let done = match op {
        OP_UNLINK => s.unlink(&to[0]),
        OP_RMDIR => s.rmdir(&to[0], true),
        OP_RENAME => s.rename(&to[0], &to[1]),
        _ => Ok(()),
    };
    (done.map_or_else(crate::vfs_util::map_store_err, |()| 0), walked.get())
}

/// The `n` paths of a payload let through, past its pid.
fn read(payload: &[u8], n: usize) -> Vec<String> {
    let (mut out, mut at) = (Vec::new(), &payload[4..]);
    for _ in 0..n {
        let len = usize::from(at[0]);
        out.push(String::from_utf8(at[1..=len].to_vec()).expect("a path"));
        at = &at[1 + len..];
    }
    out
}

#[test]
fn sender_0_for_a_rooted_pid_is_held_to_its_root_once_it_meets_a_link() {
    let mut s = store();
    ["/tmp/u", "/tmp/v", "/tmp/v/a"].iter().for_each(|d| s.mkdir(d, 0).expect(d));
    s.install_bytes(&format!("{R}/a/f"), 0, b"f", 0).expect("R/a/f");
    let (l, m) = (format!("{R}/l"), format!("{R}/m"));
    s.make_link(&l, "a", ROOTED, &at(R)).expect("R/l");
    s.make_link(&m, "a", ROOTED, &at(R)).expect("R/m");
    s.make_link("/tmp/u/l", "/tmp/v", 5, &Unrooted).expect("/tmp/u/l");
    s.make_link("/tmp/v/a/l", "/tmp/u", 5, &Unrooted).expect("/tmp/v/a/l");
    // Moved by a direct store write to read above R: `fold_within` refuses.
    retarget(&mut s, &l, "../x");
    retarget(&mut s, &m, "../../b");
    assert_eq!(send(&mut s, ROOTED, OP_OPEN, &[&format!("{l}/f")]).0, EACCES);
    let moved = [format!("{R}/a/f"), format!("{m}/f")];
    assert_eq!(send(&mut s, ROOTED, OP_RENAME, &[&moved[0], &moved[1]]).0, EACCES);
    // What `within` alone refuses.
    retarget(&mut s, &l, "a");
    assert_eq!(send(&mut s, ROOTED, OP_UNLINK, &["/tmp/u/l"]).0, EACCES);
    assert_eq!(send(&mut s, ROOTED, OP_RENAME, &[&l, "/tmp/y"]).0, EACCES);
    assert_eq!(send(&mut s, ROOTED, OP_RMDIR, &["/tmp/v"]).0, EACCES);
    assert!(s.link_at("/tmp/u/l").is_some() && s.link_at(&l).is_some());
    assert!(s.link_at("/tmp/v/a/l").is_some(), "nothing removed");
}
