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
