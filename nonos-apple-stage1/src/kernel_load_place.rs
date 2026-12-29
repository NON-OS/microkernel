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

//! Placing a read kernel: the 2 MiB block it goes in, and where each
//! the bytes of the segment are written once it is there.

use crate::kernel_load::{Layout, BLOCK};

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

/// Where a kernel found no room.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NoRoom {
    /// Not in the execute window, the only place the core would run it.
    Window,
    /// Not in RAM.
    Ram,
}

/// `place` inside the execute window `[lo, hi)` when the core has one, else
/// from `top` to the end of RAM. A kernel the window cannot hold is refused:
/// anywhere else it would stop without a word once its MMU is on.
pub fn place_in(
    layout: &Layout,
    window: Option<(u64, u64)>,
    top: u64,
    ram_base: u64,
    ram_end: u64,
    avoid: &[(u64, u64)],
) -> Result<Placed, NoRoom> {
    match window {
        Some((lo, hi)) => place(layout, lo, ram_base, hi.min(ram_end), avoid).ok_or(NoRoom::Window),
        None => place(layout, top, ram_base, ram_end, avoid).ok_or(NoRoom::Ram),
    }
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
