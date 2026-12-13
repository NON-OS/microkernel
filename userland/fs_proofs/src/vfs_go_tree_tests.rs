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

//! The third tool tree of vfs, `/tmp/go` (adr/0006-clang-lld-image-bound-go.md):
//! the tree tests of `/tmp/cc` for it. No unrooted caller, none rooted
//! outside it and no run of cc reaches it; a run of go reaches its own run
//! alone; `/tmp/gox` beside it is outside the tree, served as any other
//! path, listed by no run of go and hidden from no walk.

use super::guard_tests::pair;
use super::list_tree_tests::{listed, store};
use super::rooted::within;
use super::tool_tree::tool_served;
use super::tool_tree_tests::{served, two, A, HOLDER, UNROOTED};
use crate::protocol::{OP_LIST, OP_OPEN, OP_RENAME, OP_STAT};
use crate::store::owned::{hidden, tool_tree_of, TOOL_TREES};

const GO: &str = "/tmp/go/00000000000000aa.1";
const GO2: &str = "/tmp/go/00000000000000aa.2";
const RUN_GO: u32 = 40;

/// Whether vfs serves `op` with `rest` from `sender`, rooted at `root`
/// (None for none), as the root gate and then the tool gate ask it.
fn as_rooted(op: u16, rest: &[u8], sender: u32, root: Option<&str>) -> bool {
    let held = root.map_or(true, |r| within(op, rest, r, crate::normalize));
    let payload = [&sender.to_le_bytes()[..], rest].concat();
    held && tool_served(op, &payload, sender, crate::normalize, |_| root.map(String::from))
}

#[test]
fn go_is_a_tool_tree_of_vfs_by_whole_components() {
    assert!(TOOL_TREES.contains(&"/tmp/go"));
    for path in ["/tmp/go", GO, &format!("{GO}/tool/f")] {
        assert_eq!(tool_tree_of(path), Some("/tmp/go"), "{path}");
        assert!(hidden(path), "{path}");
    }
    for path in ["/tmp/gox", "/tmp/gox/a", "/tmp/go.1", "/tmp/g", "/tmp"] {
        assert_eq!(tool_tree_of(path), None, "{path}");
        assert!(!hidden(path), "{path}");
    }
}

#[test]
fn no_unrooted_caller_and_no_run_of_cc_reach_go() {
    let dotted = format!("/tmp/x/../go/{}", &GO[8..]);
    for path in ["/tmp/go", GO, &format!("{GO}/tool/sysroot"), "/tmp//go/./y", &dotted] {
        for op in [OP_OPEN, OP_STAT, OP_LIST] {
            for who in [UNROOTED, HOLDER] {
                assert!(!served(op, &pair(path), who, who), "op {op} on {path} by {who}");
            }
            assert!(!as_rooted(op, &pair(path), RUN_GO, Some("/tmp")), "op {op} from /tmp");
            assert!(!as_rooted(op, &pair(path), RUN_GO, Some(A)), "op {op} from a cc run");
        }
        assert!(!served(OP_RENAME, &two("/tmp/x", path), UNROOTED, UNROOTED), "into {path}");
    }
    assert!(!as_rooted(OP_RENAME, &two("/tmp", "/y"), UNROOTED, None), "/tmp carries go away");
    assert!(served(OP_STAT, &pair("/tmp/gox"), UNROOTED, UNROOTED), "a name that only begins so");
}

#[test]
fn a_run_of_go_reaches_its_own_run_alone() {
    let f = format!("{GO}/w/f");
    assert!(as_rooted(OP_OPEN, &pair(&f), RUN_GO, Some(GO)), "its own run");
    assert!(as_rooted(OP_RENAME, &two(&f, &format!("{GO}/g")), RUN_GO, Some(GO)));
    for path in [GO2, "/tmp/go", "/tmp/gox/f", "/tmp/cc", A] {
        assert!(!as_rooted(OP_OPEN, &pair(path), RUN_GO, Some(GO)), "{path}");
    }
    assert!(!as_rooted(OP_RENAME, &two(&f, GO2), RUN_GO, Some(GO)), "into another run");
}

#[test]
fn a_go_run_beside_gox_lists_no_name_of_gox() {
    let (f, x) = (format!("{GO}/f"), String::from("/tmp/gox/f"));
    let mut s = store(&["/tmp", "/tmp/go", GO, "/tmp/gox"], &[&f, &x]);
    assert!(as_rooted(OP_LIST, &pair(GO), RUN_GO, Some(GO)), "the gate serves the run its root");
    for prefix in [GO.to_string(), format!("{GO}/"), String::from("/tmp/go")] {
        let got = listed(&mut s, &prefix).expect("listed");
        assert!(!got.iter().any(|n| n.starts_with("/tmp/gox")), "{prefix} lists gox: {got:?}");
    }
    assert_eq!(listed(&mut s, "/tmp/gox"), Ok(vec![x]));
    assert!(listed(&mut s, GO).expect("listed").contains(&f));
}
