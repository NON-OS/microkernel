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

//! `load_segment`: refuses a writable and executable segment, plans the
//! segment, keeps it out of the broker device windows and maps and
//! fills each of its pages in the target address space.

use crate::elf::errors::ElfError;
use crate::elf::types::ProgramHeader;
use crate::memory::addr::VirtAddr;
use crate::memory::frame_alloc::FramePromise;

use super::plan;
use super::populate_page::populate_page;
use super::pte_flags::pte_perms_from_phdr;
use super::source;

pub(in crate::elf::loader::core) fn load_segment(
    elf_data: &[u8],
    header: &ProgramHeader,
    base_addr: VirtAddr,
    target_asid: u32,
    promise: &mut FramePromise,
) -> Result<(), ElfError> {
    // A segment the capsule could both write and run would let it run what
    // it writes, past the attestation of the bytes it was loaded from. lld
    // never emits one for a capsule; an image that carries one is refused
    // before any of its pages is mapped.
    if header.is_writable() && header.is_executable() {
        return Err(ElfError::WXViolation);
    }
    let plan = plan::build(elf_data, header, base_addr)?;
    // No segment page in the device windows of the broker, which teardown leaves
    // to the broker by address (NKA-2026-041).
    let span = (plan.pages as u64).checked_mul(4096).ok_or(ElfError::AddressOverflow)?;
    if crate::hardware::broker::touches_device_window(plan.aligned_start, span) {
        return Err(ElfError::InvalidAddress);
    }
    let perms = pte_perms_from_phdr(header);
    let file_bytes = &elf_data[plan.file_offset..plan.file_end];
    for page_index in 0..plan.pages {
        /*
         * A segment is copied a page at a time with interrupts masked, and an
         * image is megabytes. Answer TLB shootdowns between pages: nothing
         * is held here but the kernel copy of the image, and the next
         * page frame is not mapped yet.
         */
        crate::smp::serve_shootdowns();
        let copy = source::page(file_bytes, &plan, page_index)?;
        populate_page(target_asid, copy.page_va, perms, copy.dst_off, copy.src, promise)?;
    }
    Ok(())
}
