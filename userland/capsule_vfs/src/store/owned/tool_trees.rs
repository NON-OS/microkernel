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
