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

//! The stamp of a link: the root its maker was held to, and the reading
//! of "at or below" by whole components that every rooted rule asks.

use alloc::string::String;

/// The root a rooted link records. Only a normalized absolute path is
/// kept, so a byte compare of two stamps, or of a stamp and a path, is a
/// compare of the trees they name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Stamp(String);

impl Stamp {
    /// The stamp of `root`, or None for a root that is not normalized: a
    /// root the store cannot read as a tree holds no link.
    pub fn new(root: &str) -> Option<Stamp> {
        let parts_ok = |rest: &str| rest.split('/').all(|c| !matches!(c, "" | "." | ".."));
        let normal = root == "/" || root.strip_prefix('/').is_some_and(parts_ok);
        (normal && !root.contains('\0')).then(|| Stamp(String::from(root)))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Whether the normalized `path` is `root` or lies below it, by whole
/// components; `/` holds every absolute path (fs_gate rooted.rs `inside`).
pub(super) fn under(root: &str, path: &str) -> bool {
    if root == "/" {
        return path.starts_with('/');
    }
    path.strip_prefix(root).is_some_and(|rest| rest.is_empty() || rest.starts_with('/'))
}

/// Whether the normalized `path` lies strictly below `root`.
pub(super) fn strictly_under(root: &str, path: &str) -> bool {
    path != root && under(root, path)
}
