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

//! Where a local build may reach: whole paths, held below roots (rules.rs).

extern crate alloc;

use alloc::string::String;
use alloc::vec::Vec;

/// `path` as an absolute path with no empty, `.` or `..` component, or None
/// when it is not absolute or a `..` would climb above `/`. The gate and the
/// handler see the same path: this is the only normalization a rooted
/// request gets.
pub fn normalize(path: &str) -> Option<String> {
    if !path.starts_with('/') {
        return None;
    }
    let mut parts: Vec<&str> = Vec::new();
    for part in path.split('/') {
        match part {
            "" | "." => {}
            ".." => {
                parts.pop()?;
            }
            name => parts.push(name),
        }
    }
    let mut out = String::with_capacity(path.len());
    for part in &parts {
        out.push('/');
        out.push_str(part);
    }
    if out.is_empty() {
        out.push('/');
    }
    Some(out)
}

/// Whether the normalized `path` lies at or below the normalized `root`,
/// component by component: `/ws/a` holds `/ws/a/b`, not `/ws/ab`.
pub fn inside_root(root: &str, path: &str) -> bool {
    if root == "/" {
        return path.starts_with('/');
    }
    match path.strip_prefix(root) {
        Some(rest) => rest.is_empty() || rest.starts_with('/'),
        None => false,
    }
}

/// The root a child gets when its parent, rooted at `parent` (None for the
/// whole store), asks for `asked`: `asked` normalized, when it lies inside
/// the root of the parent, and never wider. An asked root inside one of
/// `tool_trees` is refused to a parent not rooted inside that same tree, so
/// only a tool or a child of its run is rooted there (ADR 0006, the root
/// page, rule 3).
pub fn narrow_root<'t>(
    parent: Option<&str>,
    asked: &str,
    tool_trees: impl IntoIterator<Item = &'t str>,
) -> Option<String> {
    let asked = normalize(asked)?;
    for tree in tool_trees {
        if inside_root(tree, &asked) && !parent.is_some_and(|root| inside_root(tree, root)) {
            return None;
        }
    }
    match parent {
        None => Some(asked),
        Some(root) if inside_root(root, &asked) => Some(asked),
        Some(_) => None,
    }
}
