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

//! L1 of the rooted links, held behind L0: the link handlers take the one
//! answer of the request and hand the store no root but `Unrooted` until
//! the gate opens, so no rooted caller makes or reads a link.

use super::caller_root::shut_to_rooted;
use super::links::{readlink, symlink};
use super::tests::pair;
use crate::protocol::{Request, EACCES, HDR_LEN, OP_READLINK, OP_SYMLINK};
use crate::store::CallerRoot::{Kernel, Unknown, Unrooted};
use crate::tests::rooted_link_store_tests::{at, store, R};

const ASK: &str = include_str!("../../capsule_vfs/src/server/fs_gate/root_ask.rs");
const DISPATCH: &str = include_str!("../../capsule_vfs/src/server/dispatch.rs");
const LINKS: &str = include_str!("../../capsule_vfs/src/server/handlers/links.rs");
const RENAME: &str = include_str!("../../capsule_vfs/src/server/handlers/rename.rs");
const WALK: [&str; 3] = [
    include_str!("../../capsule_vfs/src/server/admit.rs"),
    include_str!("../../capsule_vfs/src/server/link_walk.rs"),
    include_str!("../../capsule_vfs/src/server/link_follow.rs"),
];

fn status(rx: &[u8]) -> i32 {
    i32::from_le_bytes(rx[HDR_LEN..HDR_LEN + 4].try_into().expect("a status"))
}

#[test]
fn a_root_that_turns_rooted_after_the_gate_makes_and_reads_no_link() {
    for (asked, handed) in [(Unrooted, Unrooted), (at(R), Unknown), (Kernel, Unknown)] {
        assert_eq!(shut_to_rooted(asked.clone()), handed, "{asked:?}");
    }
    assert_eq!(shut_to_rooted(Unknown), Unknown);
    let mut s = store();
    s.make_link(&format!("{R}/l"), "x", 7, &at(R)).expect("a link stamped R");
    let (made, read) = (format!("{R}/m"), format!("{R}/l"));
    for (op, parts) in [(OP_SYMLINK, [made.as_str(), "x"]), (OP_READLINK, [read.as_str(), ""])] {
        let tail: Vec<u8> = parts.iter().filter(|p| !p.is_empty()).flat_map(|p| pair(p)).collect();
        let payload = [&7u32.to_le_bytes()[..], &tail].concat();
        let req = Request { op, flags: 0, request_id: 1, payload: &payload };
        let root = || shut_to_rooted(at(R));
        let rx = if op == OP_SYMLINK {
            symlink(&mut s, req, 7, root)
        } else {
            readlink(&mut s, req, 7, root)
        };
        assert_eq!(status(&rx), EACCES, "op {op}");
    }
    assert!(s.link_at(&made).is_none(), "no link made");
}

#[test]
fn the_link_ops_take_the_shut_root_and_no_request_names_its_trees() {
    assert!(DISPATCH.contains("let root = || shut_to_rooted(one.get().clone());"));
    assert!(DISPATCH.contains("OP_READLINK => handlers::readlink(store, req, sender_pid, root),"));
    assert_eq!(DISPATCH.matches("request_root(").count(), 1, "the kernel asked twice a request");
    for text in [DISPATCH, LINKS, RENAME].iter().chain(&WALK) {
        assert!(!text.contains("_among("), "only the tests name the trees");
    }
}

#[test]
fn the_gates_ask_the_kernel_through_the_one_root_alone() {
    // Named by its use line and by `request_root`, the one ask of a request.
    assert_eq!(ASK.matches("kernel_root").count(), 2, "a gate asks the kernel again");
    assert_eq!(ASK.matches("request_root(").count(), 1, "a gate asks the kernel again");
}
