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

//! Where the admitted kernel goes and what is written there, worked out
//! from its ELF before a byte is written. Pure, so every rule is held on the
//! host (userland/apple_stage1_proofs).
//!
//! The UEFI aarch64 loader is the specification. Its segment rules
//! (nonos-bootloader/src/loader/core/segment_check.rs) are repeated here
//! because that file reads goblin types and logs through UEFI: p_memsz at
//! least p_filesz, the file bytes inside the image, no segment both writable
//! and executable, the target p_paddr or else p_vaddr, at most `MAX_LOADS`,
//! and a span no larger than `MAX_KERNEL_SIZE`. Its routing and footprint
//! rules, and its reading of the arm64 Image header, are the loader
//! files, mounted as they are (`image_rules`, `image_header`): only a
//! self-relocating ET_DYN linked low is placed, in a 2 MiB block at its
//! link offset, across what its header claims.
//!
//! Where the stage is stricter, since it chooses the block itself rather
//! than asking firmware for one: the entry must lie in a segment file
//! bytes (the loader requires that only to read the header), segments may
//! not overlap one another, and the block may not touch anything the stage
//! names as in use.

pub use crate::kernel_load_elf::read;
pub use crate::kernel_load_place::{place_in, writes, NoRoom};

/// The table size of the loader for PT_LOADs (loader/core/constants.rs).
pub const MAX_LOADS: usize = 32;
/// The ceiling of the loader on the span of a kernel (loader/types/constants.rs).
pub const MAX_KERNEL_SIZE: u64 = 512 << 20;
/// The block alignment of the arm64 Image (the loader IMAGE_ALIGN on aarch64).
pub const BLOCK: u64 = 0x20_0000;

/// Why the stage will not place a kernel it admitted.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unplaceable {
    /// Not a 64-bit little-endian ELF.
    NotElf,
    /// Built for another machine than AArch64.
    NotAarch64,
    /// Not a self-relocating ET_DYN linked low (the loader `route`).
    Route,
    /// The program header table lies outside the image or is malformed.
    Headers,
    /// No PT_LOAD, or more than `MAX_LOADS`.
    Loads,
    /// A segment with p_memsz below p_filesz, or file bytes past the image.
    Segment,
    /// A segment both writable and executable.
    WriteExecute,
    /// Segments whose memory overlaps.
    Overlap,
    /// The span is empty, or larger than `MAX_KERNEL_SIZE`, or overflows.
    Size,
    /// The entry is not in the file bytes of a segment.
    Entry,
    /// No arm64 Image header at the entry (the loader `footprint_rule`).
    NoHeader,
}

/// One PT_LOAD, as it will be written.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Segment {
    pub offset: u64,
    pub filesz: u64,
    pub memsz: u64,
    pub target: u64,
}

/// What the ELF asks for, before any address is chosen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Layout {
    pub segments: [Segment; MAX_LOADS],
    pub count: usize,
    /// The lowest target, and the offset of the image in its block.
    pub virt_min: u64,
    pub entry: u64,
    /// Bytes from `virt_min`: the span raised to what the header claims.
    pub footprint: u64,
}
