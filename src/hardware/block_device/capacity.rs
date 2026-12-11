// NØNOS Operating System
// Copyright (C) 2026 NØNOS Contributors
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

//! Block device `capacity`: the kept disk sector count, or the loader
//! boot disk copy size until a disk is kept; `capacity_on` asks one backend.

use super::backend::Backend;
use super::select::selected;
use super::BlockDeviceError;

/// The size of the kept disk; until one is kept, the size of the boot disk the
/// loader copied ranges of, as `read` answers from that copy.
pub fn capacity() -> Result<u64, BlockDeviceError> {
    if super::kept::chosen().is_none() {
        if let Some(sectors) = super::mirror::capacity() {
            return Ok(sectors);
        }
    }
    capacity_on(selected()?)
}

/// The size of one named the disk of backend, for the probe that picks the backend.
pub(super) fn capacity_on(b: Backend) -> Result<u64, BlockDeviceError> {
    (b.disk.capacity)(b.key)
}
