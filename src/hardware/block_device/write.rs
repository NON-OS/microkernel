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

//! Block device `write`: writes to the disk of the selected backend, the
//! one call that does. A write that touches the tools partition of the
//! kept disk is refused before the driver sees it (tools_write.rs).

use super::kept::tools;
use super::select::selected;
use super::tools_write::touches;
use super::BlockDeviceError;

/*
 * `selected()` runs first: every disk it answers it has kept (select.rs,
 * settle.rs), and `tools()` is the extent of that kept disk. So no write
 * reaches a driver before the extent is known, and the extent asked is
 * always that of the disk written.
 */
pub fn write(lba: u64, data: &[u8]) -> Result<(), BlockDeviceError> {
    let b = selected()?;
    if touches(tools().map(|e| (e.first, e.sectors)), lba, data.len()) {
        return Err(BlockDeviceError::AccessDenied);
    }
    super::gone_said::note((b.disk.write)(b.key, lba, data))
}
