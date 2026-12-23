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
//! their RMRRs come from the DMAR; reserved is the loader's map. A stop
//! clears Bus Master and reads it back (stop_rule.rs); a block keeps the
//! function out of every domain (kept.rs) and names it.

extern crate alloc;

use super::stolen_rule::Bdsm;
use super::stop_rule;
use super::walk::{address, config, endpoint, Cmd};
use super::{kept, memory_rule, stolen_rule};
use crate::arch::x86_64::iommu::unit::coverage::{reserved_for, reserved_named};
use crate::boot::handoff::types::dma_pass::DmaHw;
use crate::boot::handoff::types::dma_plan::Endpoint;
use crate::boot::handoff::MemoryMapEntry;
use crate::drivers::pci::types::PciDevice;
use crate::drivers::pci::vmd::dma_requester;
use alloc::vec::Vec;

pub(super) struct KernelHw<'a> {
    pub devices: Vec<PciDevice>,
    pub map: &'a [MemoryMapEntry],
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
        let bdsm = match stolen_rule::generation(d.device_id)? {
            Bdsm::Low => u64::from(c.read32(0x5C).ok()?),
            Bdsm::Wide => u64::from(c.read32(0xC0).ok()?) | u64::from(c.read32(0xC4).ok()?) << 32,
        };
        stolen_rule::window(c.read16(0x50).ok()?, bdsm)
    }

    // The DMAR names segment 0; a VMD child's DMA carries its VMD's id.
    fn rmrrs(&self, ep: &Endpoint, out: &mut [(u64, u64)]) -> usize {
        if ep.segment != 0 {
            return 0;
        }
        let (d, f) = (ep.devfn >> 3, ep.devfn & 7);
        let ranges = reserved_for(ep.bus, d, f);
        out.iter_mut().zip(ranges.into_iter().map(|(b, e)| (b, e - b))).for_each(|(o, r)| *o = r);
        reserved_named(ep.bus, d, f)
    }

    fn reserved(&self, base: u64, len: u64) -> bool {
        let regions = self.map.iter().map(|e| {
            let end = e.physical_start.saturating_add(e.page_count.saturating_mul(4096));
            (e.physical_start, end, memory_rule::memory(e.memory_type))
        });
        memory_rule::covered(regions, base, len)
    }

    fn requester(&self, ep: &Endpoint) -> Option<(u16, u8, u8)> {
        let r = dma_requester(address(ep));
        let key = (r.segment, r.bus, (r.device << 3) | (r.function & 7));
        (key != ep.key()).then_some(key)
    }

    fn stop(&mut self, ep: &Endpoint) -> bool {
        stop_rule::stop(&mut Cmd(config(ep)))
    }

    fn block(&mut self, key: (u16, u8, u8)) {
        match kept::block(key) {
            kept::Added::Named => super::pass::say_blocked(key),
            kept::Added::Again => {}
            kept::Added::Full => super::pass::say_full(key),
        }
    }

    fn blocked(&self, key: (u16, u8, u8)) -> bool {
        kept::blocked(key)
    }

    fn block_all_but(&mut self, owner: Option<(u16, u8, u8)>) {
        kept::block_all_but(owner);
    }

    fn own(&mut self, ep: &Endpoint) {
        kept::own(ep.key());
    }

    fn map(&mut self, ep: &Endpoint, base: u64, len: u64) -> bool {
        kept::map(ep.key(), base, len)
    }
}
