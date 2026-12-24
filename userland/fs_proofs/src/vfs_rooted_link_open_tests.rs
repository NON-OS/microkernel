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

//! L3 of the rooted links, opened: a rooted caller, or sender 0 acting for
//! it, makes and reads a link with one path inside its root, through the
//! rooted and tool gates, the walk and the real handlers, and the link ends
//! with its maker; pid 0 for itself and a root the kernel cannot answer
//! make and read none, and an unrooted caller is served as before.

use std::cell::Cell;

use super::admit::admit;
use super::caller_root::{caller_root, held_by, OneRoot, Unanswered};
use super::links::{readlink, symlink};
use super::tests::pair;
use crate::protocol::{encode_response, Request, EACCES, ENOENT, EPERM, HDR_LEN};
use crate::protocol::{OP_READLINK, OP_SYMLINK};
use crate::server::tool_tree::tool_served;
use crate::store::{CallerRoot, CallerRoot::Unrooted, Stamp, Store};
use crate::tests::rooted_link_store_tests::{store, C, R};

const P: u32 = 51;
const Q: u32 = 52;
const TOOL: u32 = 53;
const UNKNOWN: u32 = 54;
const UNROOTED: u32 = 55;

fn root_of(pid: u32) -> Result<Option<String>, Unanswered> {
    match pid {
        P | Q => Ok(Some(C.into())),
        TOOL => Ok(Some(R.into())),
        UNKNOWN => Err(Unanswered),
        _ => Ok(None),
    }
}

/// The status and body of `op` by `sender` for `pid`, through the rooted
/// and tool gates, the walk and the handlers, the kernel asked at most once.
fn send(s: &mut Store, op: u16, (sender, pid): (u32, u32), parts: &[&str]) -> (i32, Vec<u8>) {
    let tail: Vec<u8> = parts.iter().flat_map(|p| pair(p)).collect();
    let payload = [&pid.to_le_bytes()[..], &tail].concat();
    let req = Request { op, flags: 0, request_id: 1, payload: &payload };
    let asks = Cell::new(0);
    let ask = || {
        asks.set(asks.get() + 1);
        caller_root(&payload, sender, root_of)
    };
    let one = OneRoot::new(&ask);
    let gate = |r: &Request<'_>, met| {
        let reply = |errno| Some(encode_response(r.op, r.flags, r.request_id, errno, &[]));
        if !held_by(r.op, r.payload, (sender, met), crate::normalize, || one.get()) {
            return reply(EACCES);
        }
        // The one root, as tool_held reads it, so no gate asks the kernel again.
        let rooted = |_| match one.get() {
            CallerRoot::Rooted(root) => Some(root.clone()),
            CallerRoot::Unrooted | CallerRoot::Kernel | CallerRoot::Unknown => None,
        };
        let served = tool_served(r.op, r.payload, sender, crate::normalize, rooted);
        (!served).then(|| reply(ENOENT)).flatten()
    };
    let rx = match admit(s, &req, gate, || Ok(pid), &one) {
        Err(rx) => rx,
        Ok(Some(_)) => panic!("no link on the way of {parts:?}"),
        Ok(None) if op == OP_SYMLINK => symlink(s, req, sender, || one.get().clone()),
        Ok(None) => readlink(s, req, sender, || one.get().clone()),
    };
    assert!(asks.get() <= 1, "the kernel asked twice");
    let (head, body) = rx.split_at(HDR_LEN + 4);
    (i32::from_le_bytes(head[HDR_LEN..].try_into().expect("a status")), body.to_vec())
}

#[test]
fn a_rooted_caller_makes_and_reads_inside_its_root_alone_and_its_links_end_with_it() {
    let mut s = store();
    for file in [&format!("{R}/f")[..], "/tmp/f"] {
        s.install_bytes(file, 0, b"f", 0).expect(file);
    }
    s.make_link("/tmp/u", "/tmp/a", UNROOTED, &Unrooted).expect("an unrooted link");
    let (l, k) = (format!("{C}/l"), format!("{C}/k"));
    assert_eq!(send(&mut s, OP_SYMLINK, (P, P), &[&l, "x"]).0, 0);
    assert_eq!(send(&mut s, OP_SYMLINK, (0, P), &[&k, "x"]).0, 0, "sender 0 for P");
    assert_eq!(s.link_at(&k).map(|(_, o, st)| (o, st.cloned())), Some((P, Stamp::new(C))));
    for who in [(P, P), (Q, Q), (0, P), (0, Q)] {
        assert_eq!(send(&mut s, OP_READLINK, who, &[&l]), (0, b"x".to_vec()), "{who:?}");
    }
    assert_eq!(send(&mut s, OP_READLINK, (TOOL, TOOL), &[&l]).0, EACCES, "the tool");
    for who in [(P, P), (0, P)] {
        for target in ["../../..", "/etc"] {
            assert_eq!(send(&mut s, OP_SYMLINK, who, &[&format!("{C}/up"), target]).0, EPERM);
        }
        assert_eq!(send(&mut s, OP_SYMLINK, who, &[&format!("{R}/l"), "x"]).0, EACCES, "{who:?}");
        let outside = ["f", "a", "none"].map(|n| format!("{R}/{n}"));
        for path in outside.iter().map(String::as_str).chain(["/tmp/f", "/tmp/none"]) {
            assert_eq!(send(&mut s, OP_READLINK, who, &[path]).0, EACCES, "{path} by {who:?}");
        }
    }
    for who in [(0, 0), (UNKNOWN, UNKNOWN), (0, UNKNOWN)] {
        assert_eq!(send(&mut s, OP_SYMLINK, who, &["/tmp/n", "x"]).0, EACCES, "{who:?}");
        assert_eq!(send(&mut s, OP_READLINK, who, &["/tmp/u"]).0, EACCES, "{who:?}");
    }
    for (who, path) in [((0, UNROOTED), "/tmp/x0"), ((UNROOTED, UNROOTED), "/tmp/x1")] {
        assert_eq!(send(&mut s, OP_SYMLINK, who, &[path, "d"]).0, 0, "{path}");
        assert_eq!(send(&mut s, OP_READLINK, who, &[path]), (0, b"d".to_vec()), "{path}");
    }
    assert!(s.link_at("/tmp/n").is_none() && s.link_at(&format!("{R}/l")).is_none());
    // A link owned by pid 0 would go here: 0 reads as ended, as in the shim.
    s.drop_links_of_ended(|pid| [P, UNROOTED].contains(&pid));
    assert!(s.link_at(&k).is_some() && s.link_at(&l).is_some(), "P lives");
    s.drop_links_of_ended(|pid| pid == UNROOTED);
    assert!(s.link_at(&k).is_none() && s.link_at(&l).is_none(), "ended with P");
}
