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

//! `numa_domains`: the sorted, distinct proximity domains of the SRAT
//! memory regions.

use alloc::vec::Vec;

use crate::arch::x86_64::acpi::parser;

pub fn numa_domains() -> Vec<u32> {
    let mut domains = Vec::new();
    for region in parser::numa_regions() {
        if !domains.contains(&region.proximity_domain) {
            domains.push(region.proximity_domain);
        }
    }
    domains.sort();
    domains
}
