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

//! The ACPI 2.0 extension of the RSDP: its own length, the XSDT address
//! and the checksum over the whole structure.

use core::mem;

use super::rsdp_base::Rsdp;

#[repr(C, packed)]
#[derive(Debug, Clone, Copy)]
pub struct RsdpExtended {
    pub base: Rsdp,
    pub length: u32,
    pub xsdt_address: u64,
    pub extended_checksum: u8,
    pub reserved: [u8; 3],
}

/// The size of the ACPI 2.0 RSDP, the only length the extended checksum covers.
const SIZE: u32 = 36;
const _: () = assert!(mem::size_of::<RsdpExtended>() == SIZE as usize);

/// `sum` plus every byte of `bytes`, modulo 256.
fn add_bytes(mut sum: u8, bytes: &[u8]) -> u8 {
    let mut i = 0;
    while i < bytes.len() {
        sum = sum.wrapping_add(bytes[i]);
        i += 1;
    }
    sum
}

/// `sum` plus the low `width` bytes of `value`, little-endian, modulo 256.
fn add_le(mut sum: u8, value: u64, width: u32) -> u8 {
    let mut i = 0;
    while i < width {
        sum = sum.wrapping_add((value >> (8 * i)) as u8);
        i += 1;
    }
    sum
}

impl RsdpExtended {
    /// Whether the extended checksum holds: the 36 bytes of the table sum to
    /// zero. The structure is a copy read out of firmware memory, so only a
    /// length equal to its own size can be summed here; any other length
    /// fails, and the caller falls back to the v1 part. Summed field by
    /// field in the packed little-endian layout, as `Rsdp::validate_checksum`
    /// does, with no raw pointer.
    pub fn validate_extended_checksum(&self) -> bool {
        if self.length != SIZE {
            return false;
        }
        let base = self.base;
        let (signature, oem_id, reserved) = (base.signature, base.oem_id, self.reserved);
        let mut sum = base.checksum.wrapping_add(base.revision);
        sum = sum.wrapping_add(self.extended_checksum);
        sum = add_bytes(sum, &signature);
        sum = add_bytes(sum, &oem_id);
        sum = add_bytes(sum, &reserved);
        sum = add_le(sum, base.rsdt_address as u64, 4);
        sum = add_le(sum, self.length as u64, 4);
        sum = add_le(sum, self.xsdt_address, 8);
        sum == 0
    }

    pub fn from_rsdp(rsdp: Rsdp) -> Self {
        Self {
            base: rsdp,
            length: mem::size_of::<Rsdp>() as u32,
            xsdt_address: 0,
            extended_checksum: 0,
            reserved: [0; 3],
        }
    }

    pub fn has_xsdt(&self) -> bool {
        self.base.revision >= 2 && self.xsdt_address != 0
    }

    pub fn rsdt_address(&self) -> u32 {
        self.base.rsdt_address
    }
}
