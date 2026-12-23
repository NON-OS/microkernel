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

//! A walked PCI function as the boot DMA pass sees it, and its config
//! space: the `Endpoint` the plan reads, and the Command register a stop
//! clears (stop_rule.rs).

use super::stop_rule::Command;
use crate::boot::handoff::types::dma_plan::Endpoint;
use crate::drivers::pci::constants::CFG_COMMAND;
use crate::drivers::pci::types::{HeaderType, PciAddress, PciDevice};
use crate::drivers::pci::vmd::domain::is_intel_vmd;
use crate::drivers::pci::ConfigSpace;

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
        devfn: super::hw_rule::key(a.segment, a.bus, a.device, a.function).2,
        class: d.class_code.class,
        subclass: d.class_code.subclass,
        header: kind | if d.multifunction { 0x80 } else { 0 },
        vmd: is_intel_vmd(d.vendor_id, d.device_id),
        root: a.segment == 0 && crate::boot::handoff::root_bus(a.bus),
    }
}

pub(super) fn address(ep: &Endpoint) -> PciAddress {
    PciAddress::in_segment(ep.segment, ep.bus, ep.devfn >> 3, ep.devfn & 7)
}

pub(super) fn config(ep: &Endpoint) -> ConfigSpace {
    ConfigSpace::new(address(ep))
}

pub(super) struct Cmd(pub ConfigSpace);

impl Command for Cmd {
    fn clear(&mut self, bits: u16) {
        let _ = self.0.update_command(|c| c & !bits);
    }
    fn read(&self) -> Option<u16> {
        self.0.read16(CFG_COMMAND).ok()
    }
}
