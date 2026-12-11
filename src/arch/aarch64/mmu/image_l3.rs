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

//! The level 3 tables of an image loaded above the level 3 window of the
//! identity map, and which of its blocks need none.

use super::geometry::BLOCK_2M;
use super::image_bounds::{image_bounds, text_bounds};
use super::state::PageTable;
use super::PageAttributes;

/// Level 3 tables for an image loaded above the first `L3_L1_SPAN`
/// gigabytes, as every Apple machine loads it: its RAM starts above 4 GiB.
/// Only a block that mixes text with read-only data, or holds a ragged end of
/// the image, needs pages; a block wholly inside one section is one block
/// descriptor (`whole`). That is three blocks at most, whatever the image
/// weighs, and one more of slack.
const IMAGE_BLOCKS: usize = 4;

/// The tables, and the block each serves (`u64::MAX`, none yet). Keyed by the
/// block, so the identity map and the direct map, which both describe the
/// image, are handed the same table for the same block.
static mut IMAGE_L3: [PageTable; IMAGE_BLOCKS] = [const { PageTable::new() }; IMAGE_BLOCKS];
static mut IMAGE_L3_AT: [u64; IMAGE_BLOCKS] = [u64::MAX; IMAGE_BLOCKS];

/// The image level 3 table for `block`: the one it already has, else a free
/// one; None when every table serves another block.
///
/// # Safety
/// Boot CPU, before the tables are live.
pub(super) unsafe fn image_table(block: u64) -> Option<&'static mut PageTable> {
    // SAFETY: the boot CPU alone runs this, before the tables are live (the
    // contract of this fn), so nothing else reads or writes either array.
    let (at, tables) = unsafe {
        (&mut *core::ptr::addr_of_mut!(IMAGE_L3_AT), &mut *core::ptr::addr_of_mut!(IMAGE_L3))
    };
    let slot =
        at.iter().position(|&b| b == block).or_else(|| at.iter().position(|&b| b == u64::MAX))?;
    at[slot] = block;
    Some(&mut tables[slot])
}

/// The permissions of the 2 MiB block at `block` when it lies wholly inside
/// the text or wholly inside the read-only data, which then needs no pages.
pub(super) fn whole(
    block: u64,
    code: &PageAttributes,
    rodata: &PageAttributes,
) -> Option<PageAttributes> {
    let ((text_start, text_end), (image_start, image_end)) = (text_bounds(), image_bounds());
    let end = block.saturating_add(BLOCK_2M);
    if block >= text_start && end <= text_end {
        Some(*code)
    } else if block >= text_end.max(image_start) && end <= image_end {
        Some(*rodata)
    } else {
        None
    }
}
