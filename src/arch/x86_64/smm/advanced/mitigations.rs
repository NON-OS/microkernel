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

//! SMM hardening: `apply_mitigations` locks `IA32_FEATURE_CONTROL` on Intel
//! and clears the legacy USB SMI enable; `minimize_smi_surface` keeps only
//! the global and APMC SMI sources in SMI_EN.

use crate::arch::x86_64::smm::constants::{intel_msr, smi_en, SMI_EN_OFFSET};
use crate::arch::x86_64::smm::error::SmmError;
use crate::arch::x86_64::smm::hw::{get_acpi_pm_base, read_msr, write_msr};
use crate::arch::x86_64::smm::manager::SMM_MANAGER;
use crate::arch::x86_64::smm::types::CpuVendor;
use x86_64::instructions::port::Port;

/// The SMI_EN register of the ACPI PM block at `pm_base`, read.
fn read_smi_en(pm_base: u16) -> u32 {
    // SAFETY: PMBASE + SMI_EN_OFFSET is the SMI_EN register of the chipset,
    // a 32-bit I/O port; reading it has no side effect and touches no
    // memory.
    unsafe { Port::<u32>::new(pm_base + SMI_EN_OFFSET).read() }
}

/// Writes `value` to SMI_EN. Only ever clears enable bits: callers pass
/// the value they read with bits masked off, so no new SMI source opens.
fn clear_smi_en(pm_base: u16, value: u32) {
    // SAFETY: the same port as read_smi_en; the write disables SMI
    // sources, which changes when firmware runs, never kernel memory.
    unsafe { Port::<u32>::new(pm_base + SMI_EN_OFFSET).write(value) }
}

pub fn apply_mitigations() -> Result<(), SmmError> {
    if SMM_MANAGER.cpu_vendor() == CpuVendor::Intel {
        // SAFETY: IA32_FEATURE_CONTROL exists on every Intel CPU (vendor
        // checked above) and is read and written at ring 0. Setting the
        // lock bit only freezes the VMX enables as they stand.
        unsafe {
            let feature_control = read_msr(intel_msr::IA32_FEATURE_CONTROL);
            if (feature_control & 0x1) == 0 {
                write_msr(intel_msr::IA32_FEATURE_CONTROL, feature_control | 0x1);
                crate::log::info!("Locked IA32_FEATURE_CONTROL");
            }
        }
    }

    if let Some(pm_base) = get_acpi_pm_base() {
        let smi_en_val = read_smi_en(pm_base);
        if (smi_en_val & smi_en::LEGACY_USB_EN) != 0 {
            clear_smi_en(pm_base, smi_en_val & !smi_en::LEGACY_USB_EN);
            crate::log::info!("Disabled legacy USB SMI");
        }
    }

    crate::log::info!("SMM vulnerability mitigations applied");
    Ok(())
}

pub fn minimize_smi_surface() -> Result<(), SmmError> {
    let pm_base = get_acpi_pm_base().ok_or(SmmError::AcpiPmBaseNotFound)?;
    let smi_en_val = read_smi_en(pm_base);
    let new_smi_en = smi_en_val & (smi_en::GBL_SMI_EN | smi_en::APMC_EN);
    if new_smi_en != smi_en_val {
        clear_smi_en(pm_base, new_smi_en);
        crate::log::info!("Reduced SMI surface: 0x{:08x} -> 0x{:08x}", smi_en_val, new_smi_en);
    }
    crate::log::info!("SMI attack surface minimized");
    Ok(())
}
