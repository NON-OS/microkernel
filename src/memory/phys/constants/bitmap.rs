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

//! The reach and the bitmap budget of the frame allocator. It manages
//! physical memory below MAX_PHYSICAL_MEMORY, the end of the direct map
//! through which it zeroes frames and the kernel reads them, over a span no
//! longer than MAX_MANAGED_SPAN, whose bitmap is at most a quarter of the
//! bootstrap heap it is taken from (allocator/heap_init.rs).

use super::pages::{BITS_PER_BYTE, PAGE_SIZE_U64};
use crate::memory::heap::constants::BOOTSTRAP_HEAP_SIZE;
use crate::memory::layout::DIRECTMAP_SIZE;

pub const MAX_PHYSICAL_MEMORY: u64 = DIRECTMAP_SIZE;
pub const MAX_BITMAP_SIZE: usize = BOOTSTRAP_HEAP_SIZE / 4;
pub const MAX_FRAME_COUNT: usize = MAX_BITMAP_SIZE * BITS_PER_BYTE;
pub const MAX_MANAGED_SPAN: u64 = MAX_FRAME_COUNT as u64 * PAGE_SIZE_U64;

// The whole x86_64 direct map fits one span, so all RAM it reaches is managed.
#[cfg(target_arch = "x86_64")]
const _: () = assert!(MAX_PHYSICAL_MEMORY <= MAX_MANAGED_SPAN);
