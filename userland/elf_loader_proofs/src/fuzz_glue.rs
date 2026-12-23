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

//! The relocation pass run on any bytes, for the fuzz target `relocate`:
//! one data page mapped writable at the image's data address, the bytes read
//! as an ELF as the loader reads them, and the RELATIVE relocations applied.
//! What the pass wrote is handed back, with each word it was allowed to
//! write and the value it may hold there: a RELATIVE entry of the file
//! naming that offset, and its load base plus addend.

use super::parse_header::parse_elf_header;
use super::relocate::apply_relative_relocations;
use crate::elf_image::DATA;
use crate::memory::addr::VirtAddr;
use crate::memory::paging::types::PagePermissions;
use crate::phys;

const ASID: u32 = 4;
const BASE: u64 = 0x40_0000;
const RELATIVE: u64 = 8;

/// The data page after the pass over `bytes`, and each (page offset, value)
/// a RELATIVE entry anywhere in the file names; None when the bytes are no
/// ELF header the loader takes.
pub fn relocate_any(bytes: &[u8]) -> Option<(bool, Vec<u8>, Vec<(usize, u64)>)> {
    let header = parse_elf_header(bytes).ok()?;
    let count = usize::from(header.e_phnum);
    phys::boot(4);
    let rw = PagePermissions::READ | PagePermissions::WRITE | PagePermissions::USER;
    phys::map(ASID, BASE + DATA, 0, rw);
    let done = apply_relative_relocations(bytes, &header, count, VirtAddr::new(BASE), ASID).is_ok();
    let named = bytes
        .windows(24)
        .filter(|e| u64::from_le_bytes(e[8..16].try_into().unwrap()) & 0xffff_ffff == RELATIVE)
        .filter_map(|e| {
            let at = u64::from_le_bytes(e[..8].try_into().unwrap()).checked_sub(DATA)?;
            let addend = u64::from_le_bytes(e[16..24].try_into().unwrap());
            (at <= 4096 - 8).then_some((at as usize, BASE.wrapping_add(addend)))
        })
        .collect();
    Some((done, phys::frame(0), named))
}
