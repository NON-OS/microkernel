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

//! `parse_rsdt`: validates the RSDT (warning on a bad checksum) and
//! registers each 32-bit table pointer it lists.

use super::state::TableRegistry;
use crate::arch::x86_64::acpi::error::{AcpiError, AcpiResult};
use crate::arch::x86_64::acpi::tables::{
    sdt_entry_count, SdtHeader, MAX_TABLE_BYTES, SIG_RSDT, SIG_SSDT,
};
use core::{mem, ptr};

pub fn parse_rsdt(registry: &mut TableRegistry, addr: u64) -> AcpiResult<()> {
    let (addr, header) = super::phys::mapped_table(addr).ok_or(AcpiError::InvalidRsdtSignature)?;
    if header.signature != SIG_RSDT {
        return Err(AcpiError::InvalidRsdtSignature);
    }
    // SAFETY: mapped_table checked the table declared length lies in the
    // direct map, and the checksum reads exactly that many bytes.
    if !unsafe { header.validate_checksum(addr as *const u8) } {
        // A bad root table sum is warned of and the table kept: firmware
        // that edits tables at boot without fixing the sum ships, and
        // refusing the root table would lose every other table with it.
        crate::log_warn!(
            "[ACPI] RSDT checksum mismatch, using it anyway{}",
            super::other::missing::BAD_SUM_KEPT
        );
    }
    // A length past the ceiling every walk keeps to is a lie, and is
    // walked only that far.
    let length = (header.length as u64).min(MAX_TABLE_BYTES) as usize;
    let entry_count = sdt_entry_count(length, mem::size_of::<SdtHeader>(), 4);
    let entries = (addr as usize + mem::size_of::<SdtHeader>()) as *const u32;
    for i in 0..entry_count {
        // SAFETY: entry i ends within the length of the table (sdt_entry_count),
        // which mapped_table found in the direct map. Entries need not be
        // aligned (a table may start at any byte), so the read is unaligned.
        let entry_addr = unsafe { ptr::read_unaligned(entries.add(i)) } as u64;
        if entry_addr == 0 {
            continue;
        }
        if let Some(table_header) = super::phys::mapped_header(entry_addr) {
            if table_header.signature == SIG_SSDT {
                registry.ssdt_addresses.push(entry_addr);
            }
            registry.tables.insert(table_header.signature, entry_addr);
        }
    }
    Ok(())
}
