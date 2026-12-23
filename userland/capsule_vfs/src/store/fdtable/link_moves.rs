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

//! Where a link goes: renamed (rename.rs sends a link here), staying where
//! links may stand (links.rs) and taking the place of a file or a link; or
//! taken out, alone, with its tree, or when its maker has ended.

use alloc::string::String;

use super::links::{at_or_below, link_place};
use super::types::{Store, StoreError, StoreResult};

impl Store {
    /// The link at `old` takes `new`, over a file or link there, as rename(2).
    pub(super) fn rename_link(&mut self, old: &str, new: &str) -> StoreResult<()> {
        if old == new {
            return Ok(());
        }
        if !link_place(new) {
            return Err(StoreError::NotPermitted);
        }
        if self.has_entries(new) || self.find(new).is_some_and(|i| self.files[i].is_dir) {
            return Err(StoreError::IsDir);
        }
        self.parent_ready(new)?;
        if let Some(at) = self.find(new) {
            self.remove_at(at);
        }
        self.unlink_link(new);
        if let Some(link) = self.links.remove(old) {
            self.links.insert(String::from(new), link);
        }
        Ok(())
    }

    /// Take the link at `path` out; whether one stood there.
    pub fn unlink_link(&mut self, path: &str) -> bool {
        self.links.remove(path).is_some()
    }

    /// Take out every link at or below `dir`, as removing the tree does.
    pub(super) fn drop_links_under(&mut self, dir: &str) {
        self.links.retain(|name, _| !at_or_below(name, dir));
    }

    /// Take out every link whose owner `alive` says has ended.
    pub fn drop_links_of_ended(&mut self, alive: impl Fn(u32) -> bool) -> usize {
        let before = self.links.len();
        self.links.retain(|_, l| alive(l.owner));
        before - self.links.len()
    }
}
