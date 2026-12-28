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

//! AMD-Vi bring-up: map every unit IVRS names, point each at one shared
//! device table in which every requester id is blocked, put each unit in
//! service, then give the devices firmware reserved memory for those ranges
//! alone. All or nothing: a unit that cannot be reached leaves
//! enforcement unclaimed.

use super::devtab::{device_table, read_dte};
use super::domain::device_id;
use super::efr::walks;
use super::enable::enable_unit;
use super::error::AmdViError;
use super::intr_rule::passes_any;
use super::intr_usable::remap_usable;
use super::mmio::Unit;
use super::pte::LEVELS;
use super::regs;
use super::units::{record, set_enforcing, Units};
use crate::arch::x86_64::acpi::parser::other::{amd_iommu_bases, amd_iommu_spans};

/// Returns how many devices were given their reserved memory.
pub(super) fn bring_up() -> Result<usize, AmdViError> {
    let bases = amd_iommu_bases();
    if bases.is_empty() {
        return Err(AmdViError::NotPresent);
    }
    let mut mapped = Units::new();
    for base in bases.iter() {
        let unit = Unit::map(*base).ok_or(AmdViError::RegistersUnmappable)?;
        // Every domain is Mode 4: a unit whose HATS walks fewer is refused.
        let efr = unit.read64(regs::EXT_FEATURE).ok_or(AmdViError::DepthUnsupported)?;
        if !walks(efr, LEVELS) {
            return Err(AmdViError::DepthUnsupported);
        }
        mapped.push(unit).map_err(|_| AmdViError::NotPresent)?;
    }
    let units = record(mapped);
    let table = device_table()?;
    // Every entry refuses interrupts before any unit reads it.
    if (0..=u16::MAX).any(|id| read_dte(id).map_or(true, |e| passes_any(e[2]))) {
        return Err(AmdViError::StrayWriter);
    }

    for (index, unit) in units.iter().enumerate() {
        // SAFETY: `table` is allocated once and never
        // freed, and every entry in it is blocked.
        unsafe { enable_unit(index, unit, table)? };
    }
    // Decided before the units enforce, so no bind ever sees remapping on
    // that a unit without it would leave every message of the device dropped.
    let (ioapics, named) = super::unnamed::named_ioapics();
    super::intr::set_usable(remap_usable(ioapics, named));
    set_enforcing();
    let enumerated = crate::bus::pci::enumerate_devices();
    let pci = enumerated.iter().map(|d| device_id(d.bus, d.device, d.function));
    let named = amd_iommu_spans().into_iter().filter(|s| s.named).map(|s| s.first);
    Ok(super::reserved::give_reserved(pci.chain(named)))
}
