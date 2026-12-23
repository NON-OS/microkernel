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
//! so no parser reads a table firmware did not write as it is. A table
//! listed but refused is said on serial, whatever the reason.

use super::super::state::TableRegistry;
use crate::arch::x86_64::acpi::tables::{SdtHeader, MAX_TABLE_BYTES};
use crate::hardware::broker::acpi::TableError;

pub(super) fn bytes(registry: &TableRegistry, sig: &[u8; 4]) -> Option<&'static [u8]> {
    let phys = *registry.tables.get(&u32::from_le_bytes(*sig))?;
    let addr = super::super::phys::directmap(phys).or_else(|| {
        crate::log_warn!("[ACPI] {} refused, not read: {}", name(sig), said(TableError::Unmapped));
        None
    })?;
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
            crate::log_warn!("[ACPI] {} refused, not read: {}", name(sig), said(e));
            None
        }
    }
}

/// Why a table is refused, in plain words.
fn said(e: TableError) -> &'static str {
    match e {
        TableError::Absent => "it is not listed",
        TableError::Unmapped => "it is not mapped",
        TableError::Memory => "it lies outside firmware memory",
        TableError::Length => "its length does not match its header",
        TableError::Signature => "the bytes there carry another name",
        TableError::Checksum => "its bytes do not add up (a bad checksum)",
    }
}

fn name(sig: &[u8; 4]) -> &str {
    core::str::from_utf8(sig).unwrap_or("????")
}
