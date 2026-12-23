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

//! Whether the firmware lists an IOMMU: a DMAR table (Intel) or an IVRS
//! table (AMD) in the ACPI root table. It only says which line of setup is
//! locked; the kernel decides about DMA from the unit itself.

use core::ptr::read_unaligned;

const HEADER: usize = 36;
/// More tables than any machine lists, and the longest root table read.
const MOST: usize = 256;

/// Whether one of `signatures` names an IOMMU table.
pub fn names_iommu(mut signatures: impl Iterator<Item = [u8; 4]>) -> bool {
    signatures.any(|s| s == *b"DMAR" || s == *b"IVRS")
}

/// The root table an RSDP points at, and the size of its entries.
pub fn root_of(rsdp: &[u8; 36]) -> Option<(u64, usize)> {
    if rsdp[..8] != *b"RSD PTR " {
        return None;
    }
    let xsdt = u64::from_le_bytes(rsdp[24..32].try_into().ok()?);
    if rsdp[15] >= 2 && xsdt != 0 {
        return Some((xsdt, 8));
    }
    let rsdt = u32::from_le_bytes(rsdp[16..20].try_into().ok()?) as u64;
    (rsdt != 0).then_some((rsdt, 4))
}

/// How many entries of `size` a root table of `length` bytes holds.
pub fn entries(length: u32, size: usize) -> usize {
    (length as usize).saturating_sub(HEADER).checked_div(size).unwrap_or(0).min(MOST)
}

/// `rsdp` is the address the firmware gave in its configuration table, 0
/// for none.
pub(super) fn listed(rsdp: u64) -> bool {
    if rsdp == 0 {
        return false;
    }
    // SAFETY: the RSDP address comes from the configuration table of the
    // firmware, which maps its ACPI tables while boot services run. A
    // revision below 2 is 20 bytes long and sits in a page the firmware
    // keeps for tables; the 16 after it are read and not used.
    let raw = unsafe { read_unaligned(rsdp as *const [u8; 36]) };
    let Some((root, size)) = root_of(&raw) else { return false };
    // SAFETY: the root table the RSDP names, mapped as above; its length
    // field is inside the header every ACPI table starts with.
    let length = unsafe { read_unaligned((root + 4) as *const u32) };
    names_iommu((0..entries(length, size)).filter_map(|i| {
        let at = root + (HEADER + i * size) as u64;
        // SAFETY: entry `i` is inside the length the root table states.
        let table = unsafe {
            if size == 8 {
                read_unaligned(at as *const u64)
            } else {
                read_unaligned(at as *const u32) as u64
            }
        };
        // SAFETY: a table listed by the root table starts with its four
        // byte signature; a zero entry is skipped.
        (table != 0).then(|| unsafe { read_unaligned(table as *const [u8; 4]) })
    }))
}
