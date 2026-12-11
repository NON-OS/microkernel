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

//! Reading the ELF of an admitted kernel: its loadable segments, checked by the
//! loader rules and the stage stricter ones, and its footprint.

use crate::image_header::image_size;
use crate::image_rules::{footprint_rule, route, Route};
use crate::kernel_load::{Layout, Segment, Unplaceable, MAX_KERNEL_SIZE, MAX_LOADS};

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
