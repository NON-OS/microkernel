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

//! `entry_point`: `e_entry` moved by the load base for a PIE, refusing
//! the image when the entry lies outside every executable PT_LOAD or the
//! addition overflows.

use crate::elf::errors::ElfError;
use crate::elf::types::{phdr_type, ElfHeader};
use crate::memory::addr::VirtAddr;

use super::parse_header::parse_program_header_at;

/// The address the image starts at: `e_entry`, moved by the load base when
/// the image is position independent.
///
/// `e_entry` must lie inside an executable PT_LOAD, and the move by the base
/// must not overflow. Either check failing refuses the image. Before this
/// check the move was a plain add, and with overflow checks on and panic set
/// to abort, an `e_entry` near 2^64 halted the kernel at spawn
/// (NKA-2026-021).
pub(in crate::elf::loader::core) fn entry_point(
    elf_data: &[u8],
    header: &ElfHeader,
    ph_count: usize,
    base_addr: VirtAddr,
) -> Result<VirtAddr, ElfError> {
    let entry = header.e_entry;
    let mut inside = false;
    for index in 0..ph_count {
        let ph = parse_program_header_at(elf_data, header, index)?;
        if ph.p_type != phdr_type::PT_LOAD || !ph.is_executable() {
            continue;
        }
        if entry >= ph.p_vaddr && ph.p_vaddr.checked_add(ph.p_memsz).is_some_and(|end| entry < end)
        {
            inside = true;
            break;
        }
    }
    if !inside {
        return Err(ElfError::InvalidAddress);
    }
    if !header.is_pie() {
        return Ok(VirtAddr::new(entry));
    }
    base_addr.as_u64().checked_add(entry).map(VirtAddr::new).ok_or(ElfError::AddressOverflow)
}
