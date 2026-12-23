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

//! SRAT read once at boot through the one pure decoder (`srat_entry`):
//! each processor's proximity domain, the memory ranges by domain, and
//! the Generic Initiators (`numa_extra`). GICC entries are an Arm
//! machine's processors, and nothing on x86.

use super::super::state::TableRegistry;
use super::raw_table::bytes;
use super::srat_entry::{entries, SratEntry};
use crate::arch::x86_64::acpi::data::NumaMemoryRegion;

pub fn parse_srat(registry: &mut TableRegistry) {
    let Some(table) = bytes(registry, b"SRAT") else { return };
    for e in entries(table) {
        apply(registry, e);
    }
}

fn apply(registry: &mut TableRegistry, e: SratEntry) {
    match e {
        SratEntry::Apic { apic_id, domain } => {
            let found = registry.data.processors.iter_mut().find(|p| p.apic_id == apic_id);
            if let Some(p) = found {
                p.proximity_domain = domain;
            }
        }
        SratEntry::Memory { domain, base, len, hot_pluggable, non_volatile } => {
            registry.data.numa_regions.push(NumaMemoryRegion {
                base,
                length: len,
                proximity_domain: domain,
                hot_pluggable,
                non_volatile,
            });
        }
        SratEntry::Initiator { domain, handle } => super::numa_extra::add_initiator(domain, handle),
        SratEntry::Gicc { .. } => {}
    }
}
