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

pub(super) const PAGE_SIZE: usize = 4096;
pub(super) const USER_SPACE_MAX: u64 = 0x0000_7FFF_FFFF_FFFF;
/// The longest one MkMmap or MkMunmap covers: 2560 MiB, room for one
/// mapping of a 70B model quantised weights and its working set beside
/// them in a 16 GB machine (release row B-R4). The frames are backed and
/// zeroed in windows (va/map_loop.rs), so a long call keeps interrupts.
pub(super) const MAX_MMAP_SIZE: usize = 2560 << 20;

pub(super) const PROT_READ: u32 = 0x1;
pub(super) const PROT_WRITE: u32 = 0x2;
pub(super) const PROT_EXEC: u32 = 0x4;
/// With an allocator-chosen address, an unmapped page is kept on each side of
/// the mapping and never handed out (MmapVa::reserve_guarded), so a stack
/// that overruns it faults instead of writing into its neighbour.
pub(super) const MAP_GUARDED: u32 = 0x100;
/// Every bit the flags argument of MkMmap may carry; any other is refused.
pub(super) const KNOWN_FLAGS: u32 = PROT_READ | PROT_WRITE | PROT_EXEC | MAP_GUARDED;

/// Whether MkMmap refuses `flags` for a mapping at `addr` (0: the kernel
/// picks). Refused:
/// - an unknown bit, so the mistake of a caller shows and a later flag cannot
///   change what it meant;
/// - MAP_GUARDED at a named address: guards are for a range the allocator
///   chooses;
/// - write and execute together. Memory a program may both write and run
///   lets it run whatever it writes; std, Go and the C library never ask for
///   both, and no capsule in the tree does.
pub(super) fn flags_refused(addr: u64, flags: u32) -> bool {
    flags & !KNOWN_FLAGS != 0
        || (flags & MAP_GUARDED != 0 && addr != 0)
        || (flags & PROT_WRITE != 0 && flags & PROT_EXEC != 0)
}

#[inline]
pub(super) fn is_user_space(addr: u64, len: usize) -> bool {
    addr <= USER_SPACE_MAX && len <= (USER_SPACE_MAX - addr) as usize
}
