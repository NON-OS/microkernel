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

use crate::elf::errors::ElfError;
use crate::elf::types::{phdr_type, ElfHeader};
use crate::memory::addr::VirtAddr;
use crate::memory::asid_store::store_word_in_asid;

use super::parse_header::parse_program_header_at;
use super::writable::covers;
use super::writable_ranges::writable_ranges;

const DT_RELA: u64 = 7;
const DT_RELASZ: u64 = 8;
/// The "adjust by load base" relocation, the only kind a capsule carries and
/// the only kind applied here. The number is architecture specific, and
/// treating another architecture as unknown skips every entry silently,
/// which leaves the GOT full of zeros and faults the capsule on its first
/// indirect call rather than reporting anything.
#[cfg(target_arch = "x86_64")]
pub(crate) const R_NATIVE_RELATIVE: u64 = 8;
#[cfg(target_arch = "aarch64")]
pub(crate) const R_NATIVE_RELATIVE: u64 = 1027;
#[cfg(target_arch = "riscv64")]
pub(crate) const R_NATIVE_RELATIVE: u64 = 3;
const DYN_ENTRY: usize = 16;
const RELA_ENTRY: usize = 24;
const RELA_WRITE_SIZE: u64 = 8;

fn rd_u64(bytes: &[u8], off: usize) -> u64 {
    let mut b = [0u8; 8];
    b.copy_from_slice(&bytes[off..off + 8]);
    u64::from_le_bytes(b)
}

pub(in crate::elf::loader::core) fn apply_relative_relocations(
    elf_data: &[u8],
    header: &ElfHeader,
    ph_count: usize,
    base_addr: VirtAddr,
    target_asid: u32,
) -> Result<(), ElfError> {
    let mut rela_vaddr: Option<u64> = None;
    let mut rela_size = 0u64;
    for index in 0..ph_count {
        let ph = parse_program_header_at(elf_data, header, index)?;
        if ph.p_type != phdr_type::PT_DYNAMIC {
            continue;
        }
        let mut off = ph.p_offset as usize;
        let end = off.saturating_add(ph.p_filesz as usize).min(elf_data.len());
        // checked_add: a hostile p_offset near usize::MAX would overflow this
        // sum and abort the kernel under release overflow-checks; fail the loop
        // cleanly instead.
        while off.checked_add(DYN_ENTRY).is_some_and(|e| e <= end) {
            match rd_u64(elf_data, off) {
                DT_RELA => rela_vaddr = Some(rd_u64(elf_data, off + 8)),
                DT_RELASZ => rela_size = rd_u64(elf_data, off + 8),
                0 => break,
                _ => {}
            }
            off += DYN_ENTRY;
        }
    }
    let Some(rela_vaddr) = rela_vaddr else { return Ok(()) };
    let file_off = vaddr_to_file_offset(elf_data, header, ph_count, rela_vaddr)?;
    // Every header parsed in the scan above, so collecting them cannot fail
    // where the per-entry check would not have.
    let writable = writable_ranges(elf_data, header, ph_count)?;
    let mut at = 0usize;
    while at + RELA_ENTRY <= rela_size as usize && file_off + at + RELA_ENTRY <= elf_data.len() {
        /*
         * One entry per pass, and a large image has tens of thousands, all
         * with interrupts masked. The translation below is taken after this
         * point, so none is carried across it.
         */
        crate::smp::serve_shootdowns();
        let entry = file_off + at;
        let r_offset = rd_u64(elf_data, entry);
        let r_info = rd_u64(elf_data, entry + 8);
        let r_addend = rd_u64(elf_data, entry + 16);
        at += RELA_ENTRY;
        if r_info & 0xffff_ffff != R_NATIVE_RELATIVE {
            continue;
        }
        /*
         * The place is eight aligned bytes inside a writable segment, as the
         * aarch64 boot relocator requires (arch/aarch64/boot/relocate/
         * apply.rs:49). An aligned word lies in one page, and the store below
         * translates that page and writes its frame alone: a place at the
         * last bytes of a page once wrote into the physically next frame,
         * often the page table populate_page allocated after it
         * (NKA-2026-020).
         */
        if !r_offset.is_multiple_of(RELA_WRITE_SIZE)
            || !covers(&writable, r_offset, RELA_WRITE_SIZE)
        {
            return Err(ElfError::RelocationFailed);
        }
        // The place as it lands, checked: a wrap refuses, and the store checks
        // the alignment of the landed address, those of not only r_offset.
        let va = base_addr.as_u64().checked_add(r_offset).ok_or(ElfError::RelocationFailed)?;
        let value = base_addr.as_u64().wrapping_add(r_addend);
        store_word_in_asid(target_asid, va, value).map_err(|_| ElfError::RelocationFailed)?;
    }
    Ok(())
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
