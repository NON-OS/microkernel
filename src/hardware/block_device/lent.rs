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
//! The read of the kept disk to a lent IOVA (docs/kernel/tide-direct-read.md).
//! Only a disk whose driver can be lent to answers; any other, or none
//! kept, says so, and the caller reads the copying way.

use super::disk::LentRead;
use super::select::selected;
use super::BlockDeviceError;

/// The kept disk lent read, and the pid of the driver it lends to; None
/// when the driver of the disk reads only into its own buffers.
pub fn lent_reader() -> Result<Option<(LentRead, u32)>, BlockDeviceError> {
    let Some(lent) = selected()?.disk.lent else {
        return Ok(None);
    };
    let driver = (lent.driver)().ok_or(BlockDeviceError::Dead)?;
    Ok(Some((lent, driver)))
}
