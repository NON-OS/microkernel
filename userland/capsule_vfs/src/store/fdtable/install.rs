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

use super::budget::{copy_of, grow};
use super::budget_size::names;
use super::types::{File, Store, StoreError, StoreResult, MAX_FILE_BYTES};

/// The bytes of an install not yet whole: readers see the file as it was
/// until the last chunk swaps these in.
pub(super) struct Staged {
    path: String,
    owner: u32,
    data: Vec<u8>,
}

impl Store {
    /*
     * Place one chunk of an artifact at `path`. Offset zero starts the file
     * over; a later chunk must start exactly where the previous one ended, so
     * a dropped or reordered chunk fails instead of stitching a corrupt image.
     * The chunks are held apart from the file, which keeps its old bytes until
     * the `last` chunk lands whole, so an install that stops part way leaves
     * the old file. Directories are never overwritten and no fd is involved,
     * so this cannot be reached by a caller holding only a descriptor.
     */
    pub fn install_chunk(
        &mut self,
        path: &str,
        offset: usize,
        bytes: &[u8],
        owner: u32,
        last: bool,
    ) -> StoreResult<()> {
        if offset.saturating_add(bytes.len()) > MAX_FILE_BYTES {
            return Err(StoreError::Full);
        }
        if let Some(idx) = self.find(path) {
            if self.files[idx].is_dir {
                return Err(StoreError::IsDir);
            }
        }
        if offset == 0 {
            self.staged.retain(|s| s.path != path);
            let data = copy_of(bytes, self.held_except(None).saturating_add(self.staged_held()))?;
            self.staged.push(Staged { path: String::from(path), owner, data });
        } else {
            let at = self.staged.iter().position(|s| s.path == path && s.owner == owner);
            let at = at.ok_or(StoreError::NotFound)?;
            if self.staged[at].data.len() != offset {
                return Err(StoreError::Inval);
            }
            let others = self.held_except(None).saturating_add(self.staged_held_except(at));
            let data = &mut self.staged[at].data;
            grow(data, offset.saturating_add(bytes.len()), others)?;
            data.extend_from_slice(bytes);
        }
        if last {
            return self.swap_in(path);
        }
        Ok(())
    }

    /*
     * Every refusal comes before the old file goes: a new name must fit the
     * file count and the owner's names, and a replaced one frees its own.
     */
    fn swap_in(&mut self, path: &str) -> StoreResult<()> {
        let at = self.staged.iter().position(|s| s.path == path).ok_or(StoreError::NotFound)?;
        let owner = self.staged[at].owner;
        let old = self.find(path);
        let new_name = old.is_none_or(|i| self.files[i].owner != owner);
        let room = old.is_some() || self.files.len() < names();
        if !room || (new_name && !self.may_name(owner, 1)) {
            self.staged.remove(at);
            return Err(StoreError::Full);
        }
        let staged = self.staged.remove(at);
        if old.is_some() {
            self.unlink(path)?;
        }
        self.add(File::new(staged.path, staged.data, false, owner));
        Ok(())
    }

    /// Bytes the client installs not yet whole hold, as held_except counts
    /// files: the kernel's own (owner 0) left out.
    fn staged_held(&self) -> usize {
        self.staged_held_except(usize::MAX)
    }

    fn staged_held_except(&self, except: usize) -> usize {
        let counted = self.staged.iter().enumerate().filter(|(i, s)| *i != except && s.owner != 0);
        counted.fold(0usize, |sum, (_, s)| sum.saturating_add(s.data.capacity()))
    }
}
