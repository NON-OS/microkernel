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

//! The signed peer list of a tool program
//! (src/security/local_build/tool_peers.rs): for a tool namespace only a
//! signed `vfs_pool` alone passes, whatever `listless_admitted` answers, and
//! `peers` of the verified spawn asks `decide` before anything else. The
//! same rule over every short list is proved by Kani
//! (security/local_build_tools/harness.rs).

use super::{at, body};
use crate::security::local_build_tools::tool_peers::{decide, Peers};
use crate::security::local_build_tools::tool_trees::TOOL_TREES;

const GATE: &str =
    include_str!("../../../../../src/kernel_core/process_spawn/capsule_spawn/runner/peers_gate.rs");
const PEERS: &str = include_str!("../../../../../src/services/registry/peers.rs");

#[test]
fn a_tool_namespace_passes_with_vfs_pool_alone() {
    let refused: [Option<&[&str]>; 6] = [
        None,
        Some(&[]),
        Some(&["vfs_pool", "installer"]),
        Some(&["installer", "vfs_pool"]),
        Some(&["installer"]),
        Some(&["vfs_pool", "vfs_pool"]),
    ];
    for tree in TOOL_TREES {
        for listless in [false, true] {
            let ok: &[&str] = &["vfs_pool"];
            assert_eq!(decide(Some(tree), Some(ok), listless), Peers::Signed(ok));
            for list in refused {
                assert_eq!(decide(Some(tree), list, listless), Peers::Tool, "{list:?}");
            }
        }
    }
}

#[test]
fn a_namespace_with_no_tree_is_decided_as_before() {
    let two: &[&str] = &["vfs_pool", "installer"];
    for listless in [false, true] {
        assert_eq!(decide(None, Some(two), listless), Peers::Signed(two));
    }
    assert_eq!(decide::<&str>(None, None, true), Peers::Open);
    assert_eq!(decide::<&str>(None, None, false), Peers::Unlisted);
}

#[test]
fn the_local_list_is_that_of_the_kernel() {
    assert!(PEERS.contains("pub(crate) const LOCAL_PEERS: &[&str] = &[\"vfs_pool\"];"));
    assert_eq!(crate::services::registry::peers::LOCAL_PEERS, ["vfs_pool"]);
}

#[test]
fn the_gate_asks_decide_first_and_nothing_else() {
    let peers = body(GATE, "pub(super) fn peers(");
    let open = at(peers, "{\n") + 2;
    assert!(
        peers[open..].trim_start().starts_with("let decision = decide("),
        "decide is not the first statement of peers"
    );
    assert!(!peers[..at(peers, "match decision")].contains("return"), "a return before decide");
    assert_eq!(peers.matches("ipc_peers").count(), 1, "a second test of the signed list");
    assert_eq!(peers.matches("listless_admitted").count(), 1, "a second listless test");
    assert!(
        peers.contains("Peers::Tool => {\n            let line =\n                alloc::format!(\"[CAP-DENY] tool peers")
    );
}
