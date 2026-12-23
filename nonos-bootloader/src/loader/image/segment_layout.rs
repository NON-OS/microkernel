// NØNOS Operating System
// Copyright (C) 2026 NØNOS Contributors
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

// Per-PT_LOAD layout record. The bootloader paging stage walks an
// array of these to install phys -> virt mappings with the right
// permissions before the CR3 swap.

#[derive(Debug, Clone, Copy, Default)]
pub struct KernelSegmentLayout {
    pub phys: u64,
    pub virt: u64,
    pub size: u64,
    pub flags: u32,
    /// Where its bytes lie in the ELF file, and how many of `size` they are.
    pub file_offset: usize,
    pub file_size: usize,
}

// Maximum number of PT_LOAD segments tracked per kernel image.
pub use crate::loader::core::MAX_LOADS as MAX_KERNEL_SEGMENTS;
