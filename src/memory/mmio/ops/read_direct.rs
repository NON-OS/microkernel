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

//! Direct MMIO reads `mmio_r8` through `mmio_r64`: one relaxed read through
//! an `Mmio` accessor at a caller-vouched device address.

use crate::memory::addr::VirtAddr;
use crate::memory::mmio::ordering::Mmio;

/// # Safety
///
/// `va` meets `Mmio::from_addr` contract for one access of this width:
/// a kernel mapping of a device register with device-memory attributes,
/// naturally aligned, mapped for the whole access, and a register the
/// device lets the caller read.
#[inline]
pub unsafe fn mmio_r8(va: VirtAddr) -> u8 {
    // SAFETY: the contract of this function is that of from_addr, for the one
    // access made through the accessor before it is dropped.
    unsafe { Mmio::<u8>::from_addr(va) }.read_relaxed()
}

/// # Safety
///
/// `va` meets `Mmio::from_addr` contract for one access of this width:
/// a kernel mapping of a device register with device-memory attributes,
/// naturally aligned, mapped for the whole access, and a register the
/// device lets the caller read.
#[inline]
pub unsafe fn mmio_r16(va: VirtAddr) -> u16 {
    // SAFETY: the contract of this function is that of from_addr, for the one
    // access made through the accessor before it is dropped.
    unsafe { Mmio::<u16>::from_addr(va) }.read_relaxed()
}

/// # Safety
///
/// `va` meets `Mmio::from_addr` contract for one access of this width:
/// a kernel mapping of a device register with device-memory attributes,
/// naturally aligned, mapped for the whole access, and a register the
/// device lets the caller read.
#[inline]
pub unsafe fn mmio_r32(va: VirtAddr) -> u32 {
    // SAFETY: the contract of this function is that of from_addr, for the one
    // access made through the accessor before it is dropped.
    unsafe { Mmio::<u32>::from_addr(va) }.read_relaxed()
}

/// # Safety
///
/// `va` meets `Mmio::from_addr` contract for one access of this width:
/// a kernel mapping of a device register with device-memory attributes,
/// naturally aligned, mapped for the whole access, and a register the
/// device lets the caller read.
#[inline]
pub unsafe fn mmio_r64(va: VirtAddr) -> u64 {
    // SAFETY: the contract of this function is that of from_addr, for the one
    // access made through the accessor before it is dropped.
    unsafe { Mmio::<u64>::from_addr(va) }.read_relaxed()
}
