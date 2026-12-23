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

//! Symbolic links. They live apart from `files`, so no code that walks the
//! files can take one for a file. A link may stand only below /tmp and
//! outside the tool trees, where no owned, guarded or read-only tree lies,
//! so none stands above a tree a gate protects; and only the process that
//! made it may read it. Links are never persisted.

use alloc::string::String;

use super::types::{Store, StoreError, StoreResult};
use crate::store::owned::tool_tree_of;

/// The most links the store holds at once, and one process of them.
const MAX_LINKS: usize = 1024;
const OWNER_LINKS: usize = 128;
/// The longest target, as the longest path a request names.
const MAX_TARGET: usize = 255;

pub(super) struct Link {
    pub(super) name: String,
    pub(super) target: String,
    pub(super) owner: u32,
    /// When it was made, in unix milliseconds, and its inode number.
    pub(super) born: u64,
    pub(super) ino: u64,
}

/// Whether a link may stand at the normalized `path`: strictly below /tmp
/// and outside the tool trees. Each tool tree is a child of /tmp, so no such
/// path holds one either.
pub fn link_place(path: &str) -> bool {
    path.strip_prefix("/tmp/").is_some_and(|rest| !rest.is_empty()) && tool_tree_of(path).is_none()
}

/// Whether `name` is `dir` or lies below it, by whole components.
pub(super) fn at_or_below(name: &str, dir: &str) -> bool {
    name.strip_prefix(dir).is_some_and(|rest| rest.is_empty() || rest.starts_with('/'))
}

impl Store {
    /// The link at `path`, if one stands there.
    pub fn link_at(&self, path: &str) -> Option<(&str, u32)> {
        let link = self.links.iter().find(|l| l.name == path)?;
        Some((link.target.as_str(), link.owner))
    }

    /// The target length, birth time and inode number of the link at
    /// `path`, as lstat(2) shows them.
    pub fn link_stat(&self, path: &str) -> Option<(u64, u64, u64)> {
        let l = self.links.iter().find(|l| l.name == path)?;
        Some((l.target.len() as u64, l.born, l.ino))
    }

    /// Whether a link at or below `dir` was made by another process than
    /// `caller`: what only its maker may move or remove.
    pub fn foreign_links(&self, dir: &str, caller: u32) -> bool {
        self.links.iter().any(|l| l.owner != caller && at_or_below(&l.name, dir))
    }

    /// Whether `name`, or any directory above it, is a link: where no file
    /// may be put.
    pub fn link_on_way(&self, name: &str) -> bool {
        let above = name.match_indices('/').skip(1).map(|(at, _)| &name[..at]);
        self.link_at(name).is_some() || above.into_iter().any(|dir| self.link_at(dir).is_some())
    }

    /// Whether a link stands at or below the directory `dir`.
    pub fn links_at_or_below(&self, dir: &str) -> bool {
        self.links.iter().any(|l| at_or_below(&l.name, dir))
    }

    /// Make a link at `path` naming `target` for `owner`. EPERM outside
    /// `link_place`; EEXIST over any entry, link or name below; ENOENT or
    /// ENOTDIR for a parent that is not a directory.
    pub fn make_link(&mut self, path: &str, target: &str, owner: u32) -> StoreResult<()> {
        if !link_place(path) {
            return Err(StoreError::NotPermitted);
        }
        if target.is_empty() || target.len() > MAX_TARGET || target.contains('\0') {
            return Err(StoreError::Inval);
        }
        let below = |name: &str| name.strip_prefix(path).is_some_and(|r| r.starts_with('/'));
        if self.find(path).is_some()
            || self.links.iter().any(|l| at_or_below(&l.name, path))
            || self.files.iter().any(|f| below(&f.name))
        {
            return Err(StoreError::Exists);
        }
        self.parent_ready(path)?;
        let held = self.links.iter().filter(|l| l.owner == owner).count();
        if self.links.len() >= MAX_LINKS || held >= OWNER_LINKS {
            return Err(StoreError::Full);
        }
        let (name, target) = (String::from(path), String::from(target));
        let (born, ino) = (super::time::now_ms(), super::ino::next());
        self.links.push(Link { name, target, owner, born, ino });
        Ok(())
    }

    /// The target of the link at `path`, for `caller` alone. EINVAL for a
    /// file or directory there, as readlink(2) answers.
    pub fn read_link(&self, path: &str, caller: u32) -> StoreResult<&str> {
        match self.link_at(path) {
            Some((target, owner)) if owner == caller => Ok(target),
            Some(_) => Err(StoreError::AccessDenied),
            None if self.find(path).is_some() => Err(StoreError::Inval),
            None => Err(StoreError::NotFound),
        }
    }
}
