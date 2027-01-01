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
//! kept disk (tools_write.rs), or leaves the store, plan and data partitions
//! its table names (write_window.rs), is refused before the driver sees it.

use super::gpt::Extent;
use super::kept::{booted_from, places, tools};
use super::select::selected;
use super::tools_write::touches;
use super::write_window::allows;
use super::BlockDeviceError;

/*
 * `selected()` runs first: every disk it answers it has kept (select.rs,
 * settle.rs), and `tools()` and `places()` are the extents of that kept
 * disk. So no write reaches a driver before the extents are known, and the
 * extents asked are always those of the disk written. They are the ones read
 * when the disk was kept: a table changed later moves nothing.
 */
pub fn write(lba: u64, data: &[u8]) -> Result<(), BlockDeviceError> {
    let b = selected()?;
    if touches(tools().map(|e| (e.first, e.sectors)), lba, data.len()) {
        return Err(BlockDeviceError::AccessDenied);
    }
    // Another system lives on such a disk: it is only read until the loader
    // names the partition this boot came from as one of its own.
    if (b.disk.by_table)() && !booted_from() {
        return Err(BlockDeviceError::ReadOnly);
    }
    let part = |e: Extent| (e.first, e.sectors);
    let p = places().ok_or(BlockDeviceError::Dead)?;
    if !allows(part(p.store), part(p.plan), p.data.map(part), lba, data.len()) {
        return Err(BlockDeviceError::AccessDenied);
    }
    super::gone_said::note((b.disk.write)(b.key, lba, data))
}
