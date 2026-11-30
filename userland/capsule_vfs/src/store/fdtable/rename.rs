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

use super::rename_rule::{decide, Is, Refused, Rename};
use super::types::{Store, StoreError, StoreResult};

impl Store {
    /// Rename `old` to `new` as rename(2) does (rename_rule.rs): a taken new
    /// name is replaced in the same request, so no other client sees it
    /// missing in between. A directory takes its entries with it.
    pub fn rename(&mut self, old: &str, new: &str) -> StoreResult<()> {
        let is = |at: Option<usize>| at.map(|i| if self.files[i].is_dir { Is::Dir } else { Is::File });
        let new_at = self.find(new);
        let new_has_entries = new_at.is_some() && self.has_entries(new);
        match decide(old, new, is(self.find(old)), is(new_at), new_has_entries) {
            Ok(Rename::Nothing) => Ok(()),
            Ok(Rename::Move) => {
                self.move_names(old, new);
                Ok(())
            }
            Ok(Rename::Replace) => {
                // Its handles are closed and its bytes wiped, as unlink does.
                if let Some(at) = new_at {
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
    fn has_entries(&self, dir: &str) -> bool {
        self.files.iter().any(|f| super::rename_rule::inside(&f.name, dir))
    }

    /// `old` and everything below it take `new`'s name. The caller has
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
    }

    /// Rename as POSIX does: a file moved onto an existing file replaces it,
    /// in one step, so a reader sees the old file or the new one and never
    /// neither. That is how a program swaps in a new version of a file it
    /// wrote beside it. A directory on either side is refused as `Exists`,
    /// as the plain rename refuses it, and so is anything else `rename` would.
    pub fn rename_replacing(&mut self, old: &str, new: &str) -> StoreResult<()> {
        let from = self.find(old).ok_or(StoreError::NotFound)?;
        if old == new {
            return Ok(());
        }
        if let Some(to) = self.find(new) {
            if self.files[from].is_dir || self.files[to].is_dir {
                return Err(StoreError::Exists);
            }
            self.remove_at(to);
        }
        self.rename(old, new)
    }

    /// Rename as POSIX does: a file moved onto an existing file replaces it,
    /// in one step, so a reader sees the old file or the new one and never
    /// neither. That is how a program swaps in a new version of a file it
    /// wrote beside it. A directory on either side is refused as `Exists`,
    /// as the plain rename refuses it, and so is anything else `rename` would.
    pub fn rename_replacing(&mut self, old: &str, new: &str) -> StoreResult<()> {
        let from = self.find(old).ok_or(StoreError::NotFound)?;
        if old == new {
            return Ok(());
        }
        if let Some(to) = self.find(new) {
            if self.files[from].is_dir || self.files[to].is_dir {
                return Err(StoreError::Exists);
            }
            self.remove_at(to);
        }
        self.rename(old, new)
    }
}
