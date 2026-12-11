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

//! Direct MMIO writes `mmio_w8` through `mmio_w64`: one relaxed write
//! through an `Mmio` accessor at a caller-vouched device address.

use crate::memory::addr::VirtAddr;
use crate::memory::mmio::ordering::Mmio;

/// # Safety
///
/// `va` meets `Mmio::from_addr` contract for one access of this width:
/// a kernel mapping of a device register with device-memory attributes,
/// naturally aligned, mapped for the whole access, and a register the
/// device lets the caller write.
#[inline]
pub unsafe fn mmio_w8(va: VirtAddr, value: u8) {
    // SAFETY: the contract of this function is that of from_addr, for the one
    // access made through the accessor before it is dropped.
    unsafe { Mmio::<u8>::from_addr(va) }.write_relaxed(value);
}

/// # Safety
///
/// `va` meets `Mmio::from_addr` contract for one access of this width:
/// a kernel mapping of a device register with device-memory attributes,
/// naturally aligned, mapped for the whole access, and a register the
/// device lets the caller write.
#[inline]
pub unsafe fn mmio_w16(va: VirtAddr, value: u16) {
    // SAFETY: the contract of this function is that of from_addr, for the one
    // access made through the accessor before it is dropped.
    unsafe { Mmio::<u16>::from_addr(va) }.write_relaxed(value);
}

/// # Safety
///
/// `va` meets `Mmio::from_addr` contract for one access of this width:
/// a kernel mapping of a device register with device-memory attributes,
/// naturally aligned, mapped for the whole access, and a register the
/// device lets the caller write.
#[inline]
pub unsafe fn mmio_w32(va: VirtAddr, value: u32) {
    // SAFETY: the contract of this function is that of from_addr, for the one
    // access made through the accessor before it is dropped.
    unsafe { Mmio::<u32>::from_addr(va) }.write_relaxed(value);
}

/// # Safety
///
/// `va` meets `Mmio::from_addr` contract for one access of this width:
/// a kernel mapping of a device register with device-memory attributes,
/// naturally aligned, mapped for the whole access, and a register the
/// device lets the caller write.
#[inline]
pub unsafe fn mmio_w64(va: VirtAddr, value: u64) {
    // SAFETY: the contract of this function is that of from_addr, for the one
    // access made through the accessor before it is dropped.
    unsafe { Mmio::<u64>::from_addr(va) }.write_relaxed(value);
}
