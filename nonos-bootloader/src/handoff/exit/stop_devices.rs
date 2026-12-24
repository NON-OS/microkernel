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

//! The devices of the firmware stopped after boot services, when it has given
//! up the configuration ports, and the record of it left in the hand-off.

use super::boot_disk_entry::list_boot_disk;
use super::bus_masters::stop_bus_masters;
use super::dma_facts::DmaFacts;
use super::lent_memory::lent;
use crate::arch::x86_64::cpu::{pci_config_read, pci_config_write};
use crate::arch::x86_64::serial::com1_marker;
use crate::handoff::kernel_rules::dma_rule::{check, DmaVerdict};
use crate::handoff::types::{flags, BootHandoffV1, DMA_REASON_UNSTOPPED};
use uefi::table::boot::MemoryMap;

const PAGE: u64 = 4096;

/// The record goes with its flag only when the configuration ports reach
/// every function and the rule of the kernel takes it. An endpoint that did
/// not stop is no reason to hold it back: the kernel must hear of it, and
/// under Hardened refuses the boot for it.
///
/// # Safety
/// `bh_ptr` is the hand-off init_boothandoff filled, mapped, and nothing else
/// refers to it.
pub unsafe fn stop_devices(bh_ptr: *mut BootHandoffV1, facts: &DmaFacts, map: &MemoryMap<'_>) {
    let mut read = |at: u32| pci_config_read(at).unwrap_or(!0);
    let regions = map.entries().map(|d| {
        let end = d.phys_start.saturating_add(d.page_count.saturating_mul(PAGE));
        (d.phys_start, end, d.ty.0)
    });
    let lent = |base, len| lent(regions.clone(), base, len);
    let mut rec = stop_bus_masters(&mut read, &mut pci_config_write, facts.fb, lent, facts.preboot);
    list_boot_disk(&mut rec, &mut read, facts.boot_disk);
    if rec.masters.iter().any(|m| m.reason == DMA_REASON_UNSTOPPED) {
        com1_marker(b"BME!");
    }
    let taken = matches!(check(true, &rec, facts.fb, false, |_| false), DmaVerdict::Accepted(_));
    if facts.all_reached && taken {
        // SAFETY: the contract of this fn.
        let bh = unsafe { &mut *bh_ptr };
        bh.dma = rec;
        bh.flags |= flags::DMA_HANDOFF;
    }
}
