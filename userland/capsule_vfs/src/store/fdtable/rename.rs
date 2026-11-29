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

use super::types::{Store, StoreError, StoreResult};

impl Store {
    pub fn rename(&mut self, old: &str, new: &str) -> StoreResult<()> {
        let idx = self.find(old).ok_or(StoreError::NotFound)?;
        if self.find(new).is_some() {
            return Err(StoreError::Exists);
        }
        if self.files[idx].is_dir {
            let from = {
                let mut s = String::from(old);
                s.push('/');
                s
            };
            let to = {
                let mut s = String::from(new);
                s.push('/');
                s
            };
            for f in self.files.iter_mut() {
                if let Some(rest) = f.name.strip_prefix(from.as_str()) {
                    let mut renamed = to.clone();
                    renamed.push_str(rest);
                    f.name = renamed;
                }
            }
        }
        self.files[idx].name = String::from(new);
        Ok(())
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
