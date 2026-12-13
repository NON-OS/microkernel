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

//! Which owned tree a path is in, holds or is hidden by.

use super::super::guarded::guarded;
use super::{tool_tree_of, Tree, OWNED};

/// The tree the normalized `path` is in, if any.
pub fn tree_of(path: &str) -> Option<&'static Tree> {
    OWNED.iter().find(|t| match path.strip_prefix(t.path) {
        Some(rest) => rest.is_empty() || rest.starts_with('/'),
        None => false,
    })
}

/// Whether the normalized `path` holds an owned tree below it, as `/`,
/// `/data` and `/run` do: what a copy, removal or rename of it would carry.
pub fn holds_owned(path: &str) -> bool {
    OWNED.iter().any(|t| match t.path.strip_prefix(path) {
        Some(rest) => path.ends_with('/') || rest.starts_with('/'),
        None => false,
    })
}

/// Whether the normalized `path` is in a tree a walk leaves out unless it
/// starts inside that tree: a guarded tree (guarded.rs), an owned one or a
/// tool tree (tool_trees.rs).
pub fn hidden(path: &str) -> bool {
    guarded(path) || tree_of(path).is_some() || tool_tree_of(path).is_some()
}
