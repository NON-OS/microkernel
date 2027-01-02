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

//! Blocks mapped page by page because a bound the CPU will not see a
//! mapping cross falls inside them. Apple cores from the M4 on keep execute
//! and read-only ranges (CTRR, CTXR) whose bounds sit on 4 KiB pages, and a
//! 2 MiB block straddling one stops the core the moment its MMU goes on,
//! with nothing taken. The loader names the bounds (`/chosen` property
//! `nonos,mmu-cuts`); each block one falls inside is mapped with 4 KiB
//! pages, attributes as the block would have had. Without bounds, or once
//! the tables run out, blocks stay blocks as before.

use core::sync::atomic::{AtomicU64, Ordering};

use super::geometry::{BLOCK_2M, ENTRIES};
use super::l1_span::Half;
use super::state::PageTable;
use super::PageAttributes;

const CUTS: usize = 12;
/// A table for every bound in the identity and in the direct map.
const TABLES: usize = 2 * CUTS;
const PAGE: u64 = 4096;

static CUT: [AtomicU64; CUTS] = [const { AtomicU64::new(0) }; CUTS];
static mut CUT_L3: [PageTable; TABLES] = [const { PageTable::new() }; TABLES];
static mut CUT_L3_AT: [(u64, bool); TABLES] = [(u64::MAX, false); TABLES];

/// Record the bounds the loader names, before the tables are built; past
/// `CUTS` are dropped, zero means none.
pub fn set_cuts(cuts: impl Iterator<Item = u64>) {
    for (slot, cut) in CUT.iter().zip(cuts) {
        slot.store(cut & !(PAGE - 1), Ordering::Relaxed);
    }
}

/// Whether a named bound falls inside the 2 MiB block at `block`, its first
/// page included: the last page of a range may be that one, and the loader
/// leaves out bounds of zero, so which is a last page is not known here.
pub(super) fn cut_inside(block: u64) -> bool {
    CUT.iter()
        .map(|c| c.load(Ordering::Relaxed))
        .any(|c| c != 0 && c >= block && c < block.saturating_add(BLOCK_2M))
}

/// Map the block at `block` in `half` page by page with `attrs` and hang
/// the table at `l2_index` of `l2`; false when no table is left.
///
/// # Safety
/// The boot CPU alone, before the tables are live.
pub(super) unsafe fn map_cut_block(
    l2: &mut PageTable,
    l2_index: usize,
    block: u64,
    half: Half,
    attrs: &PageAttributes,
) -> bool {
    let key = (block, half == Half::Direct);
    // SAFETY: the boot CPU alone, before the tables are live (the contract).
    let (at, tables) = unsafe {
        (&mut *core::ptr::addr_of_mut!(CUT_L3_AT), &mut *core::ptr::addr_of_mut!(CUT_L3))
    };
    let free = (u64::MAX, false);
    let Some(slot) =
        at.iter().position(|k| *k == key).or_else(|| at.iter().position(|k| *k == free))
    else {
        return false;
    };
    at[slot] = key;
    let table = &mut tables[slot];
    for index in 0..ENTRIES {
        table.set_page(index, block + index as u64 * PAGE, attrs);
    }
    // Physical: a descriptor holds it, and the kernel may run high.
    l2.set_table(l2_index, super::image_pa(core::ptr::addr_of!(*table) as u64));
    true
}
