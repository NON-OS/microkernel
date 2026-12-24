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

//! L1 of the rooted links, opened by L3: the link handlers hand the store
//! the one answer of the request as the gate held it, so a rooted caller
//! makes and reads a link stamped with its root, and a root the kernel
//! cannot answer, or pid 0 for itself, makes and reads none.

use super::links::{readlink, symlink};
use super::tests::pair;
use crate::protocol::{Request, EACCES, HDR_LEN, OP_READLINK, OP_SYMLINK};
use crate::store::CallerRoot::{Kernel, Unknown, Unrooted};
use crate::store::Stamp;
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
fn the_handlers_hand_the_store_the_one_root_and_it_refuses_kernel_and_unknown() {
    let mut s = store();
    s.make_link(&format!("{R}/l"), "x", 7, &at(R)).expect("a link stamped R");
    let (made, read) = (format!("{R}/m"), format!("{R}/l"));
    // The rooted caller last, so a link made for another root would be EEXIST.
    for root in [Kernel, Unknown, at(R)] {
        let want = if root == at(R) { 0 } else { EACCES };
        for (op, parts) in [(OP_SYMLINK, [made.as_str(), "x"]), (OP_READLINK, [read.as_str(), ""])]
        {
            let tail: Vec<u8> =
                parts.iter().filter(|p| !p.is_empty()).flat_map(|p| pair(p)).collect();
            let payload = [&7u32.to_le_bytes()[..], &tail].concat();
            let req = Request { op, flags: 0, request_id: 1, payload: &payload };
            let rx = if op == OP_SYMLINK {
                symlink(&mut s, req, 7, || root.clone())
            } else {
                readlink(&mut s, req, 7, || root.clone())
            };
            assert_eq!(status(&rx), want, "op {op} for {root:?}");
        }
    }
    assert_eq!(s.link_at(&made).and_then(|(_, _, stamp)| stamp.cloned()), Stamp::new(R));
    // Nor is either root read as unrooted, which would read the link of 7.
    s.make_link("/tmp/a/u", "x", 7, &Unrooted).expect("an unstamped link");
    let payload = [&7u32.to_le_bytes()[..], &pair("/tmp/a/u")].concat();
    for root in [Kernel, Unknown] {
        let req = Request { op: OP_READLINK, flags: 0, request_id: 1, payload: &payload };
        assert_eq!(status(&readlink(&mut s, req, 7, || root.clone())), EACCES, "{root:?}");
    }
}

#[test]
fn the_link_ops_take_the_one_root_and_no_request_names_its_trees() {
    assert!(DISPATCH.contains("let root = || one.get().clone();"));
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
