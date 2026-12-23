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

//! Probing the remapping units and turning DMA remapping on.
//!
//! Here rather than in `init_core_systems`, which is where it used to sit.
//! Reaching a unit means mapping its register window, the MMIO mapper needs
//! the paging manager, and the paging manager does not exist until
//! `init_vm_and_protection` has run. `init_core_systems` returns long before
//! that, so the probe reported `register window not mappable` on every boot
//! and the bring-up behind it never executed at all.
//!
//! That was invisible because the only lane that presents an IOMMU asserted
//! nothing about its own log, and every other lane gives QEMU no IOMMU, so
//! a report of no remapping units was the expected output everywhere and a
//! failed probe read the same as a machine without one.
//!
//! The two ordering facts it does depend on both hold here: ACPI publishes
//! the DRHD bases during `init_core_systems`, and PCI is enumerated there
//! too, so the devices a unit has to account for are already known.

/*
 * The vendor is selected from the ACPI tables before any unit is touched.
 * The VT-d probe and bring-up run only when DMAR described a remapping unit;
 * an AMD-Vi or IOMMU-less machine is named by the selection line instead.
 * The posture line comes last and is read from the capability query, so it
 * states what is in force rather than what was attempted.
 */
/// Select the IOMMU, bring VT-d into service where DMAR described a unit, state the posture.
pub(super) fn init_dma_protection() {
    // The window before the tables of the kernel confine DMA (NKA-2026-140)
    // is read from the boot log: kernel_entry and kernel_pci_ready (where
    // the boot pass leaves a display mastering) to dma_protection_live.
    crate::sys::bench::mark(b"dma_protection_start");
    #[cfg(all(target_arch = "x86_64", feature = "nonos-arch-iommu"))]
    {
        use crate::memory::iommu::{decide_no_iommu_posture, report_posture};
        use crate::memory::iommu::{select_vendor, IommuVendor};
        let vendor = select_vendor();
        match vendor {
            IommuVendor::IntelVtd => {
                crate::arch::x86_64::iommu::unit::report::init();
                crate::arch::x86_64::iommu::unit::bringup::init();
            }
            // A unit firmware left on would block the DMA of every device, so it
            // is stopped first; a kernel built to drive AMD-Vi then starts it.
            IommuVendor::AmdVi => {
                crate::arch::x86_64::iommu::amd_vi::init();
            }
            _ => {}
        }
        decide_no_iommu_posture(vendor);
        report_posture();
    }
    crate::arch::report_dma_posture();
    // What the boot pass kept out is held out by a unit in service alone.
    #[cfg(target_arch = "x86_64")]
    if crate::arch::x86_64::dma_pass::kept::any_blocked()
        && !crate::memory::iommu::capabilities().enforcing
    {
        crate::sys::serial::println(
            b"[DMA] no unit enforcing: a function kept out but not stopped still masters",
        );
    }
    crate::sys::bench::mark(b"dma_protection_live");
}
