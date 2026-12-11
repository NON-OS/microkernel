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

use crate::image_header::image_size;
use crate::image_rules::{footprint_rule, route, Route};

/// The table size of the loader for PT_LOADs (loader/core/constants.rs).
pub const MAX_LOADS: usize = 32;
/// The ceiling of the loader on the span of a kernel (loader/types/constants.rs).
pub const MAX_KERNEL_SIZE: u64 = 512 << 20;
/// The block alignment of the arm64 Image (the loader IMAGE_ALIGN on aarch64).
pub const BLOCK: u64 = 0x20_0000;
/// Where the x86_64 upper half begins (loader/types/constants.rs); an image
/// linked there is never placed by address.
const UPPER_HALF_BASE: u64 = 0xFFFF_8000_0000_0000;

const EM_AARCH64: u16 = 183;
const ET_EXEC: u16 = 2;
const ET_DYN: u16 = 3;
const PT_LOAD: u32 = 1;
const PF_X: u32 = 1;
const PF_W: u32 = 2;
const PHENT: usize = 56;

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

fn u16_at(b: &[u8], at: usize) -> Option<u16> {
    Some(u16::from_le_bytes(b.get(at..at.checked_add(2)?)?.try_into().ok()?))
}
fn u32_at(b: &[u8], at: usize) -> Option<u32> {
    Some(u32::from_le_bytes(b.get(at..at.checked_add(4)?)?.try_into().ok()?))
}
fn u64_at(b: &[u8], at: usize) -> Option<u64> {
    Some(u64::from_le_bytes(b.get(at..at.checked_add(8)?)?.try_into().ok()?))
}

/// Read the loadable segments of the ELF and work out its footprint, by the
/// loader rules and the stricter ones of the stage.
pub fn read(elf: &[u8]) -> Result<Layout, Unplaceable> {
    if elf.len() < 64 || elf[..4] != *b"\x7fELF" || elf[4] != 2 || elf[5] != 1 {
        return Err(Unplaceable::NotElf);
    }
    let e_type = u16_at(elf, 16).ok_or(Unplaceable::NotElf)?;
    if u16_at(elf, 18) != Some(EM_AARCH64) {
        return Err(Unplaceable::NotAarch64);
    }
    let entry = u64_at(elf, 24).ok_or(Unplaceable::NotElf)?;
    let phoff = usize::try_from(u64_at(elf, 32).ok_or(Unplaceable::NotElf)?)
        .map_err(|_| Unplaceable::Headers)?;
    let phentsize = usize::from(u16_at(elf, 54).ok_or(Unplaceable::NotElf)?);
    let phnum = usize::from(u16_at(elf, 56).ok_or(Unplaceable::NotElf)?);
    if phentsize != PHENT {
        return Err(Unplaceable::Headers);
    }
    let table_end = phnum.checked_mul(PHENT).and_then(|n| n.checked_add(phoff));
    if table_end.is_none_or(|end| end > elf.len()) {
        return Err(Unplaceable::Headers);
    }

    let mut segments = [Segment::default(); MAX_LOADS];
    let mut count = 0usize;
    let (mut lo, mut hi) = (u64::MAX, 0u64);
    for i in 0..phnum {
        let ph = phoff + i * PHENT;
        let field = |at: usize| u64_at(elf, ph + at).ok_or(Unplaceable::Headers);
        if u32_at(elf, ph).ok_or(Unplaceable::Headers)? != PT_LOAD {
            continue;
        }
        if count == MAX_LOADS {
            return Err(Unplaceable::Loads);
        }
        let flags = u32_at(elf, ph + 4).ok_or(Unplaceable::Headers)?;
        let (offset, vaddr, paddr) = (field(8)?, field(16)?, field(24)?);
        let (filesz, memsz) = (field(32)?, field(40)?);
        if memsz < filesz {
            return Err(Unplaceable::Segment);
        }
        if offset.checked_add(filesz).is_none_or(|end| end > elf.len() as u64) {
            return Err(Unplaceable::Segment);
        }
        if flags & PF_W != 0 && flags & PF_X != 0 {
            return Err(Unplaceable::WriteExecute);
        }
        let target = if paddr != 0 { paddr } else { vaddr };
        let end = target.checked_add(memsz).ok_or(Unplaceable::Size)?;
        lo = lo.min(target);
        hi = hi.max(end);
        segments[count] = Segment { offset, filesz, memsz, target };
        count += 1;
    }
    if count == 0 {
        return Err(Unplaceable::Loads);
    }
    let span = hi - lo;
    if span == 0 || span > MAX_KERNEL_SIZE {
        return Err(Unplaceable::Size);
    }
    match route(e_type == ET_EXEC, e_type == ET_DYN, lo >= UPPER_HALF_BASE, true) {
        Route::Block => {}
        _ => return Err(Unplaceable::Route),
    }
    let loaded = &segments[..count];
    for (i, a) in loaded.iter().enumerate() {
        for b in &loaded[i + 1..] {
            if a.memsz > 0
                && b.memsz > 0
                && a.target < b.target + b.memsz
                && b.target < a.target + a.memsz
            {
                return Err(Unplaceable::Overlap);
            }
        }
    }
    // The header the loader reads: the entry segment file bytes.
    let holder = loaded
        .iter()
        .find(|s| entry >= s.target && entry - s.target < s.filesz)
        .ok_or(Unplaceable::Entry)?;
    let at = (holder.offset + (entry - holder.target)) as usize;
    let left = (holder.filesz - (entry - holder.target)) as usize;
    let head = &elf[at..at + left.min(64)];
    let footprint =
        footprint_rule(image_size(head), span as usize, true).ok_or(Unplaceable::NoHeader)?;
    let footprint = footprint as u64;
    if footprint > MAX_KERNEL_SIZE {
        return Err(Unplaceable::Size);
    }
    Ok(Layout { segments, count, virt_min: lo, entry, footprint })
}

