// NØNOS Operating System
// Copyright (C) 2026 NØNOS Contributors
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

//! What the DMA record needs that is read while boot services run.

use super::boot_disk_entry::address;
use super::params::HandoffInitParams;
use crate::handoff::types::{DMA_PREBOOT_NONE, DMA_PREBOOT_UNREADABLE};
use crate::loader::file::boot_controller;
use crate::log::logger::log_warn;
use uefi::prelude::BootServices;

pub struct DmaFacts {
    /// The framebuffer the kernel gets, address and size.
    pub fb: Option<(u64, u64)>,
    /// DMA_PREBOOT_*: the loader reads no IOMMU, so of one the firmware
    /// lists it cannot say whether it held devices before the boot.
    pub preboot: u8,
    /// The controller this loader was read through, as the configuration
    /// ports take it.
    pub boot_disk: Option<u32>,
    /// The configuration ports reach every function of the machine.
    pub all_reached: bool,
}

pub fn dma_facts(bs: &BootServices, p: &HandoffInitParams) -> DmaFacts {
    let all_reached = crate::hardware::one_pci_segment(p.acpi_rsdp);
    if !all_reached {
        log_warn("handoff", "more than one PCI segment: the kernel stops its devices itself");
    }
    let listed = crate::setup::lists_iommu(p.acpi_rsdp);
    DmaFacts {
        fb: (p.fb_info.ptr != 0).then_some((p.fb_info.ptr, p.fb_info.size)),
        preboot: if listed { DMA_PREBOOT_UNREADABLE } else { DMA_PREBOOT_NONE },
        boot_disk: boot_controller(bs).and_then(|(s, b, d, f)| address(s, b, d, f)),
        all_reached,
    }
}
