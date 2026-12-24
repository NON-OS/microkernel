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

//! L0 of the rooted links, opened by L3: OP_SYMLINK and OP_READLINK held to
//! `within` for a `Rooted` caller and shut to `Unknown` and `Kernel`, sender
//! 0 included, by the rooted gate over the kernel answer of the shim, driven
//! through the link pass of dispatch and the real handlers.

use super::admit::admit;
use super::caller_root::{caller_root, held_by, kernel_root, CallerRoot, OneRoot};
use super::links::{readlink, symlink};
use super::tests::pair;
use crate::protocol::{encode_response, Request, EACCES, EEXIST, HDR_LEN, OP_READLINK, OP_SYMLINK};
use crate::store::{CallerRoot::Unrooted, Store};
use nonos_libc::set_file_root;

const R: &str = "/tmp/rustc/00000000000000aa.1";
const ROOTED: u32 = 41;
const UNKNOWN: u32 = 42;
const UNROOTED: u32 = 43;
const ESRCH: i64 = -3;
const GATE: &str = include_str!("../../capsule_vfs/src/server/fs_gate/refuse.rs");
const ASK: &str = include_str!("../../capsule_vfs/src/server/fs_gate/root_ask.rs");

/// The status and body of `op` by `sender` for `pid`, gated, walked and handled as dispatch does.
pub(super) fn send(s: &mut Store, op: u16, sender: u32, pid: u32, ps: &[&str]) -> (i32, Vec<u8>) {
    let tail: Vec<u8> = ps.iter().flat_map(|p| pair(p)).collect();
    let payload = [&pid.to_le_bytes()[..], &tail].concat();
    let req = Request { op, flags: 0, request_id: 1, payload: &payload };
    let ask = || caller_root(&payload, sender, kernel_root);
    let one = OneRoot::new(&ask);
    let gate = |r: &Request<'_>, met| {
        let held = held_by(r.op, r.payload, (sender, met), crate::normalize, || one.get());
        (!held).then(|| encode_response(r.op, r.flags, r.request_id, EACCES, &[]))
    };
    let root = || one.get().clone();
    let rx = match admit(s, &req, gate, || Ok(pid), &one) {
        Err(reply) => reply,
        Ok(Some(_)) => panic!("no link on the way of {ps:?}"),
        Ok(None) if op == OP_SYMLINK => symlink(s, req, sender, root),
        Ok(None) => readlink(s, req, sender, root),
    };
    let (head, body) = rx.split_at(HDR_LEN + 4);
    (i32::from_le_bytes(head[HDR_LEN..].try_into().expect("a status")), body.to_vec())
}

/// The kernel of the test, `R`, and a link at `/tmp/own<pid>` by each pid.
fn store() -> Store {
    let _ = [(ROOTED, Ok(R.as_bytes())), (UNKNOWN, Err(ESRCH))].map(|(p, a)| set_file_root(p, a));
    let mut s = Store::new();
    ["/tmp", "/tmp/rustc", R, "/tmp/d"].iter().for_each(|d| s.mkdir(d, 0).expect("mkdir"));
    for pid in [0, ROOTED, UNKNOWN, UNROOTED] {
        s.make_link(&format!("/tmp/own{pid}"), "/tmp/d", pid, &Unrooted).expect("a link");
    }
    s
}

