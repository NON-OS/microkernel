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

//! Where a DT_RELA table lies in the image file: its address moved into the
//! file through the PT_LOAD that covers it, and the whole table, DT_RELASZ
//! bytes, inside the file. An offset near 2^64 overflowed the relocation
//! loop sums and aborted the kernel; one past the end was skipped, so the
//! image ran unrelocated. Either refuses the image now.

use crate::elf::errors::ElfError;
use crate::elf::types::{phdr_type, ElfHeader};

use super::parse_header::parse_program_header_at;

/// The file offset of the table at `vaddr`, `size` bytes long, if the table
/// lies whole inside `elf_data`: every `offset + n` for `n <= size` is then
/// at most the length of the file.
pub(super) fn table_offset(
    elf_data: &[u8],
    header: &ElfHeader,
    ph_count: usize,
    vaddr: u64,
    size: u64,
) -> Result<usize, ElfError> {
    let at = vaddr_to_file_offset(elf_data, header, ph_count, vaddr)?;
    let inside = usize::try_from(size)
        .ok()
        .and_then(|n| at.checked_add(n))
        .is_some_and(|end| end <= elf_data.len());
    if inside {
        Ok(at)
    } else {
        Err(ElfError::DynamicSectionError)
    }
}

fn vaddr_to_file_offset(
    elf_data: &[u8],
    header: &ElfHeader,
    ph_count: usize,
    vaddr: u64,
) -> Result<usize, ElfError> {
    for index in 0..ph_count {
        let ph = parse_program_header_at(elf_data, header, index)?;
        let end = ph.p_vaddr.wrapping_add(ph.p_filesz);
        if ph.p_type == phdr_type::PT_LOAD && vaddr >= ph.p_vaddr && vaddr < end {
            // vaddr >= p_vaddr above, so the subtraction cannot underflow; the
            // addition still can (attacker-controlled p_offset), so keep it
            // checked to fail closed rather than abort under overflow-checks.
            return ph
                .p_offset
                .checked_add(vaddr - ph.p_vaddr)
                .and_then(|v| usize::try_from(v).ok())
                .ok_or(ElfError::DynamicSectionError);
        }
    }
    Err(ElfError::DynamicSectionError)
}
