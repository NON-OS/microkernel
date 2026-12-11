// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU Affero General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
// GNU Affero General Public License for more details.
// You should have received a copy of the GNU Affero General Public License
// along with this program. If not, see <https://www.gnu.org/licenses/>.

//! `parse_elf_header`: reads the `repr(C)` `ElfHeader` unaligned from the
//! start of the image, refusing a file shorter than the header.

use crate::elf::errors::ElfError;
use crate::elf::types::ElfHeader;
use core::ptr;

pub(crate) fn parse_elf_header(elf_data: &[u8]) -> Result<ElfHeader, ElfError> {
    if elf_data.len() < ElfHeader::SIZE {
        return Err(ElfError::FileTooSmall);
    }
    const { assert!(core::mem::size_of::<ElfHeader>() == ElfHeader::SIZE) };
    // SAFETY: `elf_data` holds at least SIZE bytes (checked above), the size
    // of the repr(C) ElfHeader; it is all integers, so any bytes are a
    // valid value, and read_unaligned needs no alignment.
    unsafe { Ok(ptr::read_unaligned(elf_data.as_ptr() as *const ElfHeader)) }
}