/// Where the image lies once placed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Placed {
    /// The base of the 2 MiB block.
    pub block: u64,
    /// The lowest byte of the image: `block` plus `virt_min` offset in a block.
    pub load: u64,
    /// The physical entry.
    pub entry: u64,
    /// One past the last byte of the footprint.
    pub end: u64,
}

/// The first 2 MiB block at or above `top` (iBoot top_of_kernel_data),
/// inside `[ram_base, ram_end)`, whose bytes from the base of the block to the
/// the end of the footprint touch none of `avoid` (base, length). None when RAM has
/// no such block or any bound overflows.
pub fn place(
    layout: &Layout,
    top: u64,
    ram_base: u64,
    ram_end: u64,
    avoid: &[(u64, u64)],
) -> Option<Placed> {
    let offset = layout.virt_min & (BLOCK - 1);
    let len = offset.checked_add(layout.footprint)?;
    let up = |v: u64| v.checked_add(BLOCK - 1).map(|x| x & !(BLOCK - 1));
    let mut block = up(top.max(ram_base))?;
    // Each move is past the end of a range it overlapped, so at most one
    // per range before it overlaps none.
    for _ in 0..=avoid.len() {
        let end = block.checked_add(len)?;
        match avoid.iter().find(|&&(b, l)| l > 0 && b < end && block < b.saturating_add(l)) {
            Some(&(b, l)) => block = up(b.checked_add(l)?)?,
            None => {
                if end > ram_end {
                    return None;
                }
                let load = block + offset;
                return Some(Placed {
                    block,
                    load,
                    entry: load + (layout.entry - layout.virt_min),
                    end,
                });
            }
        }
    }
    None
}

/// Where the file bytes of each segment go and how many bytes past them are
/// zeroed: (destination, source offset, file bytes, zeroed bytes).
pub fn writes<'a>(
    layout: &'a Layout,
    placed: &Placed,
) -> impl Iterator<Item = (u64, u64, u64, u64)> + 'a {
    let load = placed.load;
    layout.segments[..layout.count]
        .iter()
        .map(move |s| (load + (s.target - layout.virt_min), s.offset, s.filesz, s.memsz - s.filesz))
}
