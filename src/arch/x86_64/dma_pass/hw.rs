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

//! `DmaHw` over this machine: the functions are the PCI walk, VMD children
//! included; their windows are their memory BARs and Intel stolen memory;
//! their RMRRs come from the DMAR; RAM or reserved is the loader's map. A
//! stop clears bus mastering in config space; a block clears it as well,
//! keeps the function out of every domain (kept.rs) and names it.

extern crate alloc;

use super::{kept, memory_rule, stolen_rule};
use crate::arch::x86_64::iommu::unit::coverage::reserved_for;
use crate::boot::handoff::types::dma_pass::DmaHw;
use crate::boot::handoff::types::dma_plan::Endpoint;
use crate::boot::handoff::MemoryMapEntry;
use crate::drivers::pci::constants::CMD_BUS_MASTER;
use crate::drivers::pci::types::{HeaderType, PciAddress, PciDevice};
use crate::drivers::pci::ConfigSpace;
use alloc::vec::Vec;

pub(super) struct KernelHw<'a> {
    pub devices: Vec<PciDevice>,
    pub map: &'a [MemoryMapEntry],
}

pub(super) fn endpoint(d: &PciDevice) -> Endpoint {
    let kind = match d.header_type {
        HeaderType::Standard => 0,
        HeaderType::PciToPciBridge => 1,
        HeaderType::CardBusBridge => 2,
        HeaderType::Unknown(raw) => raw & 0x7F,
    };
    let a = d.address;
    Endpoint {
        segment: a.segment,
        bus: a.bus,
        devfn: (a.device << 3) | (a.function & 7),
        class: d.class_code.class,
        header: kind | if d.multifunction { 0x80 } else { 0 },
    }
}

fn config(ep: &Endpoint) -> ConfigSpace {
    ConfigSpace::new(PciAddress::in_segment(ep.segment, ep.bus, ep.devfn >> 3, ep.devfn & 7))
}

impl KernelHw<'_> {
    fn device(&self, ep: &Endpoint) -> Option<&PciDevice> {
        self.devices.iter().find(|d| endpoint(d) == *ep)
    }
}

impl DmaHw for KernelHw<'_> {
    fn endpoints(&self, out: &mut [Endpoint]) -> usize {
        out.iter_mut().zip(&self.devices).map(|(slot, d)| *slot = endpoint(d)).count()
    }

    fn bars(&self, ep: &Endpoint, out: &mut [(u64, u64)]) -> usize {
        let Some(d) = self.device(ep) else { return 0 };
        let windows = d.bars.iter().filter_map(|b| Some((b.address()?.as_u64(), b.size())));
        let windows = windows.filter(|w| w.1 != 0);
        out.iter_mut().zip(windows).map(|(slot, w)| *slot = w).count()
    }

    fn stolen(&self, ep: &Endpoint) -> Option<(u64, u64)> {
        let d = self.device(ep)?;
        if !stolen_rule::candidate(d.vendor_id, ep.class, ep.segment, ep.bus, ep.devfn) {
            return None;
        }
        let c = config(ep);
        let wide = u64::from(c.read32(0xC0).ok()?) | (u64::from(c.read32(0xC4).ok()?) << 32);
        stolen_rule::window(d.device_id, c.read16(0x50).ok()?, c.read32(0x5C).ok()?, wide)
    }

    // The DMAR names functions of segment 0; a VMD child reaches memory
    // through its VMD's requester id, which the walk lists on its own.
    fn rmrrs(&self, ep: &Endpoint, out: &mut [(u64, u64)]) -> usize {
        if ep.segment != 0 {
            return 0;
        }
        let ranges = reserved_for(ep.bus, ep.devfn >> 3, ep.devfn & 7);
        let ranges = ranges.into_iter().map(|(b, e)| (b, e - b));
        out.iter_mut().zip(ranges).map(|(slot, r)| *slot = r).count()
    }

    fn ram_or_reserved(&self, base: u64, len: u64) -> bool {
        let regions = self.map.iter().map(|e| {
            let end = e.physical_start.saturating_add(e.page_count.saturating_mul(4096));
            (e.physical_start, end, memory_rule::memory(e.memory_type))
        });
        memory_rule::covered(regions, base, len)
    }

    fn stop(&mut self, ep: &Endpoint) {
        let _ = config(ep).update_command(|c| c & !CMD_BUS_MASTER);
    }

    fn block(&mut self, ep: &Endpoint) {
        self.stop(ep);
        kept::block((ep.segment, ep.bus, ep.devfn));
        super::pass::say_blocked(ep);
    }

    fn map(&mut self, ep: &Endpoint, base: u64, len: u64) {
        kept::map((ep.segment, ep.bus, ep.devfn), base, len);
    }
}
