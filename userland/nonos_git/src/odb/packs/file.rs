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

//! A stored pack or index, read in windows.

extern crate alloc;

use alloc::vec::Vec;

use crate::pack::{PackError, Window};
use crate::storage::Storage;

pub(crate) struct StoredFile<'a, S: Storage> {
    pub storage: &'a S,
    pub path: &'a str,
}

impl<S: Storage> Window for StoredFile<'_, S> {
    fn window(&self, offset: u64, len: usize) -> Result<Vec<u8>, PackError> {
        self.storage.read_at(self.path, offset, len).map_err(|_| PackError::Truncated)
    }
}
