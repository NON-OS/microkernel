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

//! `populate_page`: backs one page of a segment in the target address
//! space with a fresh frame holding the source bytes at an offset and
//! zeros elsewhere, filled before it is mapped.

use crate::elf::errors::ElfError;
use crate::memory::addr::VirtAddr;
use crate::memory::asid_store::fill_frame;
use crate::memory::frame_alloc::{self, FramePromise};
use crate::memory::paging::manager::map_page_fresh_in_asid;
use crate::memory::paging::types::PagePermissions;

const PAGE: usize = 4096;

/// Back `page_va` in `target_asid` with a fresh frame of the promise of
/// the load, holding `src` at `dst_off` and zeros elsewhere. The frame is
/// filled before it is mapped, through `fill_frame`, which refuses bytes
/// that would leave it; the caller clamp to the page is no longer the only
/// bound on the copy.
pub(super) fn populate_page(
    target_asid: u32,
    page_va: VirtAddr,
    perms: PagePermissions,
    dst_off: usize,
    src: &[u8],
    promise: &mut FramePromise,
) -> Result<(), ElfError> {
    if dst_off >= PAGE {
        return Err(ElfError::MemoryAllocationFailed);
    }
    let len = src.len().min(PAGE - dst_off);
    let frame = promise.frame().ok_or(ElfError::MemoryAllocationFailed)?;
    if fill_frame(frame, dst_off, &src[..len]).is_err()
        || map_page_fresh_in_asid(target_asid, page_va, frame, perms).is_err()
    {
        frame_alloc::deallocate_frame(frame).map_err(|_| ElfError::MemoryAllocationFailed)?;
        return Err(ElfError::MemoryAllocationFailed);
    }
    Ok(())
}
