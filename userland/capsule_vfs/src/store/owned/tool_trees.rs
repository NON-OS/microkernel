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

//! The tool trees: where the runs of a tool program live (ADR 0006, the
//! root page). A tree has no owner. The request gate (server/fs_gate/
//! tool_tree.rs) admits a path in one only for a caller the kernel roots
//! inside that tree, and only inside that root; every other caller is told
//! the path does not exist, and no walk that starts outside a tree shows it
//! (lookup.rs). The kernel holds the same list
//! (src/security/local_build/tool_trees.rs), on every build, as this one is.

/// Every tool tree, as the kernel `TOOL_TREES` names them.
pub const TOOL_TREES: [&str; 3] = ["/tmp/cc", "/tmp/rustc", "/tmp/go"];

/// The bundle of each tree of `TOOL_TREES`, in its order, as the kernel
/// `ToolTree` field names it: none until a start table row needs a tree.
pub const TREE_BUNDLES: [Option<&str>; 3] = [None, None, None];

/// Each tree of `TOOL_TREES` beside its bundle, in its order: what the
/// rules of a start read (`fs_gate` `own_toolchain.rs` and `starter_work.rs`,
/// and the reap of work roots).
pub const TREES: [(&str, Option<&str>); TOOL_TREES.len()] = {
    let mut out = [("", None); TOOL_TREES.len()];
    let mut i = 0;
    while i < TOOL_TREES.len() {
        out[i] = (TOOL_TREES[i], TREE_BUNDLES[i]);
        i += 1;
    }
    out
};

/// Where the tree of each start table row lives, `/tmp/tc/<program>`.
pub const START_TREES: &str = "/tmp/tc";

// A tree with a bundle is a start tree, one component below `START_TREES`,
// so the rooted rule that gives a bundle (ADR 0024, the table page) never
// widens a tree of a tool built into the image.
const _: () = {
    let mut i = 0;
    while i < TOOL_TREES.len() {
        assert!(TREE_BUNDLES[i].is_none() || below(TOOL_TREES[i].as_bytes()));
        i += 1;
    }
};

const fn below(tree: &[u8]) -> bool {
    let root = START_TREES.as_bytes();
    if tree.len() <= root.len() + 1 || tree[root.len()] != b'/' {
        return false;
    }
    let mut i = 0;
    while i < tree.len() {
        if (i < root.len() && tree[i] != root[i]) || (i > root.len() && tree[i] == b'/') {
            return false;
        }
        i += 1;
    }
    true
}

/// The tool tree the normalized `path` is in, if any, by whole components:
/// `/tmp/cc` holds `/tmp/cc/a`, not `/tmp/ccx`.
pub fn tool_tree_of(path: &str) -> Option<&'static str> {
    TOOL_TREES.iter().copied().find(|t| match path.strip_prefix(t) {
        Some(rest) => rest.is_empty() || rest.starts_with('/'),
        None => false,
    })
}

/// Whether the normalized `path` holds a tool tree below it, as `/` and
/// `/tmp` do: what a copy, removal or rename of it would carry.
pub fn holds_tool_tree(path: &str) -> bool {
    TOOL_TREES.iter().any(|t| match t.strip_prefix(path) {
        Some(rest) => path.ends_with('/') || rest.starts_with('/'),
        None => false,
    })
}
