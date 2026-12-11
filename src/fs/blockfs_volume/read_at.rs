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

//! Volume `read_at`: reads a byte range of a file from `offset` through the
//! shared `READS` cache, for files of any size.

use super::error::VolumeError;
use super::state::{READS, VOLUME};
use crate::fs::blockfs;

/// Read `out.len()` bytes of the file at `path` from `offset`, or fewer at its
/// end. Any file, whatever its size, is read this way in pieces; the pieces
/// of one file read in turn share their pointer path and read-ahead run.
pub fn read_at(path: &[u8], offset: u64, out: &mut [u8]) -> Result<usize, VolumeError> {
    let guard = VOLUME.read();
    let state = guard.as_ref().ok_or(VolumeError::NotMounted)?;
    let lba = blockfs::resolve(&state.key, &state.mount, path).map_err(VolumeError::BlockFs)?;
    let node = blockfs::read_node(&state.key, lba).map_err(VolumeError::BlockFs)?;
    READS.read_at(&state.key, &state.mount, lba, &node, offset, out).map_err(VolumeError::BlockFs)
}
