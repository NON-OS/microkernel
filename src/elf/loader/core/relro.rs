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

//! `enforce_relro`: after relocation, drops write access on the image
//! one PT_GNU_RELRO span, which must lie in pages of one writable PT_LOAD.

use crate::elf::errors::ElfError;
use crate::elf::types::{phdr_type, ElfHeader};
use crate::memory::addr::VirtAddr;
use crate::memory::paging::manager::api::{map_page_in_asid, translate_in_asid};
use crate::memory::paging::types::PagePermissions;

use super::parse_header::parse_program_header_at;
use super::writable::{covers, Range};
use super::writable_ranges::writable_ranges;

const PAGE: u64 = 4096;

/*
 * Drop the write bit on the PT_GNU_RELRO span (.data.rel.ro + .got) after
 * relocations are applied, so a capsule cannot mutate its own GOT/relro
 * after load. A write into the span then faults instead of corrupting a
 * relocated pointer.
 *
 * The span is the image: one PT_GNU_RELRO at most, every page of it a
 * page of one writable PT_LOAD, which the loader has just mapped. The walk is
 * then no longer than the load of the segment was. An unchecked span once
 * walked up to 2^47 bytes of address space under the global loader lock and
 * remapped read only whatever it found there, pages the image does not own
 * included (NKA-2026-021).
 */
pub(in crate::elf::loader::core) fn enforce_relro(
    elf_data: &[u8],
    header: &ElfHeader,
    ph_count: usize,
    base_addr: VirtAddr,
    target_asid: u32,
) -> Result<(), ElfError> {
    let writable = writable_ranges(elf_data, header, ph_count)?;
    let ro = PagePermissions::READ | PagePermissions::USER;
    let mut seen = false;
    for index in 0..ph_count {
        let ph = parse_program_header_at(elf_data, header, index)?;
        if ph.p_type != phdr_type::PT_GNU_RELRO {
            continue;
        }
        if seen || !pages_in_segment(&writable, ph.p_vaddr, ph.p_memsz) {
            return Err(ElfError::RelocationFailed);
        }
        seen = true;
        let lo = base_addr.as_u64().checked_add(ph.p_vaddr).ok_or(ElfError::AddressOverflow)?;
        let hi = lo.checked_add(ph.p_memsz).ok_or(ElfError::AddressOverflow)?;
        let mut va = lo & !(PAGE - 1);
        while va < hi {
            // A page at a time with interrupts masked, as load_segment maps.
            crate::smp::serve_shootdowns();
            if let Some(pa) = translate_in_asid(target_asid, VirtAddr::new(va)) {
                map_page_in_asid(target_asid, VirtAddr::new(va), pa, ro)
                    .map_err(|_| ElfError::RelocationFailed)?;
            }
            va += PAGE;
        }
        // MkMprotect never makes the span writable again: noted with the
        // space, it goes when the space does.
        if !crate::memory::paging::manager::api::note_relro_in_asid(
            target_asid,
            lo & !(PAGE - 1),
            hi,
        ) {
            return Err(ElfError::RelocationFailed);
        }
    }
    Ok(())
}

/// Whether every page that `[vaddr, vaddr + memsz)` touches is a page of one
/// writable segment. A linker may round the end of PT_GNU_RELRO up to a page
/// boundary past the p_memsz of its segment, and that page is still the
/// segment last; so the span is checked up to the first byte of its last
/// page, which a rounded end still lies in.
fn pages_in_segment(writable: &[Range], vaddr: u64, memsz: u64) -> bool {
    if memsz == 0 {
        return covers(writable, vaddr, 0);
    }
    let Some(last) = vaddr.checked_add(memsz - 1) else {
        return false;
    };
    let last_page = last & !(PAGE - 1);
    let through = last_page.max(vaddr) - vaddr + 1;
    covers(writable, vaddr, through)
}
