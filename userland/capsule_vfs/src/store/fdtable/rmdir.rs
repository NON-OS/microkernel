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

use super::types::{Store, StoreError, StoreResult};

impl Store {
    // Remove a directory. Without `recursive` an empty directory is removed and
    // a non-empty one returns NotEmpty; with `recursive` the directory and its
    // whole subtree go at once. A file is no directory: NotDir, and it stays,
    // as rmdir(2) answers ENOTDIR. Open fds pointing at removed files are
    // closed, and the survivors are reindexed to track the compacted file list.
    pub fn rmdir(&mut self, path: &str, recursive: bool) -> StoreResult<()> {
        if self.link_at(path).is_some() {
            return Err(StoreError::NotDir);
        }
        let at = self.find(path).ok_or(StoreError::NotFound)?;
        if !self.files[at].is_dir {
            return Err(StoreError::NotDir);
        }
        if self.has_below(path) && !recursive {
            return Err(StoreError::NotEmpty);
        }
        self.drop_tree(path);
        Ok(())
    }

    /// Remove the directory `path` and all below it, as `rmdir` with
    /// `recursive`, when it has an entry of its own or only names below it
    /// (an implicit directory, as parent_ready reads one); NotFound when it
    /// has neither. The reclaim of an ended tool run (mkdir.rs) asks it.
    pub fn rmdir_run(&mut self, path: &str) -> StoreResult<()> {
        if self.find(path).is_none() && !self.has_below(path) {
            return Err(StoreError::NotFound);
        }
        self.drop_tree(path);
        Ok(())
    }

    fn has_below(&self, path: &str) -> bool {
        let below = |name: &str| name.strip_prefix(path).is_some_and(|r| r.starts_with('/'));
        self.files.iter().any(|f| below(&f.name)) || self.links.keys().any(|name| below(name))
    }

    fn drop_tree(&mut self, path: &str) {
        self.drop_links_under(path);
        let mut prefix = String::from(path);
        prefix.push('/');
        let remove: Vec<bool> = self
            .files
            .iter()
            .map(|f| f.name == path || f.name.starts_with(prefix.as_str()))
            .collect();
        for slot in self.fds.iter_mut() {
            if let Some(fd) = slot.as_mut() {
                if remove[fd.file_idx] {
                    *slot = None;
                } else {
                    fd.file_idx -= remove[..fd.file_idx].iter().filter(|&&r| r).count();
                }
            }
        }
        for (i, file) in self.files.iter_mut().enumerate() {
            if remove[i] {
                super::zeroize::zeroize(&mut file.data);
            }
        }
        let mut i = 0usize;
        self.files.retain(|_| {
            let keep = !remove[i];
            i += 1;
            keep
        });
        self.reorder();
    }
}