#[test]
fn the_link_ops_are_held_within_a_root_and_shut_to_an_unknown_or_kernel_caller() {
    let mut s = store();
    let (r_link, r_made) = (format!("{R}/l"), format!("{R}/m"));
    // Sender 0 for each pid, then each pid as its own sender.
    for (sender, pid) in [(0, ROOTED), (ROOTED, ROOTED), (0, UNKNOWN), (0, 0), (UNKNOWN, UNKNOWN)] {
        for path in ["/tmp/x", &r_link].into_iter().take(if pid == ROOTED { 1 } else { 2 }) {
            let made = send(&mut s, OP_SYMLINK, sender, pid, &[path, "d"]);
            assert_eq!(made.0, EACCES, "symlink {path} by {sender} for {pid}");
        }
        let read = send(&mut s, OP_READLINK, sender, pid, &[&format!("/tmp/own{pid}")]);
        assert_eq!(read, (EACCES, Vec::new()), "readlink by {sender} for {pid}");
    }
    let made = [(0, ROOTED, &r_link[..]), (ROOTED, ROOTED, &r_made), (0, UNROOTED, "/tmp/x")];
    for (sender, pid, path) in made.into_iter().chain([(UNROOTED, UNROOTED, "/tmp/x1")]) {
        assert_eq!(send(&mut s, OP_SYMLINK, sender, pid, &[path, "d"]).0, 0, "{path}");
        assert_eq!(send(&mut s, OP_READLINK, sender, pid, &[path]), (0, b"d".to_vec()), "{path}");
    }
    assert_eq!(send(&mut s, OP_SYMLINK, ROOTED, ROOTED, &[&r_link, "d"]).0, EEXIST);
    assert_eq!(s.link_at(&r_link).map(|(_, owner, _)| owner), Some(ROOTED), "made for ROOTED");
}

#[test]
fn the_root_of_a_request_is_asked_once_and_never_for_pid_0() {
    let asked = core::cell::Cell::new(0);
    let ask = |pid| {
        asked.set(asked.get() + 1);
        kernel_root(pid)
    };
    let (long, bad) = (format!("/tmp/{}", "a".repeat(300)), [b'/', 0xff]);
    let roots = [(ROOTED, Ok(R.as_bytes())), (44, Ok(long.as_bytes())), (45, Ok(&bad[..]))];
    roots.into_iter().for_each(|(pid, root)| set_file_root(pid, root));
    set_file_root(UNKNOWN, Err(ESRCH));
    set_file_root(46, Ok(&[b'a'; 5000]));
    let for_pid = |pid: u32| pid.to_le_bytes().to_vec();
    assert_eq!(caller_root(&for_pid(0), 0, ask), CallerRoot::Kernel);
    assert_eq!(caller_root(&[], 0, ask), CallerRoot::Kernel, "a short kernel request");
    assert_eq!(asked.get(), 0, "the kernel asked for pid 0");
    assert_eq!(caller_root(&for_pid(UNROOTED), 0, ask), CallerRoot::Unrooted);
    assert_eq!(caller_root(&for_pid(44), 0, ask), CallerRoot::Rooted(long), "a long root");
    for pid in [UNKNOWN, 45, 46] {
        assert_eq!(caller_root(&for_pid(pid), 0, ask), CallerRoot::Unknown, "pid {pid}");
    }
    // A sender other than 0 is its own caller, whatever pid it names.
    assert_eq!(caller_root(&for_pid(UNROOTED), ROOTED, ask), CallerRoot::Rooted(R.into()));
    assert_eq!(asked.get(), 6);
}

#[test]
fn held_is_the_rooted_gate_and_refusal_answers_its_no() {
    let held = &ASK[ASK.find("pub(super) fn held(").expect("held moved")..];
    assert!(held.starts_with("pub(super) fn held(req: &Request<'_>, sender_pid: u32, at: Met<'_, '_>) -> bool {\n    // Named in full, so the text a proof pins is the gate it runs.\n    let by = (sender_pid, at.met);\n    super::caller_root::held_by(req.op, req.payload, by, super::normalize, || at.root.get())\n}\n"));
    let refusal = &GATE[GATE.find("pub fn refusal(").expect("refusal moved")..];
    assert!(refusal.contains("    if rule::allows(sender_pid, |pid| asks.holds(pid, CAP_FILE_SYSTEM))\n        && reaches(req, sender_pid, asks)\n        && root_ask::held(req, sender_pid, at)\n    {\n        return None;\n    }\n    Some(encode_response(req.op, req.flags, req.request_id, EACCES, &[]))\n}"));
}
