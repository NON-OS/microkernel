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

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use super::budget::copy_of;
use super::budget_size::names;
use super::types::{File, Store, StoreError, StoreResult};

impl Store {
    /*
     * Copy `src` to `dst` inside the store, no size-capped IPC round-trip. A
     * file is duplicated with its data; a directory with `recursive` clones the
     * whole subtree, rewriting each descendant `src/` prefix to `dst/`. The
     * destination must not already exist. Returns the number of entries added.
     */
    pub fn copy(&mut self, src: &str, dst: &str, recursive: bool, owner: u32) -> StoreResult<u32> {
        // A copy of a link would hand its target to the copier as a link of
        // its own (links.rs), so a link, or a tree holding one, is not copied.
        if self.links_at_or_below(src) {
            return Err(StoreError::NotPermitted);
        }
        if self.links_at_or_below(dst) {
            return Err(StoreError::Exists);
        }
        let src_idx = self.find(src).ok_or(StoreError::NotFound)?;
        if self.find(dst).is_some() {
            return Err(StoreError::Exists);
        }
        self.parent_ready(dst)?;
        /*
         * A streamed entry is never brought into memory, and a copy would be
         * exactly that, so it is refused; a directory holding one is too.
         */
        if self.is_streamed(src_idx) {
            return Err(StoreError::Inval);
        }
        if !self.files[src_idx].is_dir {
            if self.files.len() >= names() || !self.may_name(owner, 1) {
                return Err(StoreError::Full);
            }
            let data = copy_of(&self.files[src_idx].data, self.held_except(None))?;
            self.add(File::new(String::from(dst), data, false, owner));
            return Ok(1);
        }
        if recursive {
            let prefix = format!("{src}/");
            if self
                .files
                .iter()
                .any(|f| f.streamed.is_some() && f.name.starts_with(prefix.as_str()))
            {
                return Err(StoreError::Inval);
            }
        }
        let mut additions: Vec<File> = Vec::new();
        let mut held = self.held_except(None);
        additions.push(File::new(String::from(dst), Vec::new(), true, owner));
        if recursive {
            let mut src_prefix = String::from(src);
            src_prefix.push('/');
            for f in &self.files {
                let Some(suffix) = f.name.strip_prefix(src_prefix.as_str()) else { continue };
                let new_name = format!("{dst}/{suffix}");
                if self.find(&new_name).is_some() {
                    return Err(StoreError::Exists);
                }
                let data = copy_of(&f.data, held)?;
                held = held.saturating_add(data.capacity());
                additions.push(File::new(new_name, data, f.is_dir, owner));
            }
        }
        if self.files.len() + additions.len() > names() || !self.may_name(owner, additions.len()) {
            return Err(StoreError::Full);
        }
        let count = additions.len() as u32;
        additions.into_iter().for_each(|f| self.add(f));
        Ok(count)
    }
}
