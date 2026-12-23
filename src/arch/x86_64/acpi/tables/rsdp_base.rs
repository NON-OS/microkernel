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

//! The ACPI 1.0 Root System Description Pointer and where firmware may put
//! it: the EBDA pointer and the BIOS ROM range searched on 16-byte steps.

pub const RSDP_SIGNATURE: [u8; 8] = *b"RSD PTR ";
pub const RSDP_ALIGNMENT: usize = 16;
pub const EBDA_PTR_ADDR: usize = 0x040E;
pub const BIOS_ROM_START: usize = 0xE0000;
pub const BIOS_ROM_SIZE: usize = 0x20000;

#[repr(C, packed)]
#[derive(Debug, Clone, Copy)]
pub struct Rsdp {
    pub signature: [u8; 8],
    pub checksum: u8,
    pub oem_id: [u8; 6],
    pub revision: u8,
    pub rsdt_address: u32,
}

impl Rsdp {
    /// The 20 bytes sum to zero. Summed field by field, in the packed
    /// little-endian layout the table has in memory, rather than read back
    /// through a raw pointer, which the extraction does not translate.
    pub fn validate_checksum(&self) -> bool {
        let (signature, oem_id, rsdt) = (self.signature, self.oem_id, self.rsdt_address);
        let mut sum = self.checksum.wrapping_add(self.revision);
        let mut i = 0;
        while i < 8 {
            sum = sum.wrapping_add(signature[i]);
            i += 1;
        }
        i = 0;
        while i < 6 {
            sum = sum.wrapping_add(oem_id[i]);
            i += 1;
        }
        i = 0;
        while i < 4 {
            sum = sum.wrapping_add((rsdt >> (8 * i)) as u8);
            i += 1;
        }
        sum == 0
    }

    pub fn is_acpi2(&self) -> bool {
        self.revision >= 2
    }
}
