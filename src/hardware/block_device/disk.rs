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

//! One row of the table of the block layer: the disk of a driver as the layer asks it.
//! A row that stands for many disks (the block wire endpoints and units)
//! tells them apart by the key each `Backend` carries.

use alloc::string::String;
use core::sync::atomic::AtomicU64;

use super::BlockDeviceError;

pub(super) struct Disk {
    /// What the probe log calls it: "NVMe (driver.nvme0)".
    pub shown: fn(u32) -> &'static str,
    /// What the line naming the kept disk calls it.
    pub announced: fn(u32) -> &'static str,
    /// Its size in 512-byte sectors.
    pub capacity: fn(u32) -> Result<u64, BlockDeviceError>,
    pub read: fn(u32, u64, &mut [u8]) -> Result<(), BlockDeviceError>,
    pub write: fn(u32, u64, &[u8]) -> Result<(), BlockDeviceError>,
    pub flush: fn(u32) -> Result<(), BlockDeviceError>,
    /// False for a disk 512-byte sectors cannot address; the row says why.
    pub fits: fn(u32) -> bool,
    /// The hash of the last probe line said for it.
    pub said: fn(u32) -> &'static AtomicU64,
    /// The loader copy of the boot disk goes on answering reads once this
    /// disk is kept: a live stick, which the copy was made from.
    pub copy_answers: bool,
    /// Whether the disk holds another system from the factory, so that only
    /// its own table may place NONOS on it.
    pub by_table: fn() -> bool,
    /// A line of the driver the layer says for it, if it has one.
    pub report: Option<fn() -> Option<String>>,
    /// A read whose data the drive writes to an IOVA the kernel lent the
    /// the domain of the driver, for a disk whose driver can be lent to.
    pub lent: Option<LentRead>,
}

/// How a disk reads to a lent IOVA (docs/kernel/tide-direct-read.md): the
/// driver whose domain is lent to, and the read.
#[derive(Clone, Copy)]
pub struct LentRead {
    /// The pid of the driver, while one is alive.
    pub driver: fn() -> Option<u32>,
    /// `bytes` from 512-byte sector `sector` to `iova`.
    pub read: fn(u64, usize, u64) -> Result<(), BlockDeviceError>,
    /// The logical block of the drive in bytes: a lent read covers whole ones.
    pub block: fn() -> Result<u32, BlockDeviceError>,
}
