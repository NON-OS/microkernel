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

//! L3 of the rooted links, the gate: `within` admits OP_SYMLINK and
//! OP_READLINK with their one path inside the root of the caller, the tool
//! gate holds that path to the run of the caller, and the rooted gate
//! refuses both to pid 0 for itself and to a root the kernel cannot answer.

use super::caller_root::{held_by, CallerRoot};
use super::tests::pair;
use crate::protocol::{OP_READLINK, OP_SYMLINK};
use crate::server::{rooted::within, tool_tree::tool_served};
use crate::tests::rooted_link_store_tests::{C, R};

const TOOL: u32 = 53;
const UNROOTED: u32 = 55;

#[test]
fn within_and_the_tool_gate_hold_the_one_path_of_a_link_op() {
    let (norm, inside, outside) =
        (crate::normalize, pair(&format!("{C}/l")), pair(&format!("{R}/l")));
    for op in [OP_SYMLINK, OP_READLINK] {
        assert!(within(op, &[&inside[..], &pair("x")].concat(), C, norm), "op {op} inside");
        assert!(!within(op, &outside, C, norm) && !within(op, &[], C, norm), "op {op}");
        for root in [CallerRoot::Kernel, CallerRoot::Unknown] {
            assert!(!held_by(op, &[0; 4], (0, false), norm, || &root), "op {op} for {root:?}");
        }
    }
    let read = |pid: u32, sender, root: Option<&str>| {
        let payload = [&pid.to_le_bytes()[..], &outside].concat();
        tool_served(OP_READLINK, &payload, sender, norm, |_| root.map(String::from))
    };
    let other = "/tmp/rustc/00000000000000aa.2";
    assert!(read(TOOL, TOOL, Some(R)), "the tool in its run");
    assert!(
        !read(UNROOTED, UNROOTED, None) && !read(TOOL, TOOL, Some(other)) && !read(0, 0, Some(R))
    );
}
