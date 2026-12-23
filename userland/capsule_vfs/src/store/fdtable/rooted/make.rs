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

//! A link made and read under the root of its caller. The root is taken
//! with no default, so no path into the store makes a rooted link as an
//! unrooted one.

use alloc::string::String;

use super::super::caller_root::CallerRoot;
use super::super::links::{at_or_below, Link, MAX_LINKS, MAX_TARGET, OWNER_LINKS};
use super::super::types::{Store, StoreError, StoreResult};
use super::fold::parent_of;
use super::place::may_stand;
use super::{fold_within, hidden_trees, Stamp};

impl Store {
    /// Make a link at `path` naming `target` for `owner`, whose caller has
    /// `root`. EACCES for the kernel acting for itself or a root it cannot
    /// say; EPERM where the link may not stand or for a target that reads
    /// out of the root; EINVAL for a bad target; EEXIST over any entry,
    /// link or name below; ENOENT or ENOTDIR for a parent that is not a
    /// directory.
    pub fn make_link(
        &mut self,
        path: &str,
        target: &str,
        owner: u32,
        root: &CallerRoot,
    ) -> StoreResult<()> {
        self.make_link_among(path, target, owner, root, hidden_trees())
    }

    /// `make_link` with `trees` for the hidden trees, so a test can set a
    /// tree where none stands today; every request passes `hidden_trees`.
    pub fn make_link_among<'a>(
        &mut self,
        path: &str,
        target: &str,
        owner: u32,
        root: &CallerRoot,
        trees: impl Iterator<Item = &'a str> + Clone,
    ) -> StoreResult<()> {
        let stamp = match root {
            CallerRoot::Unrooted => None,
            CallerRoot::Rooted(r) => Some(Stamp::new(r).ok_or(StoreError::AccessDenied)?),
            CallerRoot::Kernel | CallerRoot::Unknown => return Err(StoreError::AccessDenied),
        };
        if !may_stand(stamp.as_ref(), path, trees.clone()) {
            return Err(StoreError::NotPermitted);
        }
        if target.is_empty() || target.len() > MAX_TARGET || target.contains('\0') {
            return Err(StoreError::Inval);
        }
        if let Some(s) = &stamp {
            fold_within(s, parent_of(path), target, trees).ok_or(StoreError::NotPermitted)?;
        }
        let below = |name: &str| name.strip_prefix(path).is_some_and(|r| r.starts_with('/'));
        if self.find(path).is_some()
            || self.links.keys().any(|name| at_or_below(name, path))
            || self.files.iter().any(|f| below(&f.name))
        {
            return Err(StoreError::Exists);
        }
        self.parent_ready(path)?;
        let held = self.links.values().filter(|l| l.owner == owner).count();
        if self.links.len() >= MAX_LINKS || held >= OWNER_LINKS {
            return Err(StoreError::Full);
        }
        let (target, born, ino) =
            (String::from(target), super::super::time::now_ms(), super::super::ino::next());
        self.links.insert(String::from(path), Link { target, owner, stamp, born, ino });
        Ok(())
    }

    /// The target of the link at `path`, for a `caller` with `root`: a
    /// stamped link to a caller held to exactly its stamp, an unstamped one
    /// to its unrooted maker. EINVAL for a file or directory there, as
    /// readlink(2) answers.
    pub fn read_link(&self, path: &str, caller: u32, root: &CallerRoot) -> StoreResult<&str> {
        let Some(link) = self.links.get(path) else {
            return Err(if self.find(path).is_some() {
                StoreError::Inval
            } else {
                StoreError::NotFound
            });
        };
        let usable = match (&link.stamp, root) {
            (None, CallerRoot::Unrooted) => link.owner == caller,
            (Some(stamp), CallerRoot::Rooted(r)) => stamp.as_str() == r,
            (None, CallerRoot::Rooted(_) | CallerRoot::Kernel | CallerRoot::Unknown) => false,
            (Some(_), CallerRoot::Unrooted | CallerRoot::Kernel | CallerRoot::Unknown) => false,
        };
        if usable {
            Ok(link.target.as_str())
        } else {
            Err(StoreError::AccessDenied)
        }
    }
}
