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

//! `map_image`: maps every PT_LOAD of an image into the target address
//! space, first refusing images whose PT_LOADs share a page, which would
//! orphan a frame.

use alloc::vec::Vec;

use crate::elf::errors::ElfError;
use crate::elf::types::{phdr_type, ElfHeader};
use crate::memory::addr::VirtAddr;
use crate::memory::frame_alloc::FramePromise;

use super::load_segment::load_segment;
use super::parse_header::parse_program_header_at;

const PAGE: u64 = 4096;

/// Map every PT_LOAD of the image into `target_asid`, after refusing an
/// image whose PT_LOADs share a page.
///
/// The pages of each segment get fresh frames, and the mapper replaces a leaf
/// that is already present without freeing its frame
/// (memory/paging/manager/mapping/install_in_asid.rs). A second segment on a
/// page the first one mapped therefore orphaned the first frame: no table
/// reaches it, so the teardown on exit cannot free it, and a capsule that is
/// restarted leaked a frame per shared page per spawn. lld puts every
/// segment on pages of its own, so a shared page is refused before anything
/// is mapped.
pub(in crate::elf::loader::core) fn map_image(
    elf_data: &[u8],
    header: &ElfHeader,
    ph_count: usize,
    base_addr: VirtAddr,
    target_asid: u32,
) -> Result<(), ElfError> {
    let mut spans = Vec::new();
    for index in 0..ph_count {
        let ph = parse_program_header_at(elf_data, header, index)?;
        if ph.p_type == phdr_type::PT_LOAD {
            if let Some(span) = pages_of(ph.p_vaddr, ph.p_memsz)? {
                spans.push(span);
            }
        }
    }
    spans.sort_unstable();
    if spans.windows(2).any(|pair| pair[1].0 < pair[0].1) {
        return Err(ElfError::InvalidAddress);
    }
    // The spans do not overlap, so their sum is the frames the load takes.
    let pages = spans.iter().map(|(start, end)| (end - start) / PAGE).sum::<u64>();
    let free = crate::memory::frame_alloc::total_free_frames() as u64;
    if !super::image_pages::image_admitted(pages, free) {
        return Err(ElfError::MemoryAllocationFailed);
    }
    /*
     * The count read above is a snapshot: a stage claim, which takes its
     * run in holds of its own, could pass on the same frames. The promise
     * sets them aside in the hold that checks them, and every page frame
     * comes off it; what the load leaves is given back on every path.
     */
    let pages = usize::try_from(pages).map_err(|_| ElfError::MemoryAllocationFailed)?;
    let reserve = usize::try_from(super::image_pages::FRAME_RESERVE)
        .map_err(|_| ElfError::MemoryAllocationFailed)?;
    let mut promise = FramePromise::new(pages, reserve).ok_or(ElfError::MemoryAllocationFailed)?;
    for index in 0..ph_count {
        let ph = parse_program_header_at(elf_data, header, index)?;
        if ph.p_type == phdr_type::PT_LOAD {
            load_segment(elf_data, &ph, base_addr, target_asid, &mut promise)?;
        }
    }
    Ok(())
}

/// The pages `[start, end)` the loader maps for a segment at `vaddr`
/// spanning `memsz`, in link-time addresses, as load_segment/plan.rs counts
/// them: from the page holding `vaddr` through the page holding its last
/// byte. None when the segment maps no page.
fn pages_of(vaddr: u64, memsz: u64) -> Result<Option<(u64, u64)>, ElfError> {
    let start = vaddr & !(PAGE - 1);
    let total = (vaddr - start).checked_add(memsz).ok_or(ElfError::AddressOverflow)?;
    if total == 0 {
        return Ok(None);
    }
    let len = total.checked_add(PAGE - 1).ok_or(ElfError::AddressOverflow)? & !(PAGE - 1);
    let end = start.checked_add(len).ok_or(ElfError::AddressOverflow)?;
    Ok(Some((start, end)))
}
