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

//! `init`: finds the RSDP, registers tables from the XSDT (RSDT as
//! fallback) and parses the FADT, MADT and other tables, once.

use core::sync::atomic::Ordering;

use super::fadt::parse_fadt;
use super::madt::parse_madt;
use super::other::{missing, parse_other_tables};
use super::rsdp::find_rsdp;
use super::state::{TableRegistry, INITIALIZED, STATS, TABLES};
use super::{parse_rsdt, parse_xsdt};
use crate::arch::x86_64::acpi::aml::power_devices::classify_blocks;
use crate::arch::x86_64::acpi::aml::sleep_obj::find_in_blocks;
use crate::arch::x86_64::acpi::error::{AcpiError, AcpiResult};

pub fn init() -> AcpiResult<()> {
    if INITIALIZED.swap(true, Ordering::SeqCst) {
        return Err(AcpiError::AlreadyInitialized);
    }

    let rsdp = find_rsdp().inspect_err(|e| {
        crate::log_warn!("{} ({})", missing::NO_RSDP, e);
    })?;

    let mut registry = TableRegistry::new();

    registry.data.revision = rsdp.base.revision;
    registry.data.oem_id = rsdp.base.oem_id;

    // ACPI 2.0+ firmware must be read through the XSDT (64-bit pointers,
    // tables above 4 GiB). The RSDT is the fallback only when there is no
    // XSDT or it cannot be read (ACPI 6.5, 5.2.5.3; recalled, unverified).
    let mut root = Err(AcpiError::NoRootTable);
    if rsdp.has_xsdt() {
        root = parse_xsdt(&mut registry, rsdp.xsdt_address);
        if let Err(e) = root {
            crate::log_warn!("{} ({})", missing::XSDT_NOT_READ, e);
            registry = TableRegistry::new();
            registry.data.revision = rsdp.base.revision;
            registry.data.oem_id = rsdp.base.oem_id;
        }
    }
    if root.is_err() && rsdp.rsdt_address() != 0 {
        root = parse_rsdt(&mut registry, rsdp.rsdt_address() as u64);
    }
    if let Err(e) = root {
        crate::log_warn!("{} ({})", missing::NO_ROOT, e);
        INITIALIZED.store(false, Ordering::SeqCst);
        return Err(e);
    }

    // Without a FADT that reads, the power button, sleep, reset and the PM
    // timer stay with the firmware (each reader finds no FADT and says so),
    // but the MADT and the other tables are still read: dropping them would
    // leave the machine with no IO-APIC routing and one CPU for no reason.
    if parse_fadt(&mut registry).is_err() {
        crate::log_warn!(
            "[ACPI] no FADT table that reads: the power button, sleep, restart and the power timer stay with the firmware; the other tables are read"
        );
    }
    if !parse_madt(&mut registry) {
        crate::log_warn!("{}", missing::NO_MADT);
    }
    parse_other_tables(&mut registry);

    {
        let mut stats = STATS.write();
        stats.tables_found = registry.tables.len() as u32;
        stats.processors_found = registry.data.processors.len() as u32;
        stats.ioapics_found = registry.data.ioapics.len() as u32;
        stats.overrides_found = registry.data.overrides.len() as u32;
        stats.pcie_segments = registry.data.pcie_segments.len() as u32;

        let mut nodes: alloc::collections::BTreeSet<u32> = alloc::collections::BTreeSet::new();
        for region in &registry.data.numa_regions {
            nodes.insert(region.proximity_domain);
        }
        stats.numa_nodes = nodes.len() as u32;
    }

    *TABLES.write() = Some(registry);

    // \_S5 is read once here, while the heap and the firmware tables are
    // certainly intact: shutdown runs after the zerostate wipe and must not
    // need to allocate or walk AML.
    let (s5, power_devices, thermal_zones) = {
        let blocks = crate::arch::x86_64::acpi::aml::tables::aml_blocks();
        (
            find_in_blocks(blocks.iter().map(|b| b.as_slice()), 5),
            classify_blocks(blocks.iter().map(|b| b.as_slice())),
            crate::arch::x86_64::acpi::aml::thermal_zones::count_blocks(
                blocks.iter().map(|b| b.as_slice()),
            ),
        )
    };
    if s5.is_none() {
        crate::log_warn!("[ACPI] no constant \\_S5 package; soft-off waits on the ACPI capsule");
    }
    if let Some(reg) = TABLES.write().as_mut() {
        reg.data.s5 = s5;
        reg.data.power_devices = power_devices;
        reg.data.thermal_zones = thermal_zones;
    }

    Ok(())
}
