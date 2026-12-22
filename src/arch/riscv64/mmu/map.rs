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

//! `map_page`: map one page in the kernel tables, splitting a large leaf
//! where needed.

use super::branch::{ensure_child, split_leaf};
use super::mode::TOP_LEVEL;
use super::state::root_table;
use super::sv48::Sv48;
use super::table::PageTable;
use super::{tlb, PageAttributes};

/// # Safety
/// The new mapping takes nothing the kernel relies on: `virt` is not part of
/// a live kernel mapping some other code uses, and `phys` is memory or a
/// device the caller owns, mapped with attributes that suit it.
pub unsafe fn map_page(virt: u64, phys: u64, attrs: PageAttributes) {
    let va = virt as usize;
    // SAFETY: the contract of this fn; the TLB entry is dropped after the write.
    unsafe {
        if map_page_inner(va, phys, &attrs) {
            tlb::flush_tlb_page(va);
        }
    }
}

unsafe fn map_page_inner(va: usize, phys: u64, attrs: &PageAttributes) -> bool {
    // SAFETY: the contract of walk_to is this fn caller: the boot tables are
    // the live ones and nothing else edits them meanwhile.
    let Some(table) = (unsafe { walk_to(va, 0) }) else {
        return false;
    };
    table.set_leaf(Sv48::vpn(va, 0), phys >> 12, attrs);
    true
}

/// The table at `level` that holds `va` entry, made as the walk needs it;
/// a block in the way is split. None when a table cannot be had.
pub(super) unsafe fn walk_to(va: usize, level: usize) -> Option<&'static mut PageTable> {
    let mut table = root_table();
    let mut at = TOP_LEVEL;
    while at > level {
        let index = Sv48::vpn(va, at);
        if table.is_leaf(index) && split_leaf(table, index, at).is_none() {
            return None;
        }
        table = ensure_child(table, index)?;
        at -= 1;
    }
    Some(table)
}
