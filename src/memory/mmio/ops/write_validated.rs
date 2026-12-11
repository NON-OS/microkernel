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

//! `write8_at` through `write64_at`: volatile device writes between compiler
//! fences at an address `validate_access` already checked, counted in
//! `MMIO_STATS`.

use super::super::stats::MMIO_STATS;
use core::ptr;
use core::sync::atomic::{compiler_fence, Ordering};

/// # Safety
/// `addr` lies wholly inside a live device mapping of the manager and is
/// aligned to the access width, as validate_access checked.
#[inline]
pub(in crate::memory::mmio) unsafe fn write8_at(addr: u64, value: u8) {
    // SAFETY: the contract of this function: a mapped device register of this
    // width at `addr`, aligned, so the volatile access is in bounds.
    unsafe {
        let ptr = addr as *mut u8;
        compiler_fence(Ordering::SeqCst);
        ptr::write_volatile(ptr, value);
        compiler_fence(Ordering::SeqCst);
        MMIO_STATS.record_write();
    }
}

/// # Safety
/// `addr` lies wholly inside a live device mapping of the manager and is
/// aligned to the access width, as validate_access checked.
#[inline]
pub(in crate::memory::mmio) unsafe fn write16_at(addr: u64, value: u16) {
    // SAFETY: the contract of this function: a mapped device register of this
    // width at `addr`, aligned, so the volatile access is in bounds.
    unsafe {
        let ptr = addr as *mut u16;
        compiler_fence(Ordering::SeqCst);
        ptr::write_volatile(ptr, value);
        compiler_fence(Ordering::SeqCst);
        MMIO_STATS.record_write();
    }
}

/// # Safety
/// `addr` lies wholly inside a live device mapping of the manager and is
/// aligned to the access width, as validate_access checked.
#[inline]
pub(in crate::memory::mmio) unsafe fn write32_at(addr: u64, value: u32) {
    // SAFETY: the contract of this function: a mapped device register of this
    // width at `addr`, aligned, so the volatile access is in bounds.
    unsafe {
        let ptr = addr as *mut u32;
        compiler_fence(Ordering::SeqCst);
        ptr::write_volatile(ptr, value);
        compiler_fence(Ordering::SeqCst);
        MMIO_STATS.record_write();
    }
}

/// # Safety
/// `addr` lies wholly inside a live device mapping of the manager and is
/// aligned to the access width, as validate_access checked.
#[inline]
pub(in crate::memory::mmio) unsafe fn write64_at(addr: u64, value: u64) {
    // SAFETY: the contract of this function: a mapped device register of this
    // width at `addr`, aligned, so the volatile access is in bounds.
    unsafe {
        let ptr = addr as *mut u64;
        compiler_fence(Ordering::SeqCst);
        ptr::write_volatile(ptr, value);
        compiler_fence(Ordering::SeqCst);
        MMIO_STATS.record_write();
    }
}
