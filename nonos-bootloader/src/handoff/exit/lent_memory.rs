// NØNOS Operating System
// Copyright (C) 2026 NØNOS Contributors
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

//! Whether the firmware set the memory of a framebuffer apart: every byte in
//! what its map calls reserved or ACPI NVS, never in memory the kernel hands
//! out and never in MMIO. Pure.

/// Memory types as UEFI numbers them.
const RESERVED: u32 = 0;
const ACPI_NVS: u32 = 10;

/// Whether `[base, base + len)` lies whole in such memory. `regions` are the
/// start, end and type of the map, in any order.
pub fn lent(regions: impl Iterator<Item = (u64, u64, u32)> + Clone, base: u64, len: u64) -> bool {
    let Some(end) = base.checked_add(len).filter(|_| len != 0) else { return false };
    let mut at = base;
    while at < end {
        let holds =
            |r: &(u64, u64, u32)| r.0 <= at && at < r.1 && matches!(r.2, RESERVED | ACPI_NVS);
        let Some(next) = regions.clone().filter(holds).map(|r| r.1).max() else { return false };
        at = next;
    }
    true
}
