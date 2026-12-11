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

//! `MmioRegion`: a mapped device range (virtual and physical base, size,
//! flags, id) with overflow-aware `contains` and access validation.

use super::flags::MmioFlags;
use crate::memory::addr::{PhysAddr, VirtAddr};
use crate::memory::mmio::ordering::Mmio;

#[derive(Debug, Clone, Copy)]
pub struct MmioRegion {
    pub va: VirtAddr,
    pub pa: PhysAddr,
    pub size: usize,
    pub flags: MmioFlags,
    pub region_id: u64,
}

impl MmioRegion {
    pub const fn new(
        va: VirtAddr,
        pa: PhysAddr,
        size: usize,
        flags: MmioFlags,
        region_id: u64,
    ) -> Self {
        Self { va, pa, size, flags, region_id }
    }

    pub fn contains(&self, addr: VirtAddr) -> bool {
        let start = self.va.as_u64();
        let a = addr.as_u64();
        // A region whose end would overflow contains nothing past u64::MAX.
        let end = start.checked_add(self.size as u64).unwrap_or(u64::MAX);
        a >= start && a < end
    }

    pub fn validate_access(&self, offset: usize, access_size: usize) -> bool {
        offset.checked_add(access_size).map(|end| end <= self.size).unwrap_or(false)
    }

    /// Vend a typed accessor for a register at `offset` within this
    /// mapped region. Returns `None` if `offset + size_of::<T>()` would
    /// fall outside the region, or the register would not be naturally
    /// aligned for `T`.
    ///
    /// # Safety
    ///
    /// `self` describes a device mapping the manager made (its fields are
    /// public, so nothing here can tell), with device-memory attributes,
    /// and it stays mapped while the returned accessor lives. The caller
    /// also asserts that the device exposes a register of width
    /// `T` at exactly this offset, with the device-protocol semantics
    /// the caller intends. The bounds check confirms the bytes lie
    /// within the kernel-mapped region; it cannot confirm that the
    /// device interprets them as `T`. Passing the wrong width or an
    /// offset that lands between two registers will produce undefined
    /// device behaviour.
    pub unsafe fn accessor<T: Copy>(&self, offset: usize) -> Option<Mmio<T>> {
        if !self.validate_access(offset, core::mem::size_of::<T>()) {
            return None;
        }
        let va = VirtAddr::new(self.va.as_u64() + offset as u64);
        if va.as_u64() % core::mem::align_of::<T>() as u64 != 0 {
            return None;
        }
        // SAFETY: the caller vouches that this region is a live device
        // mapping that outlives the accessor; the bounds check above puts
        // `size_of::<T>()` bytes at `va` inside it and the check just above
        // aligns `va` for `T`, which is all from_addr asks beyond that.
        Some(unsafe { Mmio::<T>::from_addr(va) })
    }
}
