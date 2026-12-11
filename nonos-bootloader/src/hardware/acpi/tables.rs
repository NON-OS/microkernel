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

#[repr(C, packed)]
pub struct AcpiSdtHeader {
    pub signature: [u8; 4],
    pub length: u32,
    pub revision: u8,
    pub checksum: u8,
    pub oem_id: [u8; 6],
    pub oem_table_id: [u8; 8],
    pub oem_revision: u32,
    pub creator_id: u32,
    pub creator_revision: u32,
}

impl AcpiSdtHeader {
    /// Whether the bytes of the table sum to zero.
    ///
    /// # Safety
    /// `self` is a header in place in the table of the firmware, with the
    /// `length` bytes it names mapped behind it: never a copy.
    pub unsafe fn validate(&self) -> bool {
        let len = self.length as usize;
        if len < core::mem::size_of::<Self>() {
            return false;
        }
        // SAFETY: the contract of this fn: `self` is in place in the firmware
        // table with `len` bytes mapped behind it, `len` at least the header.
        let bytes = unsafe { core::slice::from_raw_parts(self as *const _ as *const u8, len) };
        bytes.iter().fold(0u8, |acc, &b| acc.wrapping_add(b)) == 0
    }
}
