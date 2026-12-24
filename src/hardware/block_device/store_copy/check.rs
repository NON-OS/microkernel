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

//! What the copy gives the boot disk verdict (boot_keep.rs), and whether
//! the copy answers once a verdict is in: it is set aside for a kept disk
//! the loader did not read it from. Until a disk is kept it answers, but
//! not when the loader named its disk and read the copy from another: the
//! boot disk may carry another store, and a read the copy answered could
//! not be asked of it again.

use alloc::vec::Vec;

use super::span::{SECTOR, STORE_BASE_LBA};
use super::{copy, LOCK};
use crate::hardware::block_device::kept::verdict;
use crate::hardware::block_device::verdict::set_aside_of;
use crate::hardware::block_device::BlockDeviceError;

/// The first sector of the store, as vfs numbers it.
pub(in crate::hardware::block_device) const BASE_LBA: u64 = STORE_BASE_LBA;

/// The first `sectors` sectors of the copy, or all it holds when fewer;
/// empty with no copy. DeviceFailure when no room could be had for it.
pub(in crate::hardware::block_device) fn head_copy(
    sectors: usize,
) -> Result<Vec<u8>, BlockDeviceError> {
    let Some(c) = copy() else { return Ok(Vec::new()) };
    let len = c.len.min(sectors.saturating_mul(SECTOR));
    let mut head = Vec::new();
    head.try_reserve_exact(len).map_err(|_| BlockDeviceError::DeviceFailure)?;
    let _held = LOCK.lock();
    // SAFETY: `copy` checked both ends of the loader copy against the
    // directmap, the kernel never frees it, `len` is within it, and every
    // access to it holds LOCK.
    head.extend_from_slice(unsafe { core::slice::from_raw_parts(c.at as *const u8, len) });
    Ok(head)
}

/// Whether the copy is set aside.
pub(super) fn set_aside() -> bool {
    use crate::hardware::block_device::booted::{partition, store_from_boot_disk};
    set_aside_of(verdict(), partition().is_some(), store_from_boot_disk())
}
