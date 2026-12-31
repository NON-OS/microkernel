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

use alloc::string::String;
use alloc::vec::Vec;

use super::rename_rule::{decide, Is, Refused, Rename};
use super::rooted::hidden_trees;
use super::types::{Store, StoreError, StoreResult};

impl Store {
    /// Rename `old` to `new` as rename(2) does (rename_rule.rs): a taken new
    /// name is replaced in the same request, so no other client sees it
    /// missing in between. A directory takes its entries with it.
    pub fn rename(&mut self, old: &str, new: &str) -> StoreResult<()> {
        self.rename_among(old, new, hidden_trees())
    }

    /// `rename` with `trees` for the hidden trees, as `make_link_among`.
    pub(crate) fn rename_among<'a>(
        &mut self,
        old: &str,
        new: &str,
        trees: impl Iterator<Item = &'a str> + Clone,
    ) -> StoreResult<()> {
        // A link, alone or in a tree, moves only where it may stand and read.
        if old != new {
            self.links_may_move(old, new, trees)?;
        }
        if self.link_at(old).is_some() {
            return self.rename_link(old, new);
        }
        let new_at = self.find(new);
        // A directory with no entry of its own that only links hold up.
        if new_at.is_none() && self.links.keys().any(|name| super::rename_rule::inside(name, new)) {
            return Err(StoreError::NotEmpty);
        }
        // A link at `new` is replaced as a file is, and only once it may be.
        let new_link = self.link_at(new).is_some();
        let is =
            |at: Option<usize>| at.map(|i| if self.files[i].is_dir { Is::Dir } else { Is::File });
        let new_is = if new_link { Some(Is::File) } else { is(new_at) };
        let new_has_entries = new_at.is_some() && self.has_entries(new);
        match decide(old, new, is(self.find(old)), new_is, new_has_entries) {
            Ok(Rename::Nothing) => Ok(()),
            Ok(Rename::Move) => {
                // Into a directory that is there, as create and mkdir go.
                self.parent_ready(new)?;
                self.move_names(old, new);
                Ok(())
            }
            Ok(Rename::Replace) => {
                // Its handles are closed and its bytes wiped, as unlink does.
                if new_link {
                    self.unlink_link(new);
                } else if let Some(at) = new_at {
                    self.remove_at(at);
                }
                self.move_names(old, new);
                Ok(())
            }
            Err(r) => Err(match r {
                Refused::NotFound => StoreError::NotFound,
                Refused::Inval => StoreError::Inval,
                Refused::IsDir => StoreError::IsDir,
                Refused::NotDir => StoreError::NotDir,
                Refused::NotEmpty => StoreError::NotEmpty,
            }),
        }
    }

    /// True when anything is named below the directory `dir`.
    pub(super) fn has_entries(&self, dir: &str) -> bool {
        let inside = |name: &str| super::rename_rule::inside(name, dir);
        self.files.iter().any(|f| inside(&f.name)) || self.links.keys().any(|name| inside(name))
    }

    /// `old` and everything below it take `new` name. The caller has
    /// checked `new` is free and not below `old`.
    fn move_names(&mut self, old: &str, new: &str) {
        for f in self.files.iter_mut() {
            if f.name == old {
                f.name = String::from(new);
            } else if super::rename_rule::inside(&f.name, old) {
                let mut renamed = String::from(new);
                renamed.push_str(&f.name[old.len()..]);
                f.name = renamed;
            }
        }
        self.reorder();
        let moved: Vec<String> = self
            .links
            .keys()
            .filter(|name| super::rename_rule::inside(name, old))
            .cloned()
            .collect();
        for name in moved {
            if let Some(link) = self.links.remove(&name) {
                self.links.insert([new, &name[old.len()..]].concat(), link);
            }
        }
    }

    /// The rename std asks for, with the replace byte: rename(2) whole, by
    /// the same rule as `rename` (rename_rule.rs). A file moved onto a file
    /// replaces it in one step, so a reader sees the old file or the new one
    /// and never neither; a directory onto a directory with entries is
    /// NotEmpty, a file onto a directory IsDir, a directory onto a file
    /// NotDir, as std::fs::rename callers match them.
    pub fn rename_replacing(&mut self, old: &str, new: &str) -> StoreResult<()> {
        self.rename(old, new)
    }
}
