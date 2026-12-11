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
//! is allocated from among them. The x86_64 boot keeps them out through
//! the map of the loader as well; the aarch64 and riscv64 entries have no such
//! map, so phys_init reserves them itself, by translating their virtual
//! pages through the page tables the kernel runs on.

extern crate alloc;
use alloc::vec::Vec;

use super::own_frames_of::frames_in;
use crate::memory::addr::VirtAddr;

/// The frames of the bitmap at `bitmap` (`bytes` long) and of the kernel
/// image. None when a bitmap page does not translate: the allocator could
/// then hand out the frame it keeps its own state in, so it is refused.
pub(super) fn own_frames(bitmap: *const u8, bytes: usize) -> Option<Vec<u64>> {
    let image = (crate::memory::layout::kernel_start(), crate::memory::layout::kernel_end());
    frames_in(bitmap as u64, bytes as u64, image, &|va| {
        crate::memory::paging::translate_address(VirtAddr::new(va)).map(|pa| pa.as_u64())
    })
}
