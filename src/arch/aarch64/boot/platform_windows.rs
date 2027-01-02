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

//! The device windows the boot path hands out before any driver runs.

use super::info::BootInfo;

/// Publish the PCI I/O and memory windows and the RTC base from `boot_info`.
pub(super) fn publish(boot_info: &BootInfo) {
    // Port numbers are offsets into the bridge I/O window on this arch, so
    // the window has to be known before any driver reaches for a port. ECAM is
    // the only way to config space here, and enumeration needs it.
    // SAFETY: the bridge I/O window as the device tree gives it, reachable
    // in the boot device window until pci_windows maps it for good.
    unsafe {
        crate::arch::port_io::set_io_window(
            boot_info.pci_io_cpu_base,
            boot_info.pci_io_port_base,
            boot_info.pci_io_size,
        )
    };
    super::pci_windows::publish(boot_info);
    // Bus addresses, so the I/O window is named by its port base rather than
    // where the CPU reaches it.
    crate::bus::pci::set_windows(
        boot_info.pci_mmio_base,
        boot_info.pci_mmio_size,
        boot_info.pci_io_port_base,
        boot_info.pci_io_size,
    );
    // SAFETY: the windows below are as the device tree gives them, which
    // the boot path recorded in BootInfo.
    unsafe {
        crate::arch::aarch64::rtc::set_base(boot_info.rtc_base);
        if let Some((info, map)) = boot_info.smmu {
            crate::arch::aarch64::iommu::smmu::describe(info, map);
        }
        crate::arch::aarch64::iommu::dart::describe(boot_info.darts);
    }
    crate::arch::aarch64::apple::mtp::describe(boot_info.mtp, boot_info.mtp_range);
    crate::arch::aarch64::apple::mtp::describe_sram(boot_info.mtp_sram);
    crate::arch::aarch64::apple::mtp::describe_refused(boot_info.mtp_refused_at);
    crate::arch::aarch64::apple::mtp::describe_left_out(boot_info.mtp_left_out);
    crate::arch::aarch64::apple::wdt_window::describe(boot_info.wdt);
    crate::arch::aarch64::apple::smc_window::describe(
        boot_info.smc,
        boot_info.smc_region,
        boot_info.memory_map().iter().map(|r| (r.base, r.size)),
    );
    if let Some((ctrl, map)) = boot_info.msi {
        // SAFETY: the controller and its window come from the device tree
        // msi-parent, reachable in the boot device window.
        unsafe { crate::arch::aarch64::gic::msi::describe(ctrl, map) };
    }
}
