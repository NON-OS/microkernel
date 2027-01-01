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

//! The MMIO API over the global `MMIO_MANAGER`: init, `map_mmio` with device
//! and framebuffer variants, unmap, region listing, statistics and the
//! `is_mmio_region` lookup.

extern crate alloc;
use super::super::error::MmioResult;
use super::super::stats::MMIO_STATS;
use super::super::types::{MmioFlags, MmioRegion, MmioStatsSnapshot};
use super::core::MmioManager;
use crate::memory::addr::{PhysAddr, VirtAddr};
use alloc::vec::Vec;
use spin::Mutex;

pub(super) static MMIO_MANAGER: Mutex<MmioManager> = Mutex::new(MmioManager::new());

pub fn init() -> MmioResult<()> {
    crate::smp::lock_responsive(&MMIO_MANAGER).init()
}

pub fn map_mmio(pa: PhysAddr, size: usize, flags: MmioFlags) -> MmioResult<VirtAddr> {
    let mut mgr = crate::smp::lock_responsive(&MMIO_MANAGER);
    if !mgr.is_initialized() {
        mgr.init()?;
    }
    mgr.map_region(pa, size, flags)
}

pub fn map_device_memory(pa: PhysAddr, size: usize) -> MmioResult<VirtAddr> {
    map_mmio(pa, size, MmioFlags::device())
}

pub fn map_framebuffer(pa: PhysAddr, size: usize) -> MmioResult<VirtAddr> {
    map_mmio(pa, size, MmioFlags::framebuffer())
}

pub fn unmap_mmio(va: VirtAddr) -> MmioResult<()> {
    crate::smp::lock_responsive(&MMIO_MANAGER).unmap_region(va)
}

pub fn list_regions() -> Vec<MmioRegion> {
    crate::smp::lock_responsive(&MMIO_MANAGER).regions().copied().collect()
}
pub fn get_stats() -> MmioStatsSnapshot {
    MMIO_STATS.snapshot()
}

pub fn is_mmio_region(va: VirtAddr) -> bool {
    crate::smp::lock_responsive(&MMIO_MANAGER).find_region(va).is_some()
}
