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

//! Checked MMIO writes `write8` through `write64`: each validates the access
//! against the mapped regions of the manager and performs it with the manager
//! lock held so no unmap can race it.

use super::super::constants::*;
use super::super::error::MmioResult;
use super::super::ops;
use super::api::MMIO_MANAGER;
use crate::memory::addr::VirtAddr;

/// # Safety
/// The access is checked to lie wholly inside a region the manager mapped
/// with device attributes, aligned to its width, so it touches no other
/// memory. The caller vouches for the device: the register at `va + offset`
/// may be written at this width now without breaking its protocol.
pub unsafe fn write8(va: VirtAddr, offset: usize, value: u8) -> MmioResult<()> {
    let m = crate::smp::lock_responsive(&MMIO_MANAGER);
    let at = m.validate_access(va, offset, ACCESS_SIZE_8)?;
    // SAFETY: `at` is inside a device mapping and aligned to 1
    // (validate_access), and the manager lock held across the access keeps
    // any unmap out until it is done; the device side is this function
    // contract.
    unsafe { ops::write8_at(at, value) };
    drop(m);
    Ok(())
}

/// # Safety
/// The access is checked to lie wholly inside a region the manager mapped
/// with device attributes, aligned to its width, so it touches no other
/// memory. The caller vouches for the device: the register at `va + offset`
/// may be written at this width now without breaking its protocol.
pub unsafe fn write16(va: VirtAddr, offset: usize, value: u16) -> MmioResult<()> {
    let m = crate::smp::lock_responsive(&MMIO_MANAGER);
    let at = m.validate_access(va, offset, ACCESS_SIZE_16)?;
    // SAFETY: `at` is inside a device mapping and aligned to 2
    // (validate_access), and the manager lock held across the access keeps
    // any unmap out until it is done; the device side is this function
    // contract.
    unsafe { ops::write16_at(at, value) };
    drop(m);
    Ok(())
}

/// # Safety
/// The access is checked to lie wholly inside a region the manager mapped
/// with device attributes, aligned to its width, so it touches no other
/// memory. The caller vouches for the device: the register at `va + offset`
/// may be written at this width now without breaking its protocol.
pub unsafe fn write32(va: VirtAddr, offset: usize, value: u32) -> MmioResult<()> {
    let m = crate::smp::lock_responsive(&MMIO_MANAGER);
    let at = m.validate_access(va, offset, ACCESS_SIZE_32)?;
    // SAFETY: `at` is inside a device mapping and aligned to 4
    // (validate_access), and the manager lock held across the access keeps
    // any unmap out until it is done; the device side is this function
    // contract.
    unsafe { ops::write32_at(at, value) };
    drop(m);
    Ok(())
}

/// # Safety
/// The access is checked to lie wholly inside a region the manager mapped
/// with device attributes, aligned to its width, so it touches no other
/// memory. The caller vouches for the device: the register at `va + offset`
/// may be written at this width now without breaking its protocol.
pub unsafe fn write64(va: VirtAddr, offset: usize, value: u64) -> MmioResult<()> {
    let m = crate::smp::lock_responsive(&MMIO_MANAGER);
    let at = m.validate_access(va, offset, ACCESS_SIZE_64)?;
    // SAFETY: `at` is inside a device mapping and aligned to 8
    // (validate_access), and the manager lock held across the access keeps
    // any unmap out until it is done; the device side is this function
    // contract.
    unsafe { ops::write64_at(at, value) };
    drop(m);
    Ok(())
}
