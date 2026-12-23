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

//! Loader-data pages the kernel reads after the hand-off.

use uefi::table::boot::{AllocateType, BootServices, MemoryType};

use super::readable::{kernel_reads, LAST_READABLE};

/// Where to ask the firmware for memory the kernel will read.
pub const KERNEL_READS: AllocateType = AllocateType::MaxAddress(LAST_READABLE);

/// A copy of `size` bytes at `base` where the kernel reads it, or `base` when
/// it does already; None when there is no memory for the copy.
///
/// # Safety
/// `size` bytes at `base` are readable while boot services run.
pub unsafe fn where_kernel_reads(bs: &BootServices, base: u64, size: u64) -> Option<u64> {
    if kernel_reads(base, size) {
        return Some(base);
    }
    let len = usize::try_from(size).ok()?;
    let to = bs.allocate_pages(KERNEL_READS, MemoryType::LOADER_DATA, len.div_ceil(4096)).ok()?;
    // SAFETY: the contract of this fn for the source; the pages are fresh and
    // hold at least `len` bytes, so the two do not overlap.
    unsafe { core::ptr::copy_nonoverlapping(base as *const u8, to as *mut u8, len) };
    Some(to)
}
