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

use super::budget_size::names;
use super::types::{File, Store, StoreError, StoreResult};

impl Store {
    /// Create the directory `path`, as mkdir(2): its parent must be a
    /// directory already (NotFound when it is missing, NotDir when it is a
    /// file), so a typo in a parent name is an error and not a new tree.
    pub fn mkdir(&mut self, path: &str, owner: u32) -> StoreResult<()> {
        // A link holds its name as a file does (links.rs).
        if self.find(path).is_some() || self.link_at(path).is_some() {
            return Err(StoreError::Exists);
        }
        self.parent_ready(path)?;
        self.push_dir(path, owner)
    }

    /// Create `path` and every missing directory above it, as mkdir -p:
    /// asked for by name on the wire (MKDIR_PARENTS), never implied. A
    /// directory already there is not an error; a file on the way is NotDir.
    pub fn mkdir_all(&mut self, path: &str, owner: u32) -> StoreResult<()> {
        let mut acc = String::new();
        for comp in path.split('/').filter(|c| !c.is_empty()) {
            acc.push('/');
            acc.push_str(comp);
            match self.find(&acc) {
                Some(i) if self.files[i].is_dir => {}
                Some(_) => return Err(StoreError::NotDir),
                None if self.link_at(&acc).is_some() => return Err(StoreError::Exists),
                None => self.push_dir(&acc, owner)?,
            }
        }
        Ok(())
    }

    /// Whether the directory `path` would go in is there: the root always
    /// is; an entry must be a directory; a name with no entry of its own is
    /// one when something is stored beneath it, as a listing reads it, which
    /// is how a tree an earlier store kept without its directories reads.
    pub(super) fn parent_ready(&self, path: &str) -> StoreResult<()> {
        let parent = match path.rfind('/') {
            Some(0) | None => return Ok(()),
            Some(i) => &path[..i],
        };
        match self.find(parent) {
            Some(i) if self.files[i].is_dir => Ok(()),
            Some(_) => Err(StoreError::NotDir),
            None => {
                let below = |f: &File| {
                    f.name.strip_prefix(parent).is_some_and(|rest| rest.starts_with('/'))
                };
                if self.files.iter().any(below) {
                    Ok(())
                } else {
                    Err(StoreError::NotFound)
                }
            }
        }
    }

    fn push_dir(&mut self, path: &str, owner: u32) -> StoreResult<()> {
        if self.files.len() >= names() || !self.may_name(owner, 1) {
            return Err(StoreError::Full);
        }
        self.add(File::new(String::from(path), Vec::new(), true, owner));
        Ok(())
    }
}
