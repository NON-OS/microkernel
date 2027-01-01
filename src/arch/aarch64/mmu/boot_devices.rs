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

//! Device mappings at boot: the 2 MiB blocks of the UART, GIC or AIC, Apple
//! MTP, watchdog and SMC, the MSI controller, PCI windows and RTC, each at
//! its identity address and its high alias.

use super::super::boot::info::BootInfo;
use super::geometry::{BLOCK_2M, ENTRIES};
use super::l1_span::{l2_for, Half};
use super::{kernel_va, PageAttributes};

/// What the kernel reaches before any driver exists: the console and the
/// interrupt controller, whose redistributors carry every core tick, or the
/// Apple AIC in its place.
pub(super) unsafe fn map_devices(boot_info: &BootInfo) {
    let attrs = PageAttributes::device();
    // Zero is "absent"; mapped anyway it turns the RAM of the Pi 4 at 0 Device.
    map_device_range(boot_info.uart.base, 1, &attrs);
    map_device_range(boot_info.gic_dist_base, 1, &attrs);
    map_device_range(boot_info.gic_cpu_base, 1, &attrs);
    // A redistributor frame per CPU, 128 KiB apiece, runs past one block.
    let redist = boot_info.gic_redist_base & !(BLOCK_2M - 1);
    map_device_range(redist, 2 * BLOCK_2M, &attrs);
    // An Apple AIC stands in for all of the GIC: its registers, and the
    // window its events are read from.
    if let Some(aic) = &boot_info.aic {
        map_device_range(aic.core.0, aic.core.1, &attrs);
        if let Some((event, size)) = aic.event {
            map_device_range(event, size, &attrs);
        }
    }
    // MTP ASC, mailbox and DockChannel, on an Apple machine whose tree names
    // it: the keyboard and the coprocessor of the trackpad, driven by the kernel.
    if let Ok(Some(mtp)) = &boot_info.mtp {
        for (base, size) in [mtp.mailbox, mtp.config, mtp.data].into_iter().chain(mtp.asc) {
            map_device_range(base, size, &attrs);
        }
    }
    // The watchdog of an Apple machine, which a reboot goes through.
    if let Ok(Some((base, size))) = boot_info.wdt {
        map_device_range(base, size, &attrs);
    }
    // The SMC of an Apple machine: the mailbox alone, at +0x8000 in its ASC window.
    if let Ok(Some((base, _))) = boot_info.smc {
        let (offset, len) = crate::arch::aarch64::apple::smc_window::MAILBOX;
        map_device_range(base + offset, len, &attrs);
    }
    // The register of each power domain an Apple machine names, to be read.
    if let Ok(power) = &boot_info.power {
        for reg in power.domains[..power.count].iter().filter_map(|d| d.reg) {
            map_device_range(reg, 4, &attrs);
        }
    }
    // The MSI controller is the third part of the interrupt controller: an ITS
    // is two 64 KiB frames, which can straddle a block boundary.
    if let Some((msi, _)) = boot_info.msi {
        map_device_range(msi.base, msi.size, &attrs);
    }
    // The bridge I/O window and BAR memory; config space is that of the mapper.
    map_device_range(boot_info.pci_io_cpu_base, boot_info.pci_io_size, &attrs);
    map_device_range(boot_info.pci_mmio_base, boot_info.pci_mmio_size, &attrs);
    map_device_range(boot_info.rtc_base, BLOCK_2M, &attrs);
}

/// Identity map every 2MB block that a window touches.
unsafe fn map_device_range(base: u64, size: u64, attrs: &PageAttributes) {
    if base == 0 || size == 0 {
        return;
    }
    let start = base & !(BLOCK_2M - 1);
    let end = base.saturating_add(size).saturating_add(BLOCK_2M - 1) & !(BLOCK_2M - 1);
    for addr in (start..end).step_by(BLOCK_2M as usize) {
        map_device_block(addr, attrs);
    }
}

/// Map the 2MB block holding one MMIO window one to one and at its high
/// alias, each in the level 2 table of its gigabyte, which RAM there shares.
/// Past what a half can hold, or with no table left, it stays unmapped and
/// the first access faults, by name; without the high alias the kernel does
/// not move.
unsafe fn map_device_block(addr: u64, attrs: &PageAttributes) {
    let l2_idx = ((addr / BLOCK_2M) % ENTRIES as u64) as usize;
    let block = addr & !(BLOCK_2M - 1);
    if let Some(l2) = l2_for(block, Half::Identity) {
        l2.set_block(l2_idx, block, attrs);
    }
    match l2_for(block, Half::Direct) {
        Some(l2) => l2.set_block(l2_idx, block, attrs),
        None => kernel_va::high_short(),
    }
}
