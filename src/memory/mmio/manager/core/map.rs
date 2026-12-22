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

//! `MmioManager::map_region`: checks size and alignment, takes a virtual
//! range, maps each page with the flags' attributes (a region whose page
//! fails is unmapped and its range given back), and records the
//! `MmioRegion` and its statistics.

use super::super::super::constants::align_up;
use super::super::super::error::{MmioError, MmioResult};
use super::super::super::stats::MMIO_STATS;
use super::super::super::types::{MmioFlags, MmioRegion};
use super::map_all::map_all;
use super::types::MmioManager;
use crate::memory::addr::{PhysAddr, VirtAddr};
use crate::memory::layout;

impl MmioManager {
    pub fn map_region(
        &mut self,
        pa: PhysAddr,
        size: usize,
        flags: MmioFlags,
    ) -> MmioResult<VirtAddr> {
        if size == 0 {
            return Err(MmioError::InvalidSize);
        }
        if pa.as_u64() % layout::PAGE_SIZE as u64 != 0 {
            return Err(MmioError::NotPageAligned);
        }
        let aligned_size = align_up(size, layout::PAGE_SIZE);
        let page_count = aligned_size / layout::PAGE_SIZE;
        pa.as_u64().checked_add(aligned_size as u64).ok_or(MmioError::Overflow)?;
        let va = self.allocate_virtual_range(size)?;
        let vm_flags = flags.to_vm_flags();
        let page = |i: usize| (i * layout::PAGE_SIZE) as u64;
        let mapped = map_all(
            page_count,
            |i| {
                self.map_page(
                    VirtAddr::new(va.as_u64() + page(i)),
                    PhysAddr::new(pa.as_u64() + page(i)),
                    vm_flags,
                )
            },
            |i| {
                let _ = self.unmap_page(VirtAddr::new(va.as_u64() + page(i)));
            },
        );
        if let Err(e) = mapped {
            self.ranges.give(va.as_u64(), aligned_size as u64);
            return Err(e);
        }
        let region = MmioRegion::new(va, pa, aligned_size, flags, MMIO_STATS.next_id());
        self.regions.insert(va, region);
        MMIO_STATS.record_mapping(aligned_size);
        Ok(va)
    }

    pub fn unmap_region(&mut self, va: VirtAddr) -> MmioResult<()> {
        let region = self.regions.remove(&va).ok_or(MmioError::RegionNotFound)?;
        for i in 0..(region.size / layout::PAGE_SIZE) {
            let offset = match i.checked_mul(layout::PAGE_SIZE) {
                Some(o) => o as u64,
                None => return Err(MmioError::Overflow),
            };
            let page_va = match va.as_u64().checked_add(offset) {
                Some(a) => VirtAddr::new(a),
                None => return Err(MmioError::Overflow),
            };
            self.unmap_page(page_va)?;
        }
        // Every page is unmapped: the range goes back to the window.
        self.ranges.give(va.as_u64(), region.size as u64);
        MMIO_STATS.record_unmapping(region.size);
        Ok(())
    }
}
