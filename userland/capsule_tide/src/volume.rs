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
//! Model files on the data volume, by the names the model set gives them,
//! read a part at an offset, at most 4 MiB a call.

pub use crate::text::volume_name as name;
use alloc::vec::Vec;
use nonos_libc::{mk_data_read, mk_data_stat};
use tide_engine::tide::{IoError, PartRead};

/// The most one read returns.
const MOST: usize = 4 << 20;

pub struct Volume {
    pub names: Vec<Vec<u8>>,
}

/// The length of the file, if the volume holds it.
pub fn size(name: &[u8]) -> Option<u64> {
    u64::try_from(mk_data_stat(name)).ok()
}

impl PartRead for Volume {
    fn read(&mut self, part: usize, offset: u64, out: &mut [u8]) -> Result<usize, IoError> {
        let name = self.names.get(part).ok_or(IoError::Range)?;
        let n = out.len().min(MOST);
        usize::try_from(mk_data_read(name, offset, &mut out[..n])).map_err(|_| IoError::Device)
    }
}
