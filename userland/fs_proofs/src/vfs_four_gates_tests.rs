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

//! The four gates as vfs ships them (gates.rs, refuse.rs), asked through
//! admit as dispatch asks them, over the kernel answer of the shim. Each
//! row is an exact status, so a gate moved or a path left unasked fails.

use std::cell::Cell;

use super::super::admit::admit;
use super::super::tests::pair;
use super::fs_gate::{root_ask::request_root, Asks, CAP_FILE_SYSTEM};
use super::gates::refused;
use crate::protocol::{Request, EACCES, ENOENT, HDR_LEN};
use crate::protocol::{OP_COPY, OP_RENAME, OP_STAT, OP_STORE_UNINSTALL, OP_UNLINK};
use crate::store::{OneRoot, Store};
use nonos_libc::set_file_root;

pub(super) const R: &str = "/tmp/rustc/00000000000000aa.1";
pub(super) const OTHER: &str = "/tmp/rustc/00000000000000aa.2/a";
pub(super) const ROOTED: u32 = 61;
pub(super) const UNROOTED: u32 = 62;
pub(super) const UNKNOWN: u32 = 63;
/// Holds no FileSystem; unset in the kernel of the test, so unrooted.
const NOFS: u32 = 64;

/// The kernel of the test: FileSystem for every pid but NOFS, no owner.
struct TestAsks;

impl Asks for TestAsks {
    fn holds(&self, pid: u32, cap: u64) -> bool {
        cap == CAP_FILE_SYSTEM && pid != NOFS
    }

    fn owner(&self, _name: &[u8]) -> Option<(u32, u32)> {
        None
    }
}

/// The status of `payload` for `op` from `sender`, 0 when admitted, and
/// whether the walk asked for the caller, as dispatch.rs runs them.
pub(super) fn ask_raw(s: &Store, sender: u32, op: u16, payload: &[u8]) -> (i32, bool) {
    set_file_root(ROOTED, Ok(R.as_bytes()));
    set_file_root(UNKNOWN, Err(-3)); // ESRCH: no live process
    let req = Request { op, flags: 0, request_id: 1, payload };
    let ask = || request_root(payload, sender);
    let one = OneRoot::new(&ask);
    let walked = Cell::new(false);
    let caller = || {
        walked.set(true);
        crate::split_caller(payload, sender).map(|(pid, _)| pid)
    };
    let gates = |r: &Request<'_>, met| refused(r, sender, &one, met, &TestAsks);
    match admit(s, &req, gates, caller, &one) {
        Ok(_) => (0, walked.get()),
        Err(rx) => {
            let status = rx[HDR_LEN..HDR_LEN + 4].try_into().expect("a status");
            (i32::from_le_bytes(status), walked.get())
        }
    }
}

/// `op` over `paths` from `sender` for `pid`.
pub(super) fn ask(s: &Store, sender: u32, pid: u32, op: u16, paths: &[&str]) -> (i32, bool) {
    let tail: Vec<u8> = paths.iter().flat_map(|p| pair(p)).collect();
    ask_raw(s, sender, op, &[&pid.to_le_bytes()[..], &tail].concat())
}

/// Op, paths, and the status a rooted pid gets for itself.
pub(super) fn rooted_rows() -> Vec<(u16, Vec<String>, i32)> {
    let (a, b) = (format!("{R}/a"), format!("{R}/b"));
    let s = |v: &[&str]| v.iter().map(|p| p.to_string()).collect::<Vec<_>>();
    vec![
        (OP_STAT, s(&[&a]), 0),
        (OP_STAT, s(&["/tmp/x"]), EACCES),
        (OP_RENAME, s(&[&a, "/tmp/b"]), EACCES),
        (OP_COPY, s(&["/tmp/b", &a]), EACCES),
        (OP_COPY, s(&[&a, "/tmp/b"]), EACCES),
        (OP_RENAME, s(&[&a, &b]), 0),
        (OP_STAT, s(&[OTHER]), EACCES),
        (OP_STORE_UNINSTALL, s(&["/tmp/p"]), EACCES),
    ]
}

#[test]
fn a_rooted_pid_gets_its_own_root_from_the_four_gates_in_their_order() {
    let s = Store::new();
    for (op, paths, want) in rooted_rows() {
        let paths: Vec<&str> = paths.iter().map(String::as_str).collect();
        let (status, walked) = ask(&s, ROOTED, ROOTED, op, &paths);
        assert_eq!(status, want, "op {op} on {paths:?}");
        assert!(want == 0 || !walked, "op {op} on {paths:?} walked before the gate");
    }
    // Its own root, whatever pid it names; the walk is never asked.
    assert_eq!(ask(&s, ROOTED, UNROOTED, OP_STAT, &["/tmp/x"]), (EACCES, false));
}

#[test]
fn every_other_caller_gets_the_answer_of_its_own_root() {
    let s = Store::new();
    assert_eq!(ask(&s, UNROOTED, UNROOTED, OP_STAT, &["/tmp/x"]).0, 0);
    assert_eq!(ask(&s, UNROOTED, UNROOTED, OP_STAT, &[OTHER]).0, ENOENT, "the tool gate");
    assert_eq!(ask(&s, UNKNOWN, UNKNOWN, OP_STAT, &["/tmp/x"]), (EACCES, false));
    assert_eq!(ask(&s, NOFS, NOFS, OP_STAT, &["/tmp/x"]), (EACCES, false), "no FileSystem");
    assert_eq!(ask(&s, 0, 0, OP_STAT, &["/tmp/x"]).0, 0, "pid 0 for itself");
    assert_eq!(ask(&s, 0, 0, OP_UNLINK, &["/tmp/x"]).0, 0, "pid 0 for itself");
    assert_eq!(ask_raw(&s, 0, OP_STAT, &[0, 0]).0, 0, "a short kernel request");
    assert_eq!(ask(&s, 0, ROOTED, OP_STAT, &[&format!("{R}/a")]).0, 0);
}
