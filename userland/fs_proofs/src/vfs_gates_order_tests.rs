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

//! The owned gate and the read only gate as gates.rs asks them, after the
//! rooted gate: an owned tree is ENOENT to all but its owner, a write under
//! `/toolchains` EROFS, and a rooted caller outside its root EACCES first.

use super::super::admit::admit;
use super::super::tests::pair;
use super::four_gates_tests::{ROOTED, UNROOTED};
use super::fs_gate::{root_ask::request_root, Asks, CAP_FILE_SYSTEM};
use super::gates::refused;
use crate::protocol::{Request, EACCES, ENOENT, EROFS, HDR_LEN, OP_MKDIR, OP_STAT};
use crate::store::{OneRoot, Store};
use nonos_libc::set_file_root;

const WALLET: u32 = 70;
const VAULT: &str = "/data/wallet.vault";

/// The registry of the test: the wallet holds its name; FileSystem for all.
struct OwnerAsks;

impl Asks for OwnerAsks {
    fn holds(&self, _pid: u32, cap: u64) -> bool {
        cap == CAP_FILE_SYSTEM
    }

    fn owner(&self, name: &[u8]) -> Option<(u32, u32)> {
        (name == b"app.nonos_wallet").then_some((WALLET, 4734))
    }
}

/// The status of `op` on `path` from `pid` for itself, 0 when admitted.
fn ask(pid: u32, op: u16, path: &str) -> i32 {
    set_file_root(ROOTED, Ok(b"/tmp/rustc/00000000000000aa.1"));
    let payload = [&pid.to_le_bytes()[..], &pair(path), &[0; 4][..]].concat();
    let req = Request { op, flags: 0, request_id: 1, payload: &payload };
    let root = || request_root(&payload, pid);
    let one = OneRoot::new(&root);
    let gates = |r: &Request<'_>, met| refused(r, pid, &one, met, &OwnerAsks);
    match admit(&Store::new(), &req, gates, || Ok(pid), &one) {
        Ok(_) => 0,
        Err(rx) => i32::from_le_bytes(rx[HDR_LEN..HDR_LEN + 4].try_into().expect("a status")),
    }
}

#[test]
fn the_owned_and_read_only_gates_answer_after_the_rooted_gate() {
    assert_eq!(ask(UNROOTED, OP_STAT, VAULT), ENOENT, "the owned gate");
    assert_eq!(ask(WALLET, OP_STAT, VAULT), 0, "its owner");
    assert_eq!(ask(ROOTED, OP_STAT, VAULT), EACCES, "the rooted gate first");
    assert_eq!(ask(UNROOTED, OP_MKDIR, "/toolchains/x"), EROFS, "the read only gate");
    assert_eq!(ask(UNROOTED, OP_STAT, "/toolchains/x"), 0, "a read");
}
