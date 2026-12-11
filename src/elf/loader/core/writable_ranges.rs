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

//! `writable_ranges`: the writable PT_LOAD of the image ranges in link-time
//! addresses, where relocations may write and PT_GNU_RELRO may lie.

use alloc::vec::Vec;

use crate::elf::errors::ElfError;
use crate::elf::types::{phdr_type, ElfHeader};

use super::parse_header::parse_program_header_at;
use super::writable::{collect, Range};

/// The writable PT_LOAD ranges of the image in `elf_data`, in link-time
/// addresses: where a relocation may write, and where PT_GNU_RELRO may lie.
pub(in crate::elf::loader::core) fn writable_ranges(
    elf_data: &[u8],
    header: &ElfHeader,
    ph_count: usize,
) -> Result<Vec<Range>, ElfError> {
    let mut segments = Vec::new();
    for index in 0..ph_count {
        let ph = parse_program_header_at(elf_data, header, index)?;
        if ph.p_type == phdr_type::PT_LOAD && ph.is_writable() {
            segments.push((ph.p_vaddr, ph.p_memsz));
        }
    }
    Ok(collect(segments.into_iter()))
}
