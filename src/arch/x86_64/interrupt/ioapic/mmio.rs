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

//! I/O APIC register access: `map_mmio`, and indexed reads and writes
//! through IOREGSEL/IOWIN under the chip register lock, including
//! redirection table entry reads and writes.

use crate::memory::addr::{PhysAddr, VirtAddr};

use super::constants::*;
use super::error::{IoApicError, IoApicResult};
use super::reg_lock::locked;
use crate::memory::layout::PAGE_SIZE;

pub(crate) unsafe fn map_mmio(pa: PhysAddr) -> IoApicResult<VirtAddr> {
    crate::memory::mmio::map_device_memory(pa, PAGE_SIZE).map_err(|_| IoApicError::MmioMapFailed)
}

/// # Safety (for every function below taking `base`)
/// `base` is a chip window `map_mmio` made, which is never unmapped, and the
/// caller holds the register of the chip lock across select and window.
#[inline(always)]
unsafe fn raw_write(base: VirtAddr, index: u32, val: u32) {
    // SAFETY: IOREGSEL and IOWIN lie in the mapped page of the chip, dword
    // aligned (this function contract).
    unsafe {
        core::ptr::write_volatile((base.as_u64() + IOREGSEL) as *mut u32, index);
        core::ptr::write_volatile((base.as_u64() + IOWIN) as *mut u32, val);
    }
}

#[inline(always)]
unsafe fn raw_read(base: VirtAddr, index: u32) -> u32 {
    // SAFETY: as in raw_write: the mapped page of the chip, dword aligned.
    unsafe {
        core::ptr::write_volatile((base.as_u64() + IOREGSEL) as *mut u32, index);
        core::ptr::read_volatile((base.as_u64() + IOWIN) as *const u32)
    }
}

/// # Safety
/// `base` is a chip window `map_mmio` made, which is never unmapped.
pub(crate) unsafe fn reg_read(base: VirtAddr, index: u32) -> u32 {
    // SAFETY: the contract above, under the register lock of the chip.
    locked(|| unsafe { raw_read(base, index) })
}

unsafe fn raw_entry(base: VirtAddr, i: u32) -> (u32, u32) {
    // SAFETY: the contract of the caller (a mapped window, the lock held).
    unsafe {
        let high = raw_read(base, IOREDTBL0 + (i * 2) + 1);
        (raw_read(base, IOREDTBL0 + (i * 2)), high)
    }
}

unsafe fn raw_set(base: VirtAddr, i: u32, low: u32, high: u32) {
    // SAFETY: the contract of the caller (a mapped window, the lock held).
    unsafe {
        raw_write(base, IOREDTBL0 + (i * 2) + 1, high);
        raw_write(base, IOREDTBL0 + (i * 2), low);
    }
}

pub(crate) unsafe fn redtbl_write(base: VirtAddr, i: u32, low: u32, high: u32) {
    // SAFETY: the caller of redtbl_write gives a chip window; the lock is held.
    locked(|| unsafe { raw_set(base, i, low, high) })
}

pub(crate) unsafe fn redtbl_read(base: VirtAddr, i: u32) -> (u32, u32) {
    // SAFETY: the caller of the redtbl_read gives a chip window; the lock is held.
    locked(|| unsafe { raw_entry(base, i) })
}

/// Read entry `i`, let `f` compute its new (low, high) and write it back, all
/// under one hold of the lock so no other update lands in between.
pub(crate) unsafe fn redtbl_update(base: VirtAddr, i: u32, f: impl FnOnce(u32, u32) -> (u32, u32)) {
    // SAFETY: the caller of redtbl_update gives a chip window; one hold of the
    // lock covers the read and the write.
    locked(|| unsafe {
        let (low, high) = raw_entry(base, i);
        let (low, high) = f(low, high);
        raw_set(base, i, low, high);
    })
}
