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

//! Whether a range lies wholly in memory the map calls RAM or reserved,
//! never over MMIO, port space or unusable memory, so a scanout mapped one
//! to one for its display can only ever name memory.

use super::memory::memory_type as t;

/// The memory types a scanout may lie in.
pub const fn memory(kind: u32) -> bool {
    matches!(
        kind,
        t::RESERVED
            | t::LOADER_CODE
            | t::LOADER_DATA
            | t::BOOT_SERVICES_CODE
            | t::BOOT_SERVICES_DATA
            | t::RUNTIME_SERVICES_CODE
            | t::RUNTIME_SERVICES_DATA
            | t::CONVENTIONAL
            | t::ACPI_RECLAIM
            | t::ACPI_NVS
            | t::PERSISTENT
    )
}

/// Whether `[base, base + len)` is covered by regions `[start, end)` that
/// are memory, in any order and touching end to start. An empty or
/// overflowing range is not.
pub fn covered<I>(regions: I, base: u64, len: u64) -> bool
where
    I: Iterator<Item = (u64, u64, bool)> + Clone,
{
    let Some(end) = base.checked_add(len).filter(|_| len != 0) else {
        return false;
    };
    let mut at = base;
    while at < end {
        let next = regions.clone().filter(|r| r.2 && r.0 <= at && at < r.1).map(|r| r.1).max();
        match next {
            Some(n) => at = n,
            None => return false,
        }
    }
    true
}
