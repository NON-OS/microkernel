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

//! The bytes of a table by signature, refused unless they carry the
//! signature asked for, their own length and a checksum that sums to zero,
//! so no parser reads a table firmware did not write as it is.

use super::super::state::TableRegistry;
use crate::arch::x86_64::acpi::tables::{SdtHeader, MAX_TABLE_BYTES};

pub(super) fn bytes(registry: &TableRegistry, sig: &[u8; 4]) -> Option<&'static [u8]> {
    let phys = *registry.tables.get(&u32::from_le_bytes(*sig))?;
    let addr = super::super::phys::directmap(phys)?;
    // SAFETY: the directmap covers what firmware published, and the slice
    // reaches no further than the length its header declares, bounded.
    let table = unsafe {
        let len = core::ptr::read_volatile(addr as *const SdtHeader).length;
        let len = u64::from(len).min(MAX_TABLE_BYTES) as usize;
        core::slice::from_raw_parts(addr as *const u8, len)
    };
    match crate::hardware::broker::acpi::verify_table(table, *sig) {
        Ok(()) => Some(table),
        Err(e) => {
            let name = core::str::from_utf8(sig).unwrap_or("????");
            crate::log_warn!("[ACPI] {} refused, not read: {:?}", name, e);
            None
        }
    }
}
