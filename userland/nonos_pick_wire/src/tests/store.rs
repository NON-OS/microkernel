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

//! Files' folders on the host: a map of path to bytes.

use std::collections::BTreeMap;

use crate::{Store, StoreFailed};

#[derive(Default)]
pub struct Folders {
    pub files: BTreeMap<String, Vec<u8>>,
    pub fail_append: bool,
    /// What a power off keeps, by path.
    pub kept: BTreeMap<String, Vec<u8>>,
    /// The status a keep is refused with, as a full disk or a live stick.
    pub keep_refused: Option<u8>,
}

impl Store for Folders {
    fn read(&mut self, path: &str, offset: u64, max: usize) -> Result<Vec<u8>, StoreFailed> {
        let f = self.files.get(path).ok_or(StoreFailed)?;
        let at = (offset as usize).min(f.len());
        Ok(f[at..(at + max).min(f.len())].to_vec())
    }
    fn exists(&mut self, path: &str) -> bool {
        self.files.contains_key(path)
    }
    fn create(&mut self, path: &str) -> Result<(), StoreFailed> {
        match self.files.contains_key(path) {
            true => Err(StoreFailed),
            false => {
                self.files.insert(path.into(), Vec::new());
                Ok(())
            }
        }
    }
    fn append(&mut self, path: &str, data: &[u8]) -> Result<(), StoreFailed> {
        if self.fail_append {
            return Err(StoreFailed);
        }
        self.files.get_mut(path).ok_or(StoreFailed)?.extend_from_slice(data);
        Ok(())
    }
    fn remove(&mut self, path: &str) {
        self.files.remove(path);
    }
    fn finish(&mut self, part: &str, path: &str) -> Result<(), StoreFailed> {
        let b = self.files.remove(part).ok_or(StoreFailed)?;
        self.files.insert(path.into(), b);
        Ok(())
    }
    fn keep(&mut self, path: &str) -> Result<(), u8> {
        if let Some(status) = self.keep_refused {
            return Err(status);
        }
        let b = self.files.get(path).ok_or(crate::E_IO)?.clone();
        self.kept.insert(path.into(), b);
        Ok(())
    }
}
