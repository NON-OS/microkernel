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

//! `AcpiData` queries: processor counts, the BSP APIC id and the NUMA node of
//! an address.

use super::acpi_data_struct::AcpiData;

impl AcpiData {
    pub fn processor_count(&self) -> usize {
        self.processors.len()
    }

    pub fn enabled_processor_count(&self) -> usize {
        self.processors.iter().filter(|p| p.enabled).count()
    }

    pub fn bsp_apic_id(&self) -> Option<u32> {
        self.processors.first().map(|p| p.apic_id)
    }

    pub fn find_numa_node(&self, addr: u64) -> Option<u32> {
        self.numa_regions.iter().find(|r| r.contains(addr)).map(|r| r.proximity_domain)
    }
}
