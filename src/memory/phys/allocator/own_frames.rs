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

//! Frames inside the managed span that are not the allocator to give:
//! its own bitmap and those of the kernel image, the bootstrap heap the bitmap
//! is allocated from among them. The normal boot reserves them through the
//! loader map; the fallback spans and the aarch64 and riscv64 entries
//! have no map, so phys_init reserves them itself, by translating their
//! virtual pages through the page tables the kernel runs on.

extern crate alloc;
use alloc::vec::Vec;

use super::super::constants::PAGE_SIZE_U64;
use crate::memory::addr::VirtAddr;

/// The physical frame of every page of `[start, start + len)`; None when a
/// page does not translate.
fn frames_of(start: u64, len: u64) -> Option<Vec<u64>> {
    let first = start & !(PAGE_SIZE_U64 - 1);
    let end = start.checked_add(len)?;
    let mut out = Vec::new();
    let mut va = first;
    while va < end {
        let pa = crate::memory::paging::translate_address(VirtAddr::new(va))?;
        out.push(pa.as_u64() & !(PAGE_SIZE_U64 - 1));
        va += PAGE_SIZE_U64;
    }
    Some(out)
}

/// The frames of the bitmap at `bitmap` (`bytes` long) and of the kernel
/// image. None when a bitmap page does not translate: the allocator could
/// then hand out the frame it keeps its own state in, so it is refused.
/// An image page that does not translate is not backed and is skipped.
pub(super) fn own_frames(bitmap: *const u8, bytes: usize) -> Option<Vec<u64>> {
    let mut out = frames_of(bitmap as u64, bytes as u64)?;
    let (lo, hi) = (crate::memory::layout::kernel_start(), crate::memory::layout::kernel_end());
    let mut va = lo & !(PAGE_SIZE_U64 - 1);
    while va < hi {
        if let Some(pa) = crate::memory::paging::translate_address(VirtAddr::new(va)) {
            out.push(pa.as_u64() & !(PAGE_SIZE_U64 - 1));
        }
        va += PAGE_SIZE_U64;
    }
    out.sort_unstable();
    out.dedup();
    Some(out)
}
